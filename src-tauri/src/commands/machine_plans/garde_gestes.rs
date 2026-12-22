//! Gestes de l'utilisateur sur la garde, sans editer de JSON : sortir un element
//! de la garde ou l'y remettre, laisser une operation remise, ou remettre la valeur
//! que la garde avait trouvee. Tous ecrivent `reglages.json` (`gardeLaisses`) ;
//! seul « Remettre ma valeur » touche la machine et demande les droits.

use std::collections::HashSet;
use std::path::Path;

use serde::Serialize;

use super::journal::Journal;
use super::ops::{self, Ctx};
use super::reglages::{self, Laisse, Laisses, GESTE_LAISSE, GESTE_VALEUR_REMISE};
use super::types::{BilanGarde, MachinePlan, Operation, PlanElement};

/// Suivi d'un element par la garde : operations laissees sur le total.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SuiviElement {
    pub id: String,
    pub laissees: u32,
    pub total: u32,
}

/// Suivi de chaque element d'un plan, toutes les operations laissees, et ce qu'il
/// faut dire sur `reglages.json`.
#[derive(Debug, Clone, PartialEq, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct SuiviGarde {
    pub elements: Vec<SuiviElement>,
    pub laisses: Vec<Laisse>,
    pub note: Option<String>,
}

pub fn suivi(plan: &MachinePlan, laisses: &Laisses) -> SuiviGarde {
    let ids = laisses.identites();
    let elements = plan
        .elements
        .iter()
        .map(|e| SuiviElement {
            id: e.id.clone(),
            laissees: e.operations.iter().filter(|o| ids.contains(&o.identity())).count() as u32,
            total: e.operations.len() as u32,
        })
        .collect();
    SuiviGarde { elements, laisses: laisses.liste.clone(), note: laisses.note.clone() }
}

pub fn element<'a>(plan: &'a MachinePlan, id: &str) -> Result<&'a PlanElement, String> {
    plan.elements.iter().find(|e| e.id == id).ok_or_else(|| format!("élément inconnu du plan : {id}"))
}

/// Sort de la garde toutes les operations d'un element ; rend leur nombre.
pub fn laisser_element(path: &Path, e: &PlanElement) -> Result<(usize, Option<String>), String> {
    let entrees: Vec<Laisse> =
        e.operations.iter().map(|o| Laisse::new(o.identity(), &e.id, ops::describe(o), GESTE_LAISSE)).collect();
    let n = entrees.len();
    Ok((n, reglages::laisser(path, entrees)?))
}

/// Remet sous la garde les operations d'un element : celles que le plan porte, et
/// toute ligne qui nomme cet element (plan illisible ou element retire).
pub fn suivre_element(path: &Path, id: &str, e: Option<&PlanElement>) -> Result<(usize, Option<String>), String> {
    let ids: HashSet<String> = e.map(|e| e.operations.iter().map(Operation::identity).collect()).unwrap_or_default();
    reglages::suivre(path, |l| l.element == id || ids.contains(&l.identite))
}

pub fn suivre_tout(path: &Path) -> Result<(usize, Option<String>), String> {
    reglages::suivre(path, |_| true)
}

fn remise<'a>(bilan: &'a BilanGarde, identite: &str) -> Result<&'a super::types::RemiseGarde, String> {
    bilan
        .remises
        .iter()
        .find(|r| r.identite == identite)
        .ok_or_else(|| "ce réglage n'est pas dans le dernier passage de la garde".to_string())
}

/// « Laisser comme ca » : la valeur mise par la garde reste, la garde n'y touche plus.
pub fn laisser_remise(path: &Path, bilan: &BilanGarde, identite: &str) -> Result<Option<String>, String> {
    let r = remise(bilan, identite)?;
    reglages::laisser(path, vec![Laisse::new(r.identite.clone(), &r.element, r.quoi.clone(), GESTE_LAISSE)])
}

/// Resultat de « Remettre ma valeur ».
#[derive(Debug, Clone, PartialEq)]
pub struct ValeurRemise {
    pub quoi: String,
    pub libelle: String,
    pub note: Option<String>,
}

/// « Remettre ma valeur » : remet l'etat que la garde avait trouve (`ops::restore`),
/// le relit, puis sort l'operation de la garde. Rien n'est laisse si la valeur n'a
/// pas pu etre remise.
pub fn remettre_valeur(reglages_path: &Path, base: &Path, bilan: &BilanGarde, identite: &str, essai: bool) -> Result<ValeurRemise, String> {
    super::require_admin_unless(essai)?;
    let r = remise(bilan, identite)?;
    let op: Operation = serde_json::from_str(&r.identite).map_err(|e| format!("opération illisible : {e}"))?;
    ops::validate(&op)?;
    if op.is_appx() {
        return Err("une appli du Store se réinstalle depuis le Store, pas d'ici".into());
    }
    let journal = Journal::new(base, "remettre", false)?;
    journal.ligne(&format!("Remettre ma valeur : {} (trouvée par la garde le {} : {})", r.quoi, bilan.date, r.trouve));
    let relu = ops::restore(&op, &r.avant).and_then(|_| ops::read(&op, &mut Ctx::default()));
    let relu = match relu {
        Ok(relu) if ops::same_state(&op, &r.avant, &relu) => relu,
        Ok(relu) => {
            let e = format!("relu : {}, attendu : {}", relu.libelle, r.trouve);
            journal.ligne(&format!("   ERREUR {e}"));
            return Err(e);
        }
        Err(e) => {
            journal.ligne(&format!("   ERREUR {e}"));
            return Err(e);
        }
    };
    let note = reglages::laisser(reglages_path, vec![Laisse::new(r.identite.clone(), &r.element, r.quoi.clone(), GESTE_VALEUR_REMISE)])?;
    journal.ligne(&format!("   remise : {} ; la garde la laisse désormais (gardeLaisses)", relu.libelle));
    Ok(ValeurRemise { quoi: r.quoi.clone(), libelle: relu.libelle, note })
}

#[cfg(test)]
#[path = "garde_gestes_tests.rs"]
mod tests;
