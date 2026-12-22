//! Format d'un plan de machine et de son instantane. Les noms de champs sont ceux
//! des fichiers JSON (plan et instantane), pour relire les plans existants et les
//! instantanes deja pris sans conversion.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;

/// Une operation typee d'un plan. Chaque variante sait se lire, s'appliquer et se
/// remettre (`ops`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Operation {
    #[serde(rename = "registre")]
    Registre { cle: String, nom: String, genre: String, valeur: Json },
    #[serde(rename = "service")]
    Service {
        nom: String,
        demarrage: String,
        #[serde(default)]
        arreter: bool,
    },
    #[serde(rename = "tache")]
    Tache { chemin: String, nom: String },
    #[serde(rename = "demarrage")]
    Demarrage { ruche: String, nom: String },
    #[serde(rename = "demarrage-store")]
    DemarrageStore { paquet: String, tache: String },
    #[serde(rename = "appx")]
    Appx { nom: String },
}

impl Operation {
    pub fn is_appx(&self) -> bool {
        matches!(self, Operation::Appx { .. })
    }

    /// Cle d'identite d'une operation (dedoublonnage de l'etat voulu de la garde).
    pub fn identity(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanElement {
    pub id: String,
    #[serde(default)]
    pub famille: String,
    #[serde(default)]
    pub defaut: bool,
    #[serde(default)]
    pub titre: String,
    #[serde(default)]
    pub pourquoi: String,
    #[serde(default)]
    pub gain: String,
    #[serde(default)]
    pub origine: String,
    pub operations: Vec<Operation>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NonTouche {
    pub nom: String,
    #[serde(default)]
    pub raison: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MachinePlan {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    #[serde(default)]
    pub sources: Vec<String>,
    pub elements: Vec<PlanElement>,
    #[serde(default)]
    pub non_touche: Vec<NonTouche>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// Etat lu d'une operation. Seuls `present`, `conforme` et `libelle` servent a
/// toutes ; les autres champs gardent ce qu'il faut pour remettre l'etat d'avant.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpState {
    pub present: bool,
    #[serde(default)]
    pub conforme: bool,
    #[serde(default)]
    pub libelle: String,
    #[serde(default, skip_serializing_if = "is_false")]
    pub erreur: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existe: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub valeur: Option<Json>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etat: Option<Json>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nom_reel: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub octets: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub complet: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub famille: Option<String>,
}

impl OpState {
    pub fn absent(libelle: &str) -> Self {
        OpState { present: false, conforme: true, libelle: libelle.to_string(), ..Default::default() }
    }

    pub fn illisible(message: &str) -> Self {
        OpState { present: false, conforme: false, erreur: true, libelle: format!("illisible : {message}"), ..Default::default() }
    }

    pub fn etat_texte(&self) -> Option<&str> {
        self.etat.as_ref().and_then(Json::as_str)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mesure {
    pub date: String,
    pub processus: u32,
    pub ram_utilisee_go: f64,
    pub services_lances: u32,
}

/// Une operation faite (ou tentee) pendant une application.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FaitOp {
    pub op: Operation,
    pub quoi: String,
    #[serde(default)]
    pub avant: Option<OpState>,
    #[serde(default)]
    pub apres: Option<OpState>,
    pub resultat: String,
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstantaneElement {
    pub id: String,
    #[serde(default)]
    pub titre: String,
    #[serde(default)]
    pub operations: Vec<FaitOp>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Instantane {
    pub mode: String,
    #[serde(default)]
    pub mesure_avant: Option<Mesure>,
    #[serde(default)]
    pub point_restauration: Option<String>,
    #[serde(default)]
    pub elements: Vec<InstantaneElement>,
    #[serde(default)]
    pub mesure_apres: Option<Mesure>,
}

/// Une operation que la garde a remise : ce qu'elle a trouve et ce qu'elle a remis.
/// `avant` garde l'etat complet trouve, pour « Remettre ma valeur » ; il reste dans
/// `garde-etat.json` et n'est pas decrit cote TypeScript (`trouve` en donne le libelle).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct RemiseGarde {
    pub quoi: String,
    pub element: String,
    pub identite: String,
    pub trouve: String,
    pub remis: String,
    #[specta(skip)]
    pub avant: OpState,
}

/// Bilan d'un passage de la garde (`garde-etat.json`). `laisses` compte les
/// operations sautees parce que l'utilisateur les a laissees (`gardeLaisses`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct BilanGarde {
    pub date: String,
    pub verifies: u32,
    pub remis: u32,
    pub erreurs: u32,
    pub applis_revenues: Vec<String>,
    #[serde(default)]
    pub laisses: u32,
    #[serde(default)]
    pub remises: Vec<RemiseGarde>,
}
