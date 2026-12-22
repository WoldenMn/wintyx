//! Plans de machine : des reglages propres a un poste (registre, services, taches,
//! demarrage, applis du Store), decrits par un fichier JSON prive et appliques avec
//! apercu, instantane, retour arriere, point de restauration et garde hebdomadaire.
//!
//! - `types` : format du plan et de l'instantane
//! - `ops` : les six types d'operation
//! - `engine` : apercu, application, retour arriere
//! - `garde` : etat voulu, garde ; `garde_tache` : tache planifiee
//! - `garde_gestes`, `garde_commandes` : laisser un reglage, le suivre de nouveau,
//!   remettre la valeur trouvee par la garde
//! - `reglages` : `reglages.json` (`publierEtat`, `gardeLaisses`)
//! - `journal`, `storage` : dossiers de journaux et plans prives
//! - `cli` : la ligne de commande `wintyx-cli`

mod b64;
pub mod cli;
mod engine;
pub mod etat;
mod garde;
pub mod garde_commandes;
mod garde_gestes;
mod garde_tache;
mod journal;
mod ops;
mod reglages;
mod storage;
mod types;

use serde::Serialize;

use crate::utils::errors::CommandError;
use types::BilanGarde;

pub(super) fn require_admin_unless(essai: bool) -> Result<(), String> {
    if essai || crate::utils::admin::is_admin() {
        Ok(())
    } else {
        Err("Il faut les droits administrateur : relance Wintyx en administrateur, ou wintyx-cli dans une console élevée.".into())
    }
}

fn erreur(message: String) -> CommandError {
    CommandError::Generic(message)
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PlanElementView {
    pub id: String,
    pub famille: String,
    pub defaut: bool,
    pub titre: String,
    pub pourquoi: String,
    pub gain: String,
    pub origine: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct NonToucheView {
    pub nom: String,
    pub raison: String,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct OperationView {
    pub quoi: String,
    pub libelle: String,
    pub present: bool,
    pub conforme: bool,
    pub erreur: bool,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ApercuView {
    pub element: PlanElementView,
    pub resume: String,
    pub a_faire: u32,
    pub operations: Vec<OperationView>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct MachinePlanView {
    pub nom: String,
    pub machine: Option<String>,
    pub date: String,
    pub elements: Vec<ApercuView>,
    pub non_touche: Vec<NonToucheView>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ApplicationView {
    pub dossier: String,
    pub instantane: String,
    pub annule: bool,
    pub faites: u32,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ResultatView {
    pub dossier: String,
    pub erreurs: u32,
    pub lignes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GardeView {
    pub etat: String,
    pub bilan: Option<BilanGarde>,
}

fn view(nom: &str, plan: &types::MachinePlan) -> MachinePlanView {
    let apercu = engine::apercu(plan);
    etat::publier_apercu(plan, &apercu);
    let elements = apercu
        .into_iter()
        .zip(&plan.elements)
        .map(|(a, e)| ApercuView {
            element: PlanElementView {
                id: e.id.clone(),
                famille: e.famille.clone(),
                defaut: e.defaut,
                titre: e.titre.clone(),
                pourquoi: e.pourquoi.clone(),
                gain: e.gain.clone(),
                origine: e.origine.clone(),
            },
            resume: a.resume,
            a_faire: a.a_faire,
            operations: a
                .operations
                .into_iter()
                .map(|o| OperationView {
                    quoi: o.quoi,
                    libelle: o.etat.libelle,
                    present: o.etat.present,
                    conforme: o.etat.conforme,
                    erreur: o.etat.erreur,
                })
                .collect(),
        })
        .collect();
    MachinePlanView {
        nom: nom.to_string(),
        machine: plan.machine.clone(),
        date: plan.date.clone(),
        elements,
        non_touche: plan.non_touche.iter().map(|n| NonToucheView { nom: n.nom.clone(), raison: n.raison.clone() }).collect(),
    }
}

fn read_journal(dossier: &str) -> Vec<String> {
    std::fs::read_to_string(std::path::Path::new(dossier).join("journal.txt"))
        .map(|t| t.lines().map(str::to_string).collect())
        .unwrap_or_default()
}

#[tauri::command]
#[specta::specta]
pub fn list_machine_plans() -> Vec<String> {
    storage::list()
}

#[tauri::command]
#[specta::specta]
pub async fn get_machine_plan(nom: String) -> Result<MachinePlanView, CommandError> {
    crate::utils::blocking::read_result(move || {
        let plan = storage::load(&nom).map_err(erreur)?;
        Ok(view(&nom, &plan))
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn apply_machine_plan(nom: String, ids: Vec<String>) -> Result<ResultatView, CommandError> {
    crate::utils::blocking::write_result(move || {
        let plan = storage::load(&nom).map_err(erreur)?;
        let rapport = engine::appliquer(&plan, &engine::Selection::Ids(ids), false, false).map_err(erreur)?;
        Ok(ResultatView { lignes: read_journal(&rapport.dossier), dossier: rapport.dossier, erreurs: rapport.erreurs })
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn list_plan_applications() -> Vec<ApplicationView> {
    crate::utils::blocking::read_value(|| {
        journal::applications(&journal::journaux_dir(false))
            .into_iter()
            .rev()
            .map(|d| {
                let instantane = d.join("instantane.json");
                let faites = engine::read_instantane(&instantane)
                    .map(|i| i.elements.iter().flat_map(|e| &e.operations).filter(|f| f.resultat == "ok").count() as u32)
                    .unwrap_or(0);
                ApplicationView {
                    annule: journal::est_annule(&d),
                    dossier: d.display().to_string(),
                    instantane: instantane.display().to_string(),
                    faites,
                }
            })
            .collect()
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn revert_plan_application(instantane: String) -> Result<ResultatView, CommandError> {
    crate::utils::blocking::write_result(move || {
        let path = std::path::PathBuf::from(&instantane);
        let base = journal::journaux_dir(false);
        if !path.starts_with(&base) {
            return Err(erreur(format!("instantané hors du dossier des journaux : {instantane}")));
        }
        let (bilan, erreurs) = engine::annuler(&path, false, false).map_err(erreur)?;
        Ok(ResultatView {
            dossier: instantane,
            erreurs,
            lignes: bilan.into_iter().map(|r| format!("{} : {}", r.quoi, r.etat)).collect(),
        })
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub async fn get_plan_guard() -> Result<GardeView, CommandError> {
    crate::utils::blocking::read_result(|| Ok(GardeView { etat: garde::etat_tache().map_err(erreur)?, bilan: garde::dernier_bilan() }))
        .await
}

#[tauri::command]
#[specta::specta]
pub async fn set_plan_guard(active: bool) -> Result<String, CommandError> {
    crate::utils::blocking::write_result(move || {
        if active {
            garde::activer(&cli::cli_path().map_err(erreur)?).map_err(erreur)
        } else {
            garde::couper().map_err(erreur)
        }
    })
    .await
}

#[tauri::command]
#[specta::specta]
pub fn get_state_publication() -> bool {
    etat::publication_active()
}

#[tauri::command]
#[specta::specta]
pub fn set_state_publication(active: bool) -> Result<Option<String>, CommandError> {
    etat::set_publication(active).map_err(erreur)
}

#[cfg(test)]
mod tests;
