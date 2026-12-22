//! Les six types d'operation d'un plan de machine : lecture de l'etat, application,
//! retour a l'etat d'avant, comparaison et libelle. Un sous-module par type.

mod appx;
mod demarrage;
mod registre;
mod service;
mod store;
mod tache;

use super::types::{OpState, Operation};

/// Contexte d'un passage : garde la liste des applis du Store, lue une fois.
#[derive(Default)]
pub struct Ctx {
    appx: Option<Vec<appx::Paquet>>,
}

pub fn read(op: &Operation, ctx: &mut Ctx) -> Result<OpState, String> {
    match op {
        Operation::Registre { cle, nom, valeur, .. } => registre::read(cle, nom, valeur),
        Operation::Service { nom, demarrage, .. } => service::read(nom, demarrage),
        Operation::Tache { chemin, nom } => tache::read(chemin, nom),
        Operation::Demarrage { ruche, nom } => demarrage::read(ruche, nom),
        Operation::DemarrageStore { paquet, tache } => store::read(paquet, tache),
        Operation::Appx { nom } => appx::read(nom, ctx),
    }
}

/// Lecture qui ne leve jamais : un echec devient un etat « illisible ».
pub fn read_or_illisible(op: &Operation, ctx: &mut Ctx) -> OpState {
    read(op, ctx).unwrap_or_else(|e| OpState::illisible(&e))
}

pub fn apply(op: &Operation, avant: &OpState, ctx: &mut Ctx) -> Result<(), String> {
    match op {
        Operation::Registre { cle, nom, genre, valeur } => registre::apply(cle, nom, genre, valeur),
        Operation::Service { nom, demarrage, arreter } => service::apply(nom, demarrage, *arreter, avant),
        Operation::Tache { chemin, .. } => tache::apply(chemin, avant),
        Operation::Demarrage { ruche, nom } => demarrage::apply(ruche, nom),
        Operation::DemarrageStore { paquet, tache } => store::apply(paquet, tache),
        Operation::Appx { .. } => appx::apply(avant, ctx),
    }
}

pub fn restore(op: &Operation, avant: &OpState) -> Result<(), String> {
    match op {
        Operation::Registre { cle, nom, .. } => registre::restore(cle, nom, avant),
        Operation::Service { nom, .. } => service::restore(nom, avant),
        Operation::Tache { chemin, .. } => tache::restore(chemin, avant),
        Operation::Demarrage { ruche, nom } => demarrage::restore(ruche, nom, avant),
        Operation::DemarrageStore { paquet, tache } => store::restore(paquet, tache, avant),
        Operation::Appx { .. } => appx::restore(avant),
    }
}

/// L'etat relu apres un retour arriere est-il celui d'avant ?
pub fn same_state(op: &Operation, avant: &OpState, relu: &OpState) -> bool {
    match op {
        Operation::Tache { .. } => (avant.etat_texte() == Some("Disabled")) == (relu.etat_texte() == Some("Disabled")),
        Operation::Service { .. } => {
            avant.mode == relu.mode && (avant.etat_texte() != Some("Running") || relu.etat_texte() == Some("Running"))
        }
        _ => avant.libelle == relu.libelle,
    }
}

/// Verifie qu'une operation ne vise que des cibles nommables sans risque.
pub fn validate(op: &Operation) -> Result<(), String> {
    match op {
        Operation::Registre { cle, nom, genre, valeur } => registre::validate(cle, nom, genre, valeur),
        Operation::Service { nom, demarrage, .. } => service::validate(nom, demarrage),
        Operation::Tache { chemin, nom } => tache::validate(chemin, nom),
        Operation::Demarrage { ruche, nom } => demarrage::validate(ruche, nom),
        Operation::DemarrageStore { paquet, tache } => store::validate(paquet, tache),
        Operation::Appx { nom } => appx::validate(nom),
    }
}

pub(super) fn json_text(v: &serde_json::Value) -> String {
    match v {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Null => String::new(),
        autre => autre.to_string(),
    }
}

/// Libelle humain d'une operation, repris tel quel dans le journal et l'instantane.
pub fn describe(op: &Operation) -> String {
    match op {
        Operation::Registre { cle, nom, valeur, .. } => {
            format!("Registre {}\\{} = {}", registre::short_key(cle), nom, json_text(valeur))
        }
        Operation::Service { nom, demarrage, arreter } => {
            format!("Service « {nom} » : {demarrage}{}", if *arreter { ", arrêté" } else { "" })
        }
        Operation::Tache { chemin, nom } => format!("Tâche {chemin}{nom} : désactivée"),
        Operation::Demarrage { nom, .. } => format!("Démarrage « {nom} » : désactivé"),
        Operation::DemarrageStore { paquet, .. } => {
            let court = paquet.split('_').next().unwrap_or(paquet);
            format!("Démarrage de l'appli {court} : désactivé")
        }
        Operation::Appx { nom } => format!("Appli du Store {nom} : désinstallée"),
    }
}

/// Caracteres admis dans un nom passe entre guillemets a une commande : ASCII
/// imprimable sans guillemet, apostrophe, accent grave ni metacaractere shell.
pub(super) fn check_text(quoi: &str, texte: &str, extra: &str) -> Result<(), String> {
    let ok = !texte.trim().is_empty()
        && texte.len() <= 260
        && texte.chars().all(|c| c.is_ascii_alphanumeric() || " -_.".contains(c) || extra.contains(c));
    if ok {
        Ok(())
    } else {
        Err(format!("{quoi} refusé (caractères non admis) : {texte}"))
    }
}

#[cfg(test)]
mod tests;
