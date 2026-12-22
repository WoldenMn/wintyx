//! Operation `demarrage-store` : la tache de demarrage d'une appli du Store passee a
//! l'etat « desactive par l'utilisateur » (`State` = 1).

use super::super::types::OpState;
use super::check_text;
use crate::utils::registry;

const SYSTEM_APP_DATA: &str =
    r"HKCU\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";

fn key(paquet: &str, tache: &str) -> String {
    format!(r"{SYSTEM_APP_DATA}\{paquet}\{tache}")
}

pub(super) fn validate(paquet: &str, tache: &str) -> Result<(), String> {
    check_text("paquet", paquet, "")?;
    check_text("tâche de démarrage", tache, "")
}

pub(super) fn label(etat: u32) -> String {
    match etat {
        0 => "désactivé".into(),
        1 => "désactivé (par toi)".into(),
        2 => "actif".into(),
        3 => "désactivé (stratégie)".into(),
        4 => "actif (stratégie)".into(),
        autre => autre.to_string(),
    }
}

pub(super) fn read(paquet: &str, tache: &str) -> Result<OpState, String> {
    let Some(etat) = registry::read_dword(&key(paquet, tache), "State")? else {
        return Ok(OpState::absent("absente"));
    };
    Ok(OpState {
        present: true,
        conforme: matches!(etat, 0 | 1 | 3),
        libelle: label(etat),
        etat: Some(etat.into()),
        ..Default::default()
    })
}

pub(super) fn apply(paquet: &str, tache: &str) -> Result<(), String> {
    registry::set_dword(&key(paquet, tache), "State", 1)
}

pub(super) fn restore(paquet: &str, tache: &str, avant: &OpState) -> Result<(), String> {
    let etat = avant
        .etat
        .as_ref()
        .and_then(serde_json::Value::as_u64)
        .and_then(|e| u32::try_from(e).ok())
        .ok_or("état d'avant inconnu")?;
    registry::set_dword(&key(paquet, tache), "State", etat)
}
