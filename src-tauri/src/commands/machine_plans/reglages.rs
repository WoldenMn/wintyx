//! Reglages de l'utilisateur, `%APPDATA%\Wintyx\reglages.json`, lisibles et
//! modifiables a la main : `publierEtat` et `gardeLaisses` (operations que la garde
//! du lundi laisse comme l'utilisateur les a mises).
//!
//! Lecture tolerante : un fichier absent, vide ou illisible ne laisse rien et le
//! dit. Ecriture atomique qui garde toutes les autres cles ; un fichier illisible
//! n'est jamais remplace en silence, il est mis de cote en
//! `reglages.json.illisible-<date>` avant d'ecrire un fichier neuf.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub const CLE_LAISSES: &str = "gardeLaisses";
pub const CLE_PUBLIER: &str = "publierEtat";
const CLE_AIDE: &str = "_aide";

/// Geste qui a sorti une operation de la garde.
pub const GESTE_LAISSE: &str = "laissé";
pub const GESTE_VALEUR_REMISE: &str = "valeur remise";

static ECRITURE: Mutex<()> = Mutex::new(());

pub fn path() -> PathBuf {
    crate::utils::paths::wintyx_roaming_dir().join("reglages.json")
}

/// Une operation que la garde laisse : identite (celle de `Operation::identity()`),
/// element du plan, libelle lisible et date du geste.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Laisse {
    pub identite: String,
    #[serde(default)]
    pub element: String,
    #[serde(default)]
    pub quoi: String,
    #[serde(default)]
    pub le: String,
    #[serde(default)]
    pub geste: String,
}

impl Laisse {
    pub fn new(identite: String, element: &str, quoi: String, geste: &str) -> Self {
        Laisse {
            identite,
            element: element.to_string(),
            quoi,
            le: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
            geste: geste.to_string(),
        }
    }
}

/// Ce que la lecture a trouve. `Inaccessible` : le fichier existe mais n'a pas pu
/// etre ouvert (verrou, droits) ; son contenu est peut-etre bon, donc rien ne
/// l'ecarte ni ne l'ecrit.
#[derive(Debug, Clone, PartialEq)]
pub enum Lecture {
    Absent,
    Vide,
    Lu(Map<String, Value>),
    Illisible(String),
    Inaccessible(String),
}

pub fn lire(path: &Path) -> Lecture {
    let texte = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Lecture::Absent,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => return Lecture::Illisible("le fichier n'est pas en UTF-8".into()),
        Err(e) => return Lecture::Inaccessible(e.to_string()),
    };
    let texte = texte.trim_start_matches('\u{feff}').trim();
    if texte.is_empty() {
        return Lecture::Vide;
    }
    match serde_json::from_str::<Value>(texte) {
        Ok(Value::Object(map)) => Lecture::Lu(map),
        Ok(_) => Lecture::Illisible("le fichier n'est pas un objet JSON".into()),
        Err(e) => Lecture::Illisible(e.to_string()),
    }
}

/// Operations laissees, et ce qu'il faut dire quand la liste n'a pas pu etre lue.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Laisses {
    pub liste: Vec<Laisse>,
    pub note: Option<String>,
}

impl Laisses {
    pub fn identites(&self) -> HashSet<String> {
        self.liste.iter().map(|l| l.identite.clone()).collect()
    }
}

pub fn laisses(path: &Path) -> Laisses {
    let map = match lire(path) {
        Lecture::Absent | Lecture::Vide => return Laisses::default(),
        Lecture::Illisible(e) | Lecture::Inaccessible(e) => {
            return Laisses {
                liste: Vec::new(),
                note: Some(format!("reglages.json illisible ({e}) : rien n'est laissé, la garde suit tout")),
            }
        }
        Lecture::Lu(map) => map,
    };
    match map.get(CLE_LAISSES) {
        None => Laisses::default(),
        Some(Value::Array(entrees)) => {
            let mut liste = Vec::new();
            let mut ignorees = 0;
            for v in entrees {
                match serde_json::from_value::<Laisse>(v.clone()) {
                    Ok(l) if !l.identite.trim().is_empty() => liste.push(l),
                    _ => ignorees += 1,
                }
            }
            let note = (ignorees > 0).then(|| format!("{ignorees} ligne(s) de gardeLaisses illisible(s), ignorée(s)"));
            Laisses { liste, note }
        }
        Some(_) => Laisses {
            liste: Vec::new(),
            note: Some("gardeLaisses n'est pas une liste dans reglages.json : rien n'est laissé, la garde suit tout".into()),
        },
    }
}

/// `publierEtat`, vrai par defaut ; un reglage illisible le laisse vrai.
pub fn publier_etat(path: &Path) -> bool {
    match lire(path) {
        Lecture::Lu(map) => map.get(CLE_PUBLIER).and_then(Value::as_bool).unwrap_or(true),
        _ => true,
    }
}

fn aide() -> Value {
    serde_json::json!({
        "publierEtat": "true (défaut) : Wintyx écrit un résumé sans donnée identifiante dans %LOCALAPPDATA%\\Wintyx\\etat.json, pour un outil de supervision. false : il ne l'écrit pas.",
        "gardeLaisses": "Les réglages que la garde du lundi laisse comme tu les as mis, une ligne par opération (identite, element, quoi, le, geste). Pour qu'elle suive de nouveau un réglage, retire sa ligne, ou rallume « Suivi par la garde » sur sa carte dans Wintyx. Liste vide : la garde suit tout."
    })
}

fn mettre_de_cote(path: &Path) -> Result<PathBuf, String> {
    let nom = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "reglages.json".into());
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let mut cible = path.with_file_name(format!("{nom}.illisible-{stamp}"));
    let mut n = 2;
    while cible.exists() {
        cible = path.with_file_name(format!("{nom}.illisible-{stamp}-{n}"));
        n += 1;
    }
    std::fs::rename(path, &cible).map_err(|e| format!("reglages.json illisible, non mis de côté : {e}"))?;
    Ok(cible)
}

/// Lit, modifie et reecrit le fichier, `_aide` en tete. Rend la phrase a dire si
/// un fichier illisible a ete mis de cote.
pub fn modifier(path: &Path, f: impl FnOnce(&mut Map<String, Value>) -> Result<(), String>) -> Result<Option<String>, String> {
    let _verrou = ECRITURE.lock().unwrap_or_else(|p| p.into_inner());
    let (mut map, note) = match lire(path) {
        Lecture::Absent | Lecture::Vide => (Map::new(), None),
        Lecture::Lu(map) => (map, None),
        Lecture::Inaccessible(e) => return Err(format!("reglages.json inaccessible, rien n'a été écrit : {e}")),
        Lecture::Illisible(e) => {
            let cote = mettre_de_cote(path)?;
            let note = format!("reglages.json était illisible ({e}) : mis de côté en {}, un fichier neuf le remplace", cote.display());
            crate::utils::logger::warn("machine_plans", &note);
            (Map::new(), Some(note))
        }
    };
    f(&mut map)?;
    let mut sortie = Map::new();
    sortie.insert(CLE_AIDE.into(), aide());
    for (k, v) in map {
        if k != CLE_AIDE {
            sortie.insert(k, v);
        }
    }
    let texte = serde_json::to_string_pretty(&Value::Object(sortie)).map_err(|e| e.to_string())?;
    crate::utils::fs_atomic::write_atomic(path, texte.as_bytes()).map_err(|e| format!("reglages.json : {e}"))?;
    Ok(note)
}

fn liste_brute(map: &mut Map<String, Value>) -> Result<&mut Vec<Value>, String> {
    let v = map.entry(CLE_LAISSES).or_insert_with(|| Value::Array(Vec::new()));
    match v {
        Value::Array(a) => Ok(a),
        _ => Err("gardeLaisses n'est pas une liste dans reglages.json : corrige-la ou retire la clé, rien n'a été écrit".into()),
    }
}

fn identite_de(v: &Value) -> Option<&str> {
    v.get("identite").and_then(Value::as_str)
}

/// Ajoute des operations laissees ; une identite deja presente est remplacee.
pub fn laisser(path: &Path, entrees: Vec<Laisse>) -> Result<Option<String>, String> {
    modifier(path, |map| {
        let liste = liste_brute(map)?;
        for l in entrees {
            liste.retain(|v| identite_de(v) != Some(l.identite.as_str()));
            liste.push(serde_json::to_value(&l).map_err(|e| e.to_string())?);
        }
        Ok(())
    })
}

/// Retire les lignes que `retirer` designe (une ligne illisible reste) ; rend le
/// nombre de lignes retirees. Rien a retirer : rien n'est ecrit.
pub fn suivre(path: &Path, retirer: impl Fn(&Laisse) -> bool) -> Result<(usize, Option<String>), String> {
    let lus = laisses(path);
    if !lus.liste.iter().any(&retirer) {
        return Ok((0, lus.note));
    }
    let mut retirees = 0;
    let note = modifier(path, |map| {
        let liste = liste_brute(map)?;
        let avant = liste.len();
        liste.retain(|v| !serde_json::from_value::<Laisse>(v.clone()).is_ok_and(|l| retirer(&l)));
        retirees = avant - liste.len();
        Ok(())
    })?;
    Ok((retirees, note))
}

#[cfg(test)]
#[path = "reglages_tests.rs"]
mod tests;
