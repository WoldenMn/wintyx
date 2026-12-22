//! Verbes de la ligne de commande pour la garde : apercu, etat, et garder un
//! reglage a sa facon (`garde-laisser`, `garde-suivre`, `garde-laisses`), sans
//! droits administrateur pour ces trois-la.

use super::super::garde::{self, Contexte};
use super::super::types::PlanElement;
use super::super::{garde_gestes, reglages, storage};
use super::{Args, Sortie};

fn dire_note(note: &Option<String>) {
    if let Some(n) = note {
        println!("   {n}");
    }
}

/// Element d'un plan installe ; `--plan <nom>` departage un id porte par plusieurs plans.
fn trouver_element(args: &Args, id: &str) -> Result<(String, PlanElement), String> {
    let noms = match args.value("--plan") {
        Some(n) => vec![n.to_string()],
        None => storage::list(),
    };
    let mut trouves = Vec::new();
    let mut illisibles = String::new();
    for nom in noms {
        match storage::load(&nom) {
            Ok(plan) => trouves.extend(plan.elements.into_iter().find(|e| e.id == id).map(|e| (nom, e))),
            Err(e) => illisibles.push_str(&format!("\n   plan {nom} : {e}")),
        }
    }
    match trouves.len() {
        0 => Err(format!("élément « {id} » absent des plans installés (wintyx-cli plan apercu <nom> les liste){illisibles}")),
        1 => Ok(trouves.remove(0)),
        _ => Err(format!("élément « {id} » présent dans plusieurs plans : précise --plan <nom>")),
    }
}

fn id_attendu(args: &Args) -> Result<&str, String> {
    args.positional.get(2).map(String::as_str).ok_or_else(|| "id de l'élément attendu".to_string())
}

pub(super) fn verbe(verbe: &str, args: &Args, essai: bool) -> Option<Result<Sortie, String>> {
    let r = match verbe {
        "garde-apercu" => apercu(essai),
        "garde-etat" => etat(),
        "garde-laisser" => laisser(args),
        "garde-suivre" => suivre(args),
        "garde-laisses" => lister(),
        _ => return None,
    };
    Some(r)
}

fn apercu(essai: bool) -> Result<Sortie, String> {
    let a = garde::apercu(&Contexte::courant(essai));
    println!(
        "Garde, sans rien écrire : {} vérifiée(s), {} à remettre, {} appli(s) revenue(s), laissé(s) : {}.",
        a.verifies,
        a.a_remettre.len(),
        a.revenues.len(),
        a.laisses.len()
    );
    dire_note(&a.note);
    a.a_remettre.iter().for_each(|d| println!("   à remettre : {d}"));
    a.revenues.iter().for_each(|r| println!("   revenue : {r}"));
    a.laisses.iter().for_each(|l| println!("   laissé : {l}"));
    Ok(Sortie::Ok)
}

fn etat() -> Result<Sortie, String> {
    println!("Tâche {} : {}", garde::NOM_TACHE, garde::etat_tache()?);
    if let Some(b) = garde::dernier_bilan() {
        println!(
            "Dernier passage {} : {} vérifiés, {} remis, {} laissé(s), {} erreur(s), applis revenues : {}",
            b.date,
            b.verifies,
            b.remis,
            b.laisses,
            b.erreurs,
            b.applis_revenues.join(", ")
        );
        b.remises.iter().for_each(|r| println!("   remis : {} (trouvé : {}, remis : {})", r.quoi, r.trouve, r.remis));
    }
    Ok(Sortie::Ok)
}

fn laisser(args: &Args) -> Result<Sortie, String> {
    let id = id_attendu(args)?;
    let (nom, e) = trouver_element(args, id)?;
    let (n, note) = garde_gestes::laisser_element(&reglages::path(), &e)?;
    println!("La garde laisse {n} opération(s) de « {id} » (plan {nom}) comme elles sont.");
    dire_note(&note);
    println!("Pour qu'elle les suive de nouveau : wintyx-cli plan garde-suivre {id}");
    Ok(Sortie::Ok)
}

fn suivre(args: &Args) -> Result<Sortie, String> {
    let path = reglages::path();
    let (n, note, quoi) = if args.has("--tout") {
        let (n, note) = garde_gestes::suivre_tout(&path)?;
        (n, note, "tout".to_string())
    } else {
        let id = id_attendu(args)?;
        let trouve = trouver_element(args, id);
        let element = trouve.as_ref().ok().map(|(_, e)| e);
        let (n, note) = garde_gestes::suivre_element(&path, id, element)?;
        if n == 0 {
            trouve?;
        }
        (n, note, format!("« {id} »"))
    };
    if n == 0 {
        println!("Rien n'était laissé ({quoi}) : rien à changer.");
    } else {
        println!("La garde suit de nouveau {quoi} : {n} opération(s) remise(s) sous sa garde.");
    }
    dire_note(&note);
    Ok(Sortie::Ok)
}

fn lister() -> Result<Sortie, String> {
    let laisses = reglages::laisses(&reglages::path());
    if laisses.liste.is_empty() {
        println!("Rien n'est laissé : la garde suit tout ce qui a été validé.");
    } else {
        println!("Laissé(s) par la garde : {}", laisses.liste.len());
        for l in &laisses.liste {
            println!("   {:<22} {}  ({}, le {})", l.element, l.quoi, l.geste, l.le.replace('T', " "));
        }
    }
    dire_note(&laisses.note);
    println!("Réglages : {}", reglages::path().display());
    Ok(Sortie::Ok)
}
