//! Plans de machine prives : `%APPDATA%\Wintyx\plans\<nom>.json`. Rien de propre a
//! une machine n'entre dans le depot : les plans vivent chez l'utilisateur.

use std::path::{Path, PathBuf};

use super::ops;
use super::types::MachinePlan;

pub fn plans_dir() -> PathBuf {
    crate::utils::paths::wintyx_roaming_dir().join("plans")
}

pub fn validate_nom(nom: &str) -> Result<(), String> {
    let ok = !nom.is_empty() && nom.len() <= 64 && nom.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c));
    if ok {
        Ok(())
    } else {
        Err(format!("nom de plan refusé (lettres, chiffres, - et _) : {nom}"))
    }
}

/// Lit et controle un plan : identifiants uniques, chaque operation validee.
pub fn parse_plan(texte: &str) -> Result<MachinePlan, String> {
    let plan: MachinePlan = serde_json::from_str(texte.trim_start_matches('\u{feff}')).map_err(|e| format!("plan illisible : {e}"))?;
    let mut vus = std::collections::HashSet::new();
    for e in &plan.elements {
        if !vus.insert(e.id.as_str()) {
            return Err(format!("identifiant en double : {}", e.id));
        }
        for op in &e.operations {
            ops::validate(op).map_err(|m| format!("{} : {m}", e.id))?;
        }
    }
    Ok(plan)
}

pub fn load_file(path: &Path) -> Result<MachinePlan, String> {
    let texte = std::fs::read_to_string(path).map_err(|e| format!("{} : {e}", path.display()))?;
    parse_plan(&texte)
}

pub fn plan_path(nom: &str) -> Result<PathBuf, String> {
    validate_nom(nom)?;
    Ok(plans_dir().join(format!("{nom}.json")))
}

pub fn load(nom: &str) -> Result<MachinePlan, String> {
    let path = plan_path(nom)?;
    if !path.exists() {
        return Err(format!("plan « {nom} » introuvable dans {}", plans_dir().display()));
    }
    load_file(&path)
}

/// Noms des plans installes, tries.
pub fn list() -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(plans_dir()) else {
        return Vec::new();
    };
    let mut noms: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| {
            let p = e.path();
            (p.extension().and_then(|x| x.to_str()) == Some("json"))
                .then(|| p.file_stem().and_then(|s| s.to_str()).map(str::to_string))
                .flatten()
        })
        .filter(|n| validate_nom(n).is_ok())
        .collect();
    noms.sort();
    noms
}

/// Copie un plan controle dans le dossier des plans. Un plan deja present n'est
/// remplace que sur demande.
pub fn import(source: &Path, nom: &str, remplacer: bool) -> Result<PathBuf, String> {
    let texte = std::fs::read_to_string(source).map_err(|e| format!("{} : {e}", source.display()))?;
    parse_plan(&texte)?;
    let cible = plan_path(nom)?;
    if cible.exists() && !remplacer {
        return Err(format!("le plan « {nom} » existe déjà : ajoute --remplacer pour l'écraser"));
    }
    std::fs::create_dir_all(plans_dir()).map_err(|e| e.to_string())?;
    crate::utils::fs_atomic::write_atomic(&cible, texte.trim_start_matches('\u{feff}').as_bytes())
        .map_err(|e| format!("{} : {e}", cible.display()))?;
    Ok(cible)
}
