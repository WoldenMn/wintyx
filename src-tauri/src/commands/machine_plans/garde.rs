//! Garde hebdomadaire : remet ce qui a ete valide (operations `ok` ou `deja` des
//! applications non annulees) quand une mise a jour l'a defait, tant qu'un plan
//! installe porte encore l'operation et que l'utilisateur ne l'a pas laissee
//! (`gardeLaisses` de `reglages.json`). Une operation laissee n'est ni lue ni
//! remise. Une appli revenue est signalee, jamais retiree d'office. Chaque remise
//! est dite : journal, `remis.json` du passage et liste du bilan.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::Duration;

use super::engine::read_instantane;
use super::journal::{self, Journal};
use super::ops::{self, Ctx};
use super::reglages::{self, Laisses};
use super::storage;
use super::types::{BilanGarde, FaitOp, MachinePlan, OpState, Operation, RemiseGarde};
use crate::utils::constants;

pub use super::garde_tache::{activer, couper, etat_tache, NOM_TACHE};

/// Une operation validee et l'element du plan qui la portait.
#[derive(Debug, Clone, PartialEq)]
pub struct Valide {
    pub element: String,
    pub fait: FaitOp,
}

/// Ce que la garde suit, ce qu'elle oublie (retire des plans) et ce qu'elle laisse.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tri {
    pub suivis: Vec<Valide>,
    pub oubliees: usize,
    pub laisses: Vec<Valide>,
}

/// Ce dont un passage a besoin : dossier des journaux, operations des plans
/// installes (`None` : tout suivre), operations laissees et pause avant de refaire
/// une lecture qui a echoue.
pub struct Contexte {
    pub base: PathBuf,
    pub plans: Option<HashSet<String>>,
    pub laisses: Laisses,
    pub pause_relecture: Duration,
}

impl Contexte {
    pub fn courant(essai: bool) -> Self {
        Contexte {
            base: journal::journaux_dir(essai),
            plans: plans_installes().map(|p| identites(&p)),
            laisses: reglages::laisses(&reglages::path()),
            pause_relecture: Duration::from_millis(constants::PAUSE_RELECTURE_GARDE_MS),
        }
    }
}

/// Identites des operations que portent les plans.
pub fn identites(plans: &[MachinePlan]) -> HashSet<String> {
    plans.iter().flat_map(|p| &p.elements).flat_map(|e| &e.operations).map(|o| o.identity()).collect()
}

/// Garde ce que les plans portent encore et compte le reste. Sans plans connus
/// (`None`), tout ce qui a ete valide reste suivi. `trier` fait ce tri pour la
/// garde ; cette forme sert aux tests du tri par plans.
#[cfg(test)]
pub fn filtrer_par_plans(voulu: Vec<FaitOp>, plans: Option<&HashSet<String>>) -> (Vec<FaitOp>, usize) {
    let Some(ids) = plans else {
        return (voulu, 0);
    };
    let avant = voulu.len();
    let gardees: Vec<FaitOp> = voulu.into_iter().filter(|f| ids.contains(&f.op.identity())).collect();
    let oubliees = avant - gardees.len();
    (gardees, oubliees)
}

/// Trie ce qui a ete valide : retire des plans (oublie), laisse par l'utilisateur,
/// ou suivi. Les operations laissees le restent meme quand un plan est illisible.
pub fn trier(valides: Vec<Valide>, plans: Option<&HashSet<String>>, laisses: &HashSet<String>) -> Tri {
    let mut tri = Tri::default();
    for v in valides {
        let id = v.fait.op.identity();
        if plans.is_some_and(|ids| !ids.contains(&id)) {
            tri.oubliees += 1;
        } else if laisses.contains(&id) {
            tri.laisses.push(v);
        } else {
            tri.suivis.push(v);
        }
    }
    tri
}

/// Plans installes, ou `None` s'il n'y en a aucun ou si l'un est illisible : la
/// garde suit alors tout ce qui a ete valide plutot que d'oublier en silence.
pub fn plans_installes() -> Option<Vec<MachinePlan>> {
    let noms = storage::list();
    if noms.is_empty() {
        return None;
    }
    let mut plans = Vec::with_capacity(noms.len());
    for nom in noms {
        match storage::load(&nom) {
            Ok(p) => plans.push(p),
            Err(e) => {
                crate::utils::logger::warn("machine_plans", &format!("garde : plan {nom} illisible, tout reste suivi : {e}"));
                return None;
            }
        }
    }
    Some(plans)
}

/// Ce qui a ete valide : la derniere version de chaque operation `ok` ou `deja`,
/// du plus ancien instantane au plus recent, avec l'element qui la portait.
pub fn valides(base: &Path) -> Vec<Valide> {
    let mut vus: BTreeMap<String, Valide> = BTreeMap::new();
    for dossier in journal::applications(base).into_iter().filter(|d| !journal::est_annule(d)) {
        let path = dossier.join("instantane.json");
        if !path.exists() {
            continue;
        }
        match read_instantane(&path) {
            Ok(inst) => {
                for e in inst.elements {
                    for f in e.operations {
                        if f.resultat == "ok" || f.resultat == "deja" {
                            vus.insert(f.op.identity(), Valide { element: e.id.clone(), fait: f });
                        }
                    }
                }
            }
            Err(e) => crate::utils::logger::warn("machine_plans", &format!("garde : {} ignoré : {e}", path.display())),
        }
    }
    vus.into_values().collect()
}

/// Les seules operations validees, sans leur element (tests de l'application).
#[cfg(test)]
pub fn etat_valide(base: &Path) -> Vec<FaitOp> {
    valides(base).into_iter().map(|v| v.fait).collect()
}

fn dire_laisses(journal: &Journal, ctx: &Contexte, tri: &Tri) {
    if let Some(note) = &ctx.laisses.note {
        journal.ligne(&format!("   {note}"));
    }
    if !tri.laisses.is_empty() {
        journal.ligne(&format!("   {} réglage(s) laissé(s) comme tu les as mis (gardeLaisses), ni lu(s) ni remis :", tri.laisses.len()));
        tri.laisses.iter().for_each(|v| journal.ligne(&format!("   laissé : {}", v.fait.quoi)));
    }
}

/// Lecture d'une operation : `ops::read`, ou une lecture simulee dans les tests.
type Lire<'a> = dyn FnMut(&Operation, &mut Ctx) -> Result<OpState, String> + 'a;

/// Lit une operation et refait une fois, apres `pause`, une lecture qui echoue : un
/// poste charge depasse le delai de PowerShell, et relire ne change rien.
fn lire_deux_fois(o: &FaitOp, lecteur: &mut Ctx, pause: Duration, journal: &Journal, lire: &mut Lire) -> Result<OpState, String> {
    let premiere = match lire(&o.op, lecteur) {
        Ok(etat) => return Ok(etat),
        Err(e) => e,
    };
    std::thread::sleep(pause);
    let etat = lire(&o.op, lecteur).map_err(|e| format!("{e} (2 essais)"))?;
    journal.ligne(&format!("   relu au 2e essai : {} ({premiere})", o.quoi));
    Ok(etat)
}

pub fn garde(essai: bool, echo: bool) -> Result<BilanGarde, String> {
    super::require_admin_unless(essai)?;
    garde_dans(&Contexte::courant(essai), essai, echo)
}

/// Un passage de la garde dans un contexte donne (le vrai, ou un banc d'essai).
pub fn garde_dans(ctx: &Contexte, essai: bool, echo: bool) -> Result<BilanGarde, String> {
    passage(ctx, essai, echo, &mut ops::read)
}

fn passage(ctx: &Contexte, essai: bool, echo: bool, lire: &mut Lire) -> Result<BilanGarde, String> {
    let journal = Journal::new(&ctx.base, "garde", echo)?;
    let mut bilan = BilanGarde { date: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(), ..Default::default() };
    let mut lecteur = Ctx::default();
    let tri = trier(valides(&ctx.base), ctx.plans.as_ref(), &ctx.laisses.identites());
    if tri.oubliees > 0 {
        journal.ligne(&format!("   {} opération(s) validée(s) puis retirée(s) des plans : plus suivie(s)", tri.oubliees));
    }
    dire_laisses(&journal, ctx, &tri);
    bilan.laisses = tri.laisses.len() as u32;
    for v in tri.suivis {
        let o = v.fait;
        bilan.verifies += 1;
        let etat = match lire_deux_fois(&o, &mut lecteur, ctx.pause_relecture, &journal, lire) {
            Ok(etat) => etat,
            Err(e) => {
                bilan.erreurs += 1;
                journal.ligne(&format!("   ERREUR {} : {e}", o.quoi));
                continue;
            }
        };
        if !etat.present || etat.conforme {
            continue;
        }
        if let Operation::Appx { nom } = &o.op {
            bilan.applis_revenues.push(nom.clone());
            journal.ligne(&format!("   revenue : {}, à retirer de nouveau par Appliquer", o.quoi));
            continue;
        }
        match ops::apply(&o.op, &etat, &mut lecteur).and_then(|_| lire_deux_fois(&o, &mut lecteur, ctx.pause_relecture, &journal, lire)) {
            Ok(relu) if relu.conforme => {
                bilan.remis += 1;
                journal.ligne(&format!("   remis : {} (trouvé : {})", o.quoi, etat.libelle));
                bilan.remises.push(RemiseGarde {
                    identite: o.op.identity(),
                    element: v.element,
                    quoi: o.quoi,
                    trouve: etat.libelle.clone(),
                    remis: relu.libelle,
                    avant: etat,
                });
            }
            Ok(_) => {
                bilan.erreurs += 1;
                journal.ligne(&format!("   ERREUR, toujours défait : {}", o.quoi));
            }
            Err(e) => {
                bilan.erreurs += 1;
                journal.ligne(&format!("   ERREUR {} : {e}", o.quoi));
            }
        }
    }
    journal.ligne(&format!(
        "Garde : {} réglage(s) vérifié(s), {} remis, laissé(s) : {}, {} erreur(s), {} appli(s) revenue(s).",
        bilan.verifies,
        bilan.remis,
        bilan.laisses,
        bilan.erreurs,
        bilan.applis_revenues.len()
    ));
    journal.write_json("remis.json", &bilan.remises)?;
    let texte = serde_json::to_string_pretty(&bilan).map_err(|e| e.to_string())?;
    crate::utils::fs_atomic::write_atomic(&ctx.base.join("garde-etat.json"), texte.as_bytes()).map_err(|e| format!("garde-etat.json : {e}"))?;
    if !essai {
        let revenues = bilan.applis_revenues.clone();
        let remis = super::etat::libelles_publics(bilan.remises.iter().map(|r| r.quoi.clone()));
        let laisses = bilan.laisses;
        super::etat::publier(|e| {
            e.applis_revenues = revenues;
            e.remis_par_la_garde = remis;
            e.laisses_par_la_garde = laisses;
        });
    }
    Ok(bilan)
}

/// Ce que la garde ferait, sans rien ecrire.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ApercuGarde {
    pub verifies: u32,
    pub a_remettre: Vec<String>,
    pub revenues: Vec<String>,
    pub laisses: Vec<String>,
    pub note: Option<String>,
}

pub fn apercu(ctx: &Contexte) -> ApercuGarde {
    let mut lecteur = Ctx::default();
    let tri = trier(valides(&ctx.base), ctx.plans.as_ref(), &ctx.laisses.identites());
    let mut a = ApercuGarde {
        laisses: tri.laisses.into_iter().map(|v| v.fait.quoi).collect(),
        note: ctx.laisses.note.clone(),
        ..Default::default()
    };
    for o in tri.suivis.into_iter().map(|v| v.fait) {
        a.verifies += 1;
        let etat = ops::read_or_illisible(&o.op, &mut lecteur);
        if etat.erreur {
            a.a_remettre.push(format!("{} ({})", o.quoi, etat.libelle));
        } else if etat.present && !etat.conforme {
            if o.op.is_appx() {
                a.revenues.push(o.quoi);
            } else {
                a.a_remettre.push(o.quoi);
            }
        }
    }
    a
}

pub fn dernier_bilan() -> Option<BilanGarde> {
    let texte = std::fs::read_to_string(journal::journaux_dir(false).join("garde-etat.json")).ok()?;
    serde_json::from_str(texte.trim_start_matches('\u{feff}')).ok()
}

#[cfg(test)]
#[path = "garde_tests.rs"]
pub(crate) mod tests;
