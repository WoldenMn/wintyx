//! Commandes de la page Plan de machine pour garder un reglage a sa facon :
//! interrupteur « Suivi par la garde » d'un element, « Laisser comme ca » et
//! « Remettre ma valeur » sur une ligne du dernier passage. Le frontend ne passe
//! qu'un nom de plan valide, un id d'element du plan ou une identite presente dans
//! le dernier bilan : rien d'autre n'est accepte.

use super::garde_gestes::{self, SuiviGarde};
use super::{erreur, garde, journal, reglages, storage};
use crate::utils::errors::CommandError;

fn suivi_courant(nom: &str, note_ecriture: Option<String>) -> Result<SuiviGarde, CommandError> {
    let plan = storage::load(nom).map_err(erreur)?;
    let mut s = garde_gestes::suivi(&plan, &reglages::laisses(&reglages::path()));
    if note_ecriture.is_some() {
        s.note = note_ecriture;
    }
    Ok(s)
}

#[tauri::command]
#[specta::specta]
pub fn get_guard_tracking(nom: String) -> Result<SuiviGarde, CommandError> {
    suivi_courant(&nom, None)
}

/// Allume (`suivi`) ou eteint « Suivi par la garde » pour un element. Sans droits :
/// seul `reglages.json` est ecrit.
#[tauri::command]
#[specta::specta]
pub fn set_guard_tracking(nom: String, element: String, suivi: bool) -> Result<SuiviGarde, CommandError> {
    let plan = storage::load(&nom).map_err(erreur)?;
    let e = garde_gestes::element(&plan, &element).map_err(erreur)?;
    let path = reglages::path();
    let (_, note) = if suivi {
        garde_gestes::suivre_element(&path, &element, Some(e))
    } else {
        garde_gestes::laisser_element(&path, e)
    }
    .map_err(erreur)?;
    suivi_courant(&nom, note)
}

/// « Laisser comme ca » sur une ligne du dernier passage. Sans droits.
#[tauri::command]
#[specta::specta]
pub fn leave_guard_operation(identite: String) -> Result<Option<String>, CommandError> {
    let bilan = garde::dernier_bilan().ok_or_else(|| erreur("aucun passage de la garde".into()))?;
    garde_gestes::laisser_remise(&reglages::path(), &bilan, &identite).map_err(erreur)
}

/// « Remettre ma valeur » sur une ligne du dernier passage : droits administrateur.
#[tauri::command]
#[specta::specta]
pub async fn restore_guard_operation(identite: String) -> Result<String, CommandError> {
    crate::utils::blocking::write_result(move || {
        let bilan = garde::dernier_bilan().ok_or_else(|| erreur("aucun passage de la garde".into()))?;
        let r = garde_gestes::remettre_valeur(&reglages::path(), &journal::journaux_dir(false), &bilan, &identite, false)
            .map_err(erreur)?;
        Ok(match r.note {
            Some(note) => format!("{} : {} remis, la garde le laisse. {note}", r.quoi, r.libelle),
            None => format!("{} : {} remis, la garde le laisse.", r.quoi, r.libelle),
        })
    })
    .await
}
