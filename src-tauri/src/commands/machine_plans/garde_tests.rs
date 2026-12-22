//! Banc de la garde : un dossier de journaux et un `reglages.json` propres au test,
//! sous le dossier de test (jamais `%APPDATA%` ni `%LOCALAPPDATA%`), et des valeurs
//! sous `HKCU\Software\Wintyx-Essai-Garde-*`, retirees en fin de test.

use super::*;
use crate::commands::machine_plans::types::{Instantane, InstantaneElement, OpState, Operation};
use crate::utils::registry::{read_dword, write_value, RegData};

pub(crate) struct Banc {
    pub base: PathBuf,
    pub reglages: PathBuf,
    pub cle: String,
    pub suivie: Operation,
    pub laissee: Operation,
}

impl Drop for Banc {
    fn drop(&mut self) {
        let sous = self.cle.trim_start_matches(r"HKCU\");
        if let Err(e) = windows_registry::CURRENT_USER.remove_tree(sous) {
            eprintln!("nettoyage de {} : {e}", self.cle);
        }
    }
}

fn fait(op: &Operation) -> FaitOp {
    FaitOp {
        op: op.clone(),
        quoi: ops::describe(op),
        avant: Some(OpState { present: true, libelle: "5".into(), ..Default::default() }),
        apres: None,
        resultat: "ok".into(),
        message: String::new(),
    }
}

/// Une application validee (deux valeurs a 0, element `radeon-essai`), puis les
/// deux valeurs defaites a 5 comme le ferait une mise a jour.
pub(crate) fn banc(nom: &str) -> Banc {
    let racine = crate::utils::paths::wintyx_local_dir().join(format!("essai-garde-{nom}"));
    let _ = std::fs::remove_dir_all(&racine);
    let base = racine.join("Plans");
    let cle = format!(r"HKCU\Software\Wintyx-Essai-Garde-{nom}");
    let op = |valeur: &str| Operation::Registre {
        cle: format!(r"HKCU:\Software\Wintyx-Essai-Garde-{nom}"),
        nom: valeur.into(),
        genre: "DWord".into(),
        valeur: serde_json::json!(0),
    };
    let (suivie, laissee) = (op("Suivie"), op("Laissee"));
    let inst = Instantane {
        mode: "appliquer".into(),
        mesure_avant: None,
        point_restauration: None,
        elements: vec![InstantaneElement { id: "radeon-essai".into(), titre: "Essai".into(), operations: vec![fait(&suivie), fait(&laissee)] }],
        mesure_apres: None,
    };
    let dossier = base.join("2026-01-01_120000_appliquer");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("instantane.json"), serde_json::to_string(&inst).unwrap()).unwrap();
    write_value(&cle, "Suivie", &RegData::DWord(5)).unwrap();
    write_value(&cle, "Laissee", &RegData::DWord(5)).unwrap();
    Banc { base, reglages: racine.join("reglages.json"), cle, suivie, laissee }
}

impl Banc {
    pub fn contexte(&self) -> Contexte {
        Contexte { base: self.base.clone(), plans: None, laisses: reglages::laisses(&self.reglages), pause_relecture: Duration::ZERO }
    }

    pub fn laisser(&self, op: &Operation) {
        reglages::laisser(&self.reglages, vec![reglages::Laisse::new(op.identity(), "radeon-essai", ops::describe(op), reglages::GESTE_LAISSE)])
            .unwrap();
    }

    pub fn valeur(&self, nom: &str) -> Option<u32> {
        read_dword(&self.cle, nom).unwrap()
    }
}

fn journal_du_passage(base: &Path) -> String {
    let dossier = std::fs::read_dir(base)
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .find(|p| p.to_string_lossy().ends_with("_garde"))
        .expect("dossier du passage");
    std::fs::read_to_string(dossier.join("journal.txt")).unwrap()
}

#[test]
fn une_operation_laissee_n_est_ni_lue_ni_remise_et_compte_a_part() {
    let b = banc("laissee");
    b.laisser(&b.laissee);
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();

    assert_eq!((bilan.verifies, bilan.remis, bilan.laisses, bilan.erreurs), (1, 1, 1, 0));
    assert_eq!(b.valeur("Laissee"), Some(5), "la valeur laissee reste celle de l'utilisateur");
    assert_eq!(b.valeur("Suivie"), Some(0), "la valeur suivie est remise");

    let r = &bilan.remises[0];
    assert_eq!((r.element.as_str(), r.trouve.as_str(), r.remis.as_str()), ("radeon-essai", "5", "0"));
    assert_eq!(r.identite, b.suivie.identity());
    assert_eq!(r.avant.valeur, Some(serde_json::json!(5)));

    let journal = journal_du_passage(&b.base);
    assert!(journal.contains("laissé : ") && journal.contains("Laissee"), "{journal}");
    assert!(journal.contains("remis : ") && journal.contains("(trouvé : 5)"), "{journal}");
    assert!(journal.contains("laissé(s) : 1"), "{journal}");
    let etat: BilanGarde = serde_json::from_str(&std::fs::read_to_string(b.base.join("garde-etat.json")).unwrap()).unwrap();
    assert_eq!(etat, bilan);
}

#[test]
fn le_passage_ecrit_la_liste_des_remis_dans_son_dossier() {
    let b = banc("remis-json");
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();
    assert_eq!(bilan.remis, 2);
    let dossier = std::fs::read_dir(&b.base).unwrap().filter_map(Result::ok).map(|e| e.path()).find(|p| p.to_string_lossy().ends_with("_garde")).unwrap();
    let remis: Vec<RemiseGarde> = serde_json::from_str(&std::fs::read_to_string(dossier.join("remis.json")).unwrap()).unwrap();
    assert_eq!(remis, bilan.remises);
}

#[test]
fn l_apercu_saute_une_operation_laissee() {
    let b = banc("apercu");
    b.laisser(&b.laissee);
    let a = apercu(&b.contexte());
    assert_eq!(a.verifies, 1);
    assert_eq!(a.a_remettre, vec![ops::describe(&b.suivie)]);
    assert_eq!(a.laisses, vec![ops::describe(&b.laissee)]);
    assert_eq!(b.valeur("Suivie"), Some(5), "l'apercu n'ecrit rien");
}

#[test]
fn reglages_illisible_la_garde_suit_tout_et_le_dit() {
    let b = banc("illisible");
    std::fs::create_dir_all(b.reglages.parent().unwrap()).unwrap();
    std::fs::write(&b.reglages, "{ pas du json").unwrap();
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();
    assert_eq!((bilan.remis, bilan.laisses), (2, 0));
    let journal = journal_du_passage(&b.base);
    assert!(journal.contains("reglages.json illisible"), "{journal}");
    assert_eq!(std::fs::read_to_string(&b.reglages).unwrap(), "{ pas du json", "la garde ne reecrit jamais reglages.json");
}

#[test]
fn plan_illisible_tout_est_suivi_mais_une_operation_laissee_le_reste() {
    let valide = |nom: &str| Valide {
        element: "e".into(),
        fait: fait(&Operation::Appx { nom: nom.into() }),
    };
    let laissee = Operation::Appx { nom: "B".into() }.identity();
    let laisses = HashSet::from([laissee.clone()]);

    let tri = trier(vec![valide("A"), valide("B"), valide("C")], None, &laisses);
    assert_eq!((tri.suivis.len(), tri.oubliees, tri.laisses.len()), (2, 0, 1));
    assert_eq!(tri.laisses[0].fait.op.identity(), laissee);

    let plans = HashSet::from([Operation::Appx { nom: "A".into() }.identity(), laissee]);
    let tri = trier(vec![valide("A"), valide("B"), valide("C")], Some(&plans), &laisses);
    assert_eq!((tri.suivis.len(), tri.oubliees, tri.laisses.len()), (1, 1, 1));
}

#[test]
fn bilan_serialise_avec_la_liste_des_remis_et_l_etat_trouve() {
    let b = banc("serialise");
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();
    let texte = serde_json::to_string(&bilan).unwrap();
    for champ in ["\"remises\"", "\"laisses\"", "\"trouve\"", "\"remis\"", "\"avant\"", "\"identite\"", "\"element\"", "\"quoi\""] {
        assert!(texte.contains(champ), "{champ} absent de {texte}");
    }
    let ancien: BilanGarde = serde_json::from_str(r#"{ "date": "2026-01-05T12:00:00", "verifies": 3, "remis": 1, "erreurs": 0, "applisRevenues": [] }"#).unwrap();
    assert_eq!((ancien.laisses, ancien.remises.len()), (0, 0), "un bilan d'avant 2.21 se relit");
}

/// Un passage sur la seule operation suivie, ou les lectures de rang `echecs`
/// (a partir de 1) expirent. Rend le bilan, le journal et le nombre de lectures.
fn passage_avec_echecs(b: &Banc, echecs: &[u32]) -> (BilanGarde, String, u32) {
    b.laisser(&b.laissee);
    let mut lectures = 0;
    let mut lire = |op: &Operation, cache: &mut Ctx| {
        lectures += 1;
        if echecs.contains(&lectures) {
            Err(format!("Process timed out n°{lectures}"))
        } else {
            ops::read(op, cache)
        }
    };
    let bilan = passage(&b.contexte(), true, false, &mut lire).unwrap();
    (bilan, journal_du_passage(&b.base), lectures)
}

#[test]
fn une_lecture_reussie_du_premier_coup_n_est_pas_refaite() {
    let b = banc("relecture-inutile");
    write_value(&b.cle, "Suivie", &RegData::DWord(0)).unwrap();
    let (bilan, journal, lectures) = passage_avec_echecs(&b, &[]);
    assert_eq!((bilan.verifies, bilan.remis, bilan.erreurs, lectures), (1, 0, 0, 1));
    assert!(!journal.contains("2e essai") && !journal.contains("ERREUR"), "{journal}");
}

#[test]
fn une_lecture_qui_passe_au_second_essai_n_est_pas_une_erreur() {
    let b = banc("relecture-ok");
    write_value(&b.cle, "Suivie", &RegData::DWord(0)).unwrap();
    let (bilan, journal, lectures) = passage_avec_echecs(&b, &[1]);
    assert_eq!((bilan.verifies, bilan.remis, bilan.erreurs, lectures), (1, 0, 0, 2));
    let attendu = format!("   relu au 2e essai : {} (Process timed out n°1)\n", ops::describe(&b.suivie));
    assert!(journal.contains(&attendu), "{journal}");
    assert!(!journal.contains("ERREUR"), "{journal}");
}

#[test]
fn deux_lectures_ratees_comptent_une_seule_erreur() {
    let b = banc("relecture-ratee");
    let (bilan, journal, lectures) = passage_avec_echecs(&b, &[1, 2]);
    assert_eq!((bilan.verifies, bilan.remis, bilan.erreurs, lectures), (1, 0, 1, 2));
    let attendu = format!("   ERREUR {} : Process timed out n°2 (2 essais)\n", ops::describe(&b.suivie));
    assert!(journal.contains(&attendu), "{journal}");
    assert!(!journal.contains("relu au 2e essai"), "{journal}");
    assert_eq!(b.valeur("Suivie"), Some(5), "rien n'est remis sans lecture");
}

#[test]
fn la_relecture_apres_une_remise_a_aussi_son_second_essai() {
    let b = banc("relecture-remise");
    let (bilan, journal, lectures) = passage_avec_echecs(&b, &[2]);
    assert_eq!((bilan.remis, bilan.erreurs, lectures), (1, 0, 3));
    assert!(journal.contains("relu au 2e essai : ") && journal.contains("remis : "), "{journal}");
    assert_eq!(b.valeur("Suivie"), Some(0));
}

#[test]
fn deux_relectures_ratees_apres_une_remise_comptent_une_erreur() {
    let b = banc("relecture-remise-ratee");
    let (bilan, journal, lectures) = passage_avec_echecs(&b, &[2, 3]);
    assert_eq!((bilan.remis, bilan.erreurs, lectures), (0, 1, 3));
    assert!(journal.contains("Process timed out n°3 (2 essais)\n"), "{journal}");
}

#[test]
fn une_remise_qui_echoue_n_est_pas_refaite() {
    let b = banc("remise-ratee");
    b.laisser(&b.laissee);
    let tache = Operation::Tache { chemin: r"\Wintyx-Essai\".into(), nom: "Absente".into() };
    let inst = Instantane {
        mode: "appliquer".into(),
        mesure_avant: None,
        point_restauration: None,
        elements: vec![InstantaneElement { id: "tache-essai".into(), titre: "Essai".into(), operations: vec![fait(&tache)] }],
        mesure_apres: None,
    };
    let dossier = b.base.join("2026-01-02_120000_appliquer");
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("instantane.json"), serde_json::to_string(&inst).unwrap()).unwrap();

    let mut lectures = 0;
    let mut lire = |op: &Operation, cache: &mut Ctx| match op {
        Operation::Tache { .. } => {
            lectures += 1;
            Ok(OpState { present: true, libelle: "Ready".into(), ..Default::default() })
        }
        _ => ops::read(op, cache),
    };
    let bilan = passage(&b.contexte(), true, false, &mut lire).unwrap();
    assert_eq!((bilan.erreurs, lectures), (1, 1));
    let journal = journal_du_passage(&b.base);
    assert!(journal.contains("nom réel de la tâche inconnu\n") && !journal.contains("2 essais"), "{journal}");
}
