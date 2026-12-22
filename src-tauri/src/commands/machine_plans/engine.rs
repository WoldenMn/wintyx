//! Apercu, application et retour arriere d'un plan de machine. Chaque operation est
//! lue avant, appliquee seulement si elle n'est pas deja en place, puis relue : une
//! operation non conforme a la relecture est une erreur, jamais un succes.

use std::path::Path;

use serde::Serialize;

use super::journal::{self, Journal};
use super::ops::{self, Ctx};
use super::types::{FaitOp, Instantane, InstantaneElement, MachinePlan, OpState, PlanElement};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApercuOp {
    pub quoi: String,
    pub etat: OpState,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApercuElement {
    pub id: String,
    pub resume: String,
    pub a_faire: u32,
    pub operations: Vec<ApercuOp>,
}

/// Resume d'un element, au mot pres celui d'Optimiser Windows.
pub fn resume(ops: &[ApercuOp]) -> (String, u32) {
    let presents: Vec<&ApercuOp> = ops.iter().filter(|o| o.etat.present).collect();
    let a_faire = presents.iter().filter(|o| !o.etat.conforme).count() as u32;
    let erreurs = ops.iter().filter(|o| o.etat.erreur).count();
    let texte = if erreurs > 0 {
        format!("illisible ({erreurs})")
    } else if presents.is_empty() {
        "rien à faire (absent)".to_string()
    } else if a_faire == 0 {
        "déjà fait".to_string()
    } else {
        format!("à faire ({a_faire} sur {})", presents.len())
    };
    (texte, a_faire)
}

pub fn apercu(plan: &MachinePlan) -> Vec<ApercuElement> {
    let mut ctx = Ctx::default();
    plan.elements
        .iter()
        .map(|e| {
            let operations: Vec<ApercuOp> = e
                .operations
                .iter()
                .map(|op| ApercuOp { quoi: ops::describe(op), etat: ops::read_or_illisible(op, &mut ctx) })
                .collect();
            let (resume, a_faire) = resume(&operations);
            ApercuElement { id: e.id.clone(), resume, a_faire, operations }
        })
        .collect()
}

/// Elements a appliquer : ceux nommes, ceux coches par defaut, ou tous.
pub enum Selection {
    Ids(Vec<String>),
    Defaut,
    Tout,
}

pub fn select<'a>(plan: &'a MachinePlan, selection: &Selection) -> Result<Vec<&'a PlanElement>, String> {
    match selection {
        Selection::Tout => Ok(plan.elements.iter().collect()),
        Selection::Defaut => Ok(plan.elements.iter().filter(|e| e.defaut).collect()),
        Selection::Ids(ids) => {
            let inconnus: Vec<&String> = ids.iter().filter(|id| !plan.elements.iter().any(|e| &e.id == *id)).collect();
            if !inconnus.is_empty() {
                return Err(format!("éléments inconnus du plan : {}", inconnus.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")));
            }
            Ok(plan.elements.iter().filter(|e| ids.contains(&e.id)).collect())
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rapport {
    pub dossier: String,
    pub erreurs: u32,
    pub instantane: Instantane,
}

fn point_restauration(essai: bool) -> String {
    if essai {
        return "sauté (essai)".into();
    }
    use crate::commands::backup::{create_restore_point_sync, RestorePointOutcome};
    match create_restore_point_sync("Avant Wintyx, plan de machine".into()) {
        Ok(RestorePointOutcome::Created) => "créé".into(),
        Ok(RestorePointOutcome::SkippedWindowsLimit) => "non créé : Windows en a déjà pris un dans les dernières 24 h".into(),
        Err(e) => format!("impossible : {e}"),
    }
}

fn faire(op: &super::types::Operation, ctx: &mut Ctx) -> FaitOp {
    let quoi = ops::describe(op);
    let mut fait = FaitOp { op: op.clone(), quoi, avant: None, apres: None, resultat: "erreur".into(), message: String::new() };
    match ops::read(op, ctx) {
        Err(e) => fait.message = e,
        Ok(avant) if !avant.present => {
            fait.resultat = "absent".into();
            fait.avant = Some(avant);
        }
        Ok(avant) if avant.conforme => {
            fait.resultat = "deja".into();
            fait.avant = Some(avant);
        }
        Ok(avant) => {
            let applique = ops::apply(op, &avant, ctx);
            fait.avant = Some(avant);
            match applique.and_then(|_| ops::read(op, ctx)) {
                Err(e) => fait.message = e,
                Ok(apres) => {
                    if apres.conforme {
                        fait.resultat = "ok".into();
                    } else {
                        fait.message = format!("état relu : {}", apres.libelle);
                    }
                    fait.apres = Some(apres);
                }
            }
        }
    }
    fait
}

fn libelle_resultat(f: &FaitOp) -> String {
    match f.resultat.as_str() {
        "ok" => "fait".into(),
        "deja" => "déjà fait".into(),
        "absent" => "absent, rien à faire".into(),
        _ => format!("ERREUR {}", f.message),
    }
}

pub fn appliquer(plan: &MachinePlan, selection: &Selection, essai: bool, echo: bool) -> Result<Rapport, String> {
    super::require_admin_unless(essai)?;
    let elements = select(plan, selection)?;
    let journal = Journal::new(&journal::journaux_dir(essai), "appliquer", echo)?;
    let mut inst = Instantane {
        mode: "appliquer".into(),
        mesure_avant: journal::mesure(),
        point_restauration: None,
        elements: Vec::new(),
        mesure_apres: None,
    };
    journal.ligne("Point de restauration...");
    let point = point_restauration(essai);
    journal.ligne(&format!("Point de restauration : {point}"));
    inst.point_restauration = Some(point);
    let mut ctx = Ctx::default();
    let mut erreurs = 0;
    for e in elements {
        journal.ligne(&format!("== {}", e.titre));
        let faits: Vec<FaitOp> = e.operations.iter().map(|op| faire(op, &mut ctx)).collect();
        for f in &faits {
            if f.resultat == "erreur" {
                erreurs += 1;
            }
            journal.ligne(&format!("   {} : {}", f.quoi, libelle_resultat(f)));
        }
        inst.elements.push(InstantaneElement { id: e.id.clone(), titre: e.titre.clone(), operations: faits });
    }
    inst.mesure_apres = journal::mesure();
    journal.write_json("instantane.json", &inst)?;
    journal.ligne(&if erreurs > 0 {
        format!("Fini avec {erreurs} erreur(s), détail dans le journal.")
    } else {
        "Fini sans erreur. Redémarre quand tu veux pour tout prendre en compte.".to_string()
    });
    journal.ligne(&format!("Journal : {}", journal.dossier.display()));
    Ok(Rapport { dossier: journal.dossier.display().to_string(), erreurs, instantane: inst })
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Remise {
    pub quoi: String,
    pub etat: String,
}

pub fn read_instantane(path: &Path) -> Result<Instantane, String> {
    let texte = std::fs::read_to_string(path).map_err(|e| format!("instantané introuvable : {} ({e})", path.display()))?;
    serde_json::from_str(texte.trim_start_matches('\u{feff}')).map_err(|e| format!("instantané illisible : {e}"))
}

/// Remet l'etat d'avant de chaque operation faite (`ok`) d'un instantane.
pub fn annuler(instantane: &Path, essai: bool, echo: bool) -> Result<(Vec<Remise>, u32), String> {
    super::require_admin_unless(essai)?;
    let source = read_instantane(instantane)?;
    let journal = Journal::new(&journal::journaux_dir(essai), "annuler", echo)?;
    journal.ligne(&format!("Retour à l'état d'avant, instantané : {}", instantane.display()));
    let mut ctx = Ctx::default();
    let mut erreurs = 0;
    let mut bilan = Vec::new();
    for f in source.elements.iter().flat_map(|e| e.operations.iter()).filter(|f| f.resultat == "ok") {
        let avant = f.avant.clone().unwrap_or_default();
        let etat = match ops::restore(&f.op, &avant) {
            Err(e) => format!("ERREUR {e}"),
            Ok(()) if f.op.is_appx() => "page du Store ouverte pour la réinstaller".to_string(),
            Ok(()) => match ops::read(&f.op, &mut ctx) {
                Err(e) => format!("ERREUR {e}"),
                Ok(relu) if ops::same_state(&f.op, &avant, &relu) => "remis".to_string(),
                Ok(relu) => format!("ERREUR, relu : {}, attendu : {}", relu.libelle, avant.libelle),
            },
        };
        if etat.starts_with("ERREUR") {
            erreurs += 1;
        }
        journal.ligne(&format!("   {} : {etat}", f.quoi));
        bilan.push(Remise { quoi: f.quoi.clone(), etat });
    }
    journal.write_json("annulation.json", &serde_json::json!({ "mode": "annuler", "source": instantane.display().to_string(), "operations": bilan }))?;
    if erreurs == 0 {
        let parent = instantane.parent().ok_or("dossier de l'instantané introuvable")?;
        let note = format!("Annulé le {} par {}\n", chrono::Local::now().format("%Y-%m-%dT%H:%M:%S"), journal.dossier.display());
        std::fs::write(parent.join("annule.txt"), note).map_err(|e| format!("annule.txt : {e}"))?;
    }
    journal.ligne(&if erreurs > 0 { format!("Fini avec {erreurs} erreur(s).") } else { "Tout est revenu comme avant.".to_string() });
    Ok((bilan, erreurs))
}
