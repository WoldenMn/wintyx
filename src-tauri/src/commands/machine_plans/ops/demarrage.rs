//! Operation `demarrage` : une entree Run marquee desactivee dans `StartupApproved`,
//! comme le fait le Gestionnaire des taches ; l'entree elle-meme n'est pas touchee.

use std::time::{SystemTime, UNIX_EPOCH};

use super::super::b64;
use super::super::types::OpState;
use crate::utils::registry::{self, RegData};

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";

/// Cle Run et cle `StartupApproved` d'une ruche de plan (`HKCU:Run`, `HKLM:Run`, `HKLM:Run32`).
pub(crate) fn keys(ruche: &str) -> Result<(String, String), String> {
    match ruche {
        "HKCU:Run" => Ok((r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run".into(), format!(r"HKCU\{APPROVED}\Run"))),
        "HKLM:Run" => Ok((r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Run".into(), format!(r"HKLM\{APPROVED}\Run"))),
        "HKLM:Run32" => Ok((
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run".into(),
            format!(r"HKLM\{APPROVED}\Run32"),
        )),
        autre => Err(format!("ruche de démarrage inconnue : {autre}")),
    }
}

pub(super) fn validate(ruche: &str, nom: &str) -> Result<(), String> {
    keys(ruche)?;
    registry::sanitize_value_name(nom).map(|_| ())
}

/// Premier octet impair : entree desactivee (format de `StartupApproved`).
pub(crate) fn is_disabled(octets: &[u8]) -> bool {
    octets.first().is_some_and(|b| b & 1 == 1)
}

pub(super) fn read(ruche: &str, nom: &str) -> Result<OpState, String> {
    let (run, approved) = keys(ruche)?;
    if registry::read_value(&run, nom)?.is_none() {
        return Ok(OpState::absent("absente"));
    }
    let octets = match registry::read_value(&approved, nom)? {
        Some(RegData::Binary(b)) => Some(b),
        _ => None,
    };
    let coupe = octets.as_deref().is_some_and(is_disabled);
    Ok(OpState {
        present: true,
        conforme: coupe,
        libelle: if coupe { "désactivé" } else { "actif" }.into(),
        octets: octets.map(|b| b64::encode(&b)),
        ..Default::default()
    })
}

/// Octets d'une entree desactivee : 3, trois zeros, puis la date FILETIME du geste.
pub(super) fn disabled_bytes(now: SystemTime) -> Vec<u8> {
    const EPOCH_FILETIME: u64 = 116_444_736_000_000_000;
    let since = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    let filetime = EPOCH_FILETIME + since.as_nanos() as u64 / 100;
    let mut octets = vec![3, 0, 0, 0];
    octets.extend_from_slice(&filetime.to_le_bytes());
    octets
}

pub(super) fn apply(ruche: &str, nom: &str) -> Result<(), String> {
    let (_, approved) = keys(ruche)?;
    registry::write_value(&approved, nom, &RegData::Binary(disabled_bytes(SystemTime::now())))
}

pub(super) fn restore(ruche: &str, nom: &str, avant: &OpState) -> Result<(), String> {
    let (_, approved) = keys(ruche)?;
    match &avant.octets {
        Some(texte) => registry::write_value(&approved, nom, &RegData::Binary(b64::decode(texte)?)),
        None => registry::delete_value(&approved, nom),
    }
}
