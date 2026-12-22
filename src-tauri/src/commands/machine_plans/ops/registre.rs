//! Operation `registre` : une valeur DWord ou String a poser, remise a sa valeur ou
//! a son absence d'avant.

use serde_json::Value as Json;

use super::super::types::OpState;
use super::json_text;
use crate::utils::registry::{self, RegData};

/// `HKCU:\Software\X` (forme PowerShell des plans) devient `HKCU\Software\X`.
pub(super) fn normalize(cle: &str) -> String {
    let trimmed = cle.trim();
    match trimmed.split_once(":\\") {
        Some((root, rest)) if root.len() == 4 => format!("{root}\\{rest}"),
        _ => trimmed.to_string(),
    }
}

/// Cle sans sa ruche ni son premier niveau (`Software`, `SYSTEM`), pour le libelle.
pub(super) fn short_key(cle: &str) -> String {
    let path = normalize(cle);
    let mut parts = path.splitn(3, '\\');
    let root = parts.next().unwrap_or_default();
    let first = parts.next().unwrap_or_default();
    match parts.next() {
        Some(rest)
            if (root.eq_ignore_ascii_case("HKCU") || root.eq_ignore_ascii_case("HKLM"))
                && (first.eq_ignore_ascii_case("software") || first.eq_ignore_ascii_case("system")) =>
        {
            rest.to_string()
        }
        _ => path,
    }
}

pub(super) fn validate(cle: &str, nom: &str, genre: &str, valeur: &Json) -> Result<(), String> {
    let path = normalize(cle);
    registry::sanitize_key_path(&path)?;
    if !registry::is_allowed_key_path(&path) {
        return Err(format!("clé hors des ruches admises : {cle}"));
    }
    registry::sanitize_value_name(nom)?;
    RegData::from_json(genre, valeur).map(|_| ())
}

pub(super) fn read(cle: &str, nom: &str, voulu: &Json) -> Result<OpState, String> {
    let path = normalize(cle);
    Ok(match registry::read_value(&path, nom)? {
        None => OpState { present: true, existe: Some(false), libelle: "absent".into(), ..Default::default() },
        Some(data) => {
            let libelle = data.display();
            let conforme = libelle.to_lowercase() == json_text(voulu).to_lowercase();
            OpState {
                present: true,
                existe: Some(true),
                valeur: Some(data.to_json()),
                genre: Some(data.genre().to_string()),
                libelle,
                conforme,
                ..Default::default()
            }
        }
    })
}

pub(super) fn apply(cle: &str, nom: &str, genre: &str, valeur: &Json) -> Result<(), String> {
    let data = RegData::from_json(genre, valeur)?;
    registry::write_value(&normalize(cle), nom, &data)
}

pub(super) fn restore(cle: &str, nom: &str, avant: &OpState) -> Result<(), String> {
    let path = normalize(cle);
    if avant.existe == Some(true) {
        let genre = avant.genre.as_deref().ok_or("genre d'avant inconnu")?;
        let valeur = avant.valeur.as_ref().ok_or("valeur d'avant inconnue")?;
        registry::write_value(&path, nom, &RegData::from_json(genre, valeur)?)
    } else if registry::read_value(&path, nom)?.is_some() {
        registry::delete_value(&path, nom)
    } else {
        Ok(())
    }
}
