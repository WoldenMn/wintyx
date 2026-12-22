//! Etat `StartupApproved` d'une entree Run : c'est la que le Gestionnaire des taches
//! (et un plan de machine) marque une entree desactivee sans la deplacer.

use crate::utils::registry::{self, RegData};

const APPROVED: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

fn approved_key(location: &str) -> Option<String> {
    match location {
        "HKCU_Run" => Some(format!(r"HKCU\{APPROVED}")),
        "HKLM_Run" => Some(format!(r"HKLM\{APPROVED}")),
        _ => None,
    }
}

/// Premier octet impair : entree desactivee.
pub(super) fn disabled_bytes(octets: &[u8]) -> bool {
    octets.first().is_some_and(|b| b & 1 == 1)
}

pub(super) fn is_disabled(location: &str, name: &str) -> bool {
    let Some(key) = approved_key(location) else {
        return false;
    };
    match registry::read_value(&key, name) {
        Ok(Some(RegData::Binary(b))) => disabled_bytes(&b),
        Ok(_) => false,
        Err(e) => {
            crate::utils::logger::warn("startup", &format!("StartupApproved illisible pour {name} : {e}"));
            false
        }
    }
}

/// Remet l'entree « autorisee » (octets 2 puis zeros), comme le Gestionnaire des taches.
pub(super) fn enable(location: &str, name: &str) -> Result<(), String> {
    let key = approved_key(location).ok_or_else(|| format!("emplacement sans StartupApproved : {location}"))?;
    let mut octets = vec![0u8; 12];
    octets[0] = 2;
    registry::write_value(&key, name, &RegData::Binary(octets))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn octets_lus_comme_le_gestionnaire_des_taches() {
        assert!(disabled_bytes(&[3, 0, 0, 0]));
        assert!(!disabled_bytes(&[2, 0, 0, 0]));
        assert!(!disabled_bytes(&[]));
        assert!(!is_disabled("StartupFolder", "x"));
    }
}
