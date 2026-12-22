//! Ligne de commande `wintyx-cli` : applique un plan de machine sans ecran, par
//! exemple dans une session SSH, et sert d'executable a la garde planifiee.
//! Codes de sortie : 0 tout bon, 1 fini avec des erreurs, 2 entree ou droits refuses.

use std::path::PathBuf;

use super::engine::{self, Selection};
use super::{garde, journal, storage};

const AIDE: &str = "\
wintyx-cli plan lister
wintyx-cli plan apercu (<nom> | --fichier <plan.json>) [--json]
wintyx-cli plan appliquer (<nom> | --fichier <plan.json>) (--ids a,b | --defaut | --tout) [--banc] [--json]
wintyx-cli plan annuler (<instantane.json> | --dernier) [--banc]
wintyx-cli plan applications [--banc]
wintyx-cli plan garde [--banc]
wintyx-cli plan garde-apercu [--banc]
wintyx-cli plan garde-etat | garde-activer | garde-couper
wintyx-cli plan garde-laisser <id-element> [--plan <nom>]
wintyx-cli plan garde-suivre (<id-element> | --tout) [--plan <nom>]
wintyx-cli plan garde-laisses
wintyx-cli plan importer <plan.json> --nom <nom> [--remplacer]
wintyx-cli --version

Essai a blanc, rien d'ecrit : plan apercu, plan garde-apercu.
--banc : ECRIT sur la machine, mais sans droits ni point de restauration, journaux dans %TEMP%\\Wintyx-essai (banc d'essai).
--essai : ancien nom de --banc, toujours accepte.
garde-laisser : la garde laisse cet element comme tu l'as mis ; garde-suivre le remet sous sa garde ; garde-laisses liste ce qui est laisse. Sans droits : seul %APPDATA%\\Wintyx\\reglages.json (gardeLaisses) est ecrit.";

/// Chemin de `wintyx-cli.exe`, installe a cote de `wintyx.exe`.
pub fn cli_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("exécutable introuvable : {e}"))?;
    let dir = exe.parent().ok_or("dossier de l'exécutable introuvable")?;
    let cli = dir.join("wintyx-cli.exe");
    if cli.exists() {
        Ok(cli)
    } else {
        Err(format!("wintyx-cli.exe absent de {}", dir.display()))
    }
}

struct Args {
    positional: Vec<String>,
    flags: Vec<(String, Option<String>)>,
}

impl Args {
    fn parse(raw: &[String]) -> Self {
        const AVEC_VALEUR: &[&str] = &["--fichier", "--ids", "--nom", "--plan"];
        let mut args = Args { positional: Vec::new(), flags: Vec::new() };
        let mut it = raw.iter();
        while let Some(a) = it.next() {
            if AVEC_VALEUR.contains(&a.as_str()) {
                args.flags.push((a.clone(), it.next().cloned()));
            } else if a.starts_with("--") {
                args.flags.push((a.clone(), None));
            } else {
                args.positional.push(a.clone());
            }
        }
        args
    }

    fn has(&self, flag: &str) -> bool {
        self.flags.iter().any(|(f, _)| f == flag)
    }

    fn value(&self, flag: &str) -> Option<&str> {
        self.flags.iter().find(|(f, _)| f == flag).and_then(|(_, v)| v.as_deref())
    }
}

fn load(args: &Args, index: usize) -> Result<super::types::MachinePlan, String> {
    match (args.value("--fichier"), args.positional.get(index)) {
        (Some(f), _) => storage::load_file(&PathBuf::from(f)),
        (None, Some(nom)) => storage::load(nom),
        (None, None) => Err("nom du plan ou --fichier attendu".into()),
    }
}

fn selection(args: &Args) -> Result<Selection, String> {
    match (args.value("--ids"), args.has("--defaut"), args.has("--tout")) {
        (Some(ids), false, false) => Ok(Selection::Ids(ids.split(',').map(str::trim).filter(|s| !s.is_empty()).map(String::from).collect())),
        (None, true, false) => Ok(Selection::Defaut),
        (None, false, true) => Ok(Selection::Tout),
        _ => Err("choisis un seul de --ids a,b, --defaut ou --tout".into()),
    }
}

fn print_json<T: serde::Serialize>(valeur: &T) -> Result<(), String> {
    println!("{}", serde_json::to_string_pretty(valeur).map_err(|e| e.to_string())?);
    Ok(())
}

const AVERTISSEMENT_ESSAI: &str = "--essai est l'ancien nom de --banc : il ecrit vraiment sur la machine, sans droits ni point de restauration. L'essai a blanc est `plan apercu` (ou `plan garde-apercu`).";

fn mode_banc(args: &Args) -> (bool, Option<&'static str>) {
    if args.has("--banc") {
        (true, None)
    } else if args.has("--essai") {
        (true, Some(AVERTISSEMENT_ESSAI))
    } else {
        (false, None)
    }
}

enum Sortie {
    Ok,
    Erreurs,
}

fn plan(args: &Args) -> Result<Sortie, String> {
    let (essai, avertissement) = mode_banc(args);
    if let Some(a) = avertissement {
        eprintln!("{a}");
    }
    let echo = !args.has("--json");
    let verbe = args.positional.get(1).map(String::as_str).unwrap_or("");
    if let Some(r) = cli_garde::verbe(verbe, args, essai) {
        return r;
    }
    match verbe {
        "lister" => {
            storage::list().iter().for_each(|n| println!("{n}"));
            Ok(Sortie::Ok)
        }
        "apercu" => {
            let plan = load(args, 2)?;
            let elements = engine::apercu(&plan);
            super::etat::publier_apercu(&plan, &elements);
            if args.has("--json") {
                print_json(&serde_json::json!({ "mesure": journal::mesure(), "elements": elements }))?;
            } else {
                elements.iter().for_each(|e| println!("{:<22} {}", e.id, e.resume));
            }
            Ok(Sortie::Ok)
        }
        "appliquer" => {
            let plan = load(args, 2)?;
            let rapport = engine::appliquer(&plan, &selection(args)?, essai, echo)?;
            if !essai {
                super::etat::publier_apercu(&plan, &engine::apercu(&plan));
            }
            if args.has("--json") {
                print_json(&rapport)?;
            }
            Ok(if rapport.erreurs > 0 { Sortie::Erreurs } else { Sortie::Ok })
        }
        "annuler" => {
            let path = if args.has("--dernier") {
                journal::applications(&journal::journaux_dir(essai))
                    .into_iter()
                    .rev()
                    .find(|d| !journal::est_annule(d))
                    .map(|d| d.join("instantane.json"))
                    .ok_or("aucune application à annuler")?
            } else {
                PathBuf::from(args.positional.get(2).ok_or("instantané ou --dernier attendu")?)
            };
            let (_, erreurs) = engine::annuler(&path, essai, echo)?;
            Ok(if erreurs > 0 { Sortie::Erreurs } else { Sortie::Ok })
        }
        "applications" => {
            for d in journal::applications(&journal::journaux_dir(essai)) {
                println!("{}{}", d.display(), if journal::est_annule(&d) { "  (annulée)" } else { "" });
            }
            Ok(Sortie::Ok)
        }
        "garde" => {
            let bilan = garde::garde(essai, echo)?;
            Ok(if bilan.erreurs > 0 { Sortie::Erreurs } else { Sortie::Ok })
        }
        "garde-activer" => {
            println!("Garde : {}, chaque lundi à 12:00, rattrapée au démarrage suivant si le PC était éteint.", garde::activer(&cli_path()?)?);
            Ok(Sortie::Ok)
        }
        "garde-couper" => {
            match garde::couper()?.as_str() {
                "absente" => println!("Garde jamais activée : rien à couper."),
                etat => println!("Garde : {etat} (réactivable par garde-activer, rien n'est supprimé)."),
            }
            Ok(Sortie::Ok)
        }
        "importer" => {
            let source = args.positional.get(2).ok_or("fichier du plan attendu")?;
            let nom = args.value("--nom").ok_or("--nom attendu")?;
            let cible = storage::import(&PathBuf::from(source), nom, args.has("--remplacer"))?;
            println!("Plan « {nom} » importé : {}", cible.display());
            Ok(Sortie::Ok)
        }
        _ => Err(format!("commande inconnue : plan {verbe}\n\n{AIDE}")),
    }
}

/// Point d'entree : rend le code de sortie du processus.
pub fn run(raw: Vec<String>) -> i32 {
    crate::utils::logger::init();
    let args = Args::parse(&raw);
    let resultat = match args.positional.first().map(String::as_str) {
        Some("plan") => plan(&args),
        _ if args.has("--version") => {
            println!("wintyx-cli {}", env!("CARGO_PKG_VERSION"));
            Ok(Sortie::Ok)
        }
        _ => {
            println!("{AIDE}");
            return if raw.is_empty() || args.has("--aide") { 0 } else { 2 };
        }
    };
    match resultat {
        Ok(Sortie::Ok) => 0,
        Ok(Sortie::Erreurs) => 1,
        Err(e) => {
            eprintln!("{e}");
            crate::utils::logger::warn("wintyx-cli", &e);
            2
        }
    }
}

#[path = "cli_garde.rs"]
mod cli_garde;

#[cfg(test)]
#[path = "cli_tests.rs"]
mod tests;
