use super::engine::{self, Selection};
use super::types::{Instantane, MachinePlan};
use super::{garde, journal, storage};

const PLAN_ESSAI: &str = r#"{
  "version": "1.0.0",
  "elements": [
    { "id": "essai-absente", "famille": "Essai", "defaut": true, "titre": "Valeur absente",
      "operations": [ { "type": "registre", "cle": "HKCU:\\Software\\Wintyx-Essai-Plan", "nom": "Absente", "genre": "DWord", "valeur": 0 } ] },
    { "id": "essai-existante", "famille": "Essai", "defaut": true, "titre": "Valeur existante",
      "operations": [ { "type": "registre", "cle": "HKCU:\\Software\\Wintyx-Essai-Plan", "nom": "Existante", "genre": "DWord", "valeur": 0 } ] },
    { "id": "essai-deja", "famille": "Essai", "defaut": true, "titre": "Valeur déjà bonne",
      "operations": [ { "type": "registre", "cle": "HKCU:\\Software\\Wintyx-Essai-Plan", "nom": "DejaBonne", "genre": "DWord", "valeur": 7 } ] },
    { "id": "essai-absents", "famille": "Essai", "defaut": false, "titre": "Cibles absentes",
      "operations": [
        { "type": "service", "nom": "WintyxServiceQuiNExistePas", "demarrage": "Manual", "arreter": true },
        { "type": "appx", "nom": "Wintyx.Paquet.Inexistant" }
      ] }
  ],
  "nonTouche": [ { "nom": "Exemple", "raison": "jamais touché" } ]
}"#;

const CLE: &str = r"HKCU\Software\Wintyx-Essai-Plan";

fn preparer() -> MachinePlan {
    use crate::utils::registry::{write_value, RegData};
    write_value(CLE, "Existante", &RegData::DWord(5)).unwrap();
    write_value(CLE, "DejaBonne", &RegData::DWord(7)).unwrap();
    crate::utils::registry::delete_value(CLE, "Absente").unwrap();
    storage::parse_plan(PLAN_ESSAI).unwrap()
}

#[test]
fn parse_plan_refuse_un_identifiant_en_double_et_une_cible_dangereuse() {
    let double = PLAN_ESSAI.replace("essai-existante", "essai-absente");
    assert!(storage::parse_plan(&double).unwrap_err().contains("double"));
    let dangereux = PLAN_ESSAI.replace("WintyxServiceQuiNExistePas", "x\\\" & calc");
    assert!(storage::parse_plan(&dangereux).is_err());
    assert!(storage::validate_nom("../fixe").is_err());
}

#[test]
fn apercu_puis_application_puis_retour_a_avant_en_essai() {
    let plan = preparer();
    let resumes: Vec<String> = engine::apercu(&plan).into_iter().map(|e| e.resume).collect();
    assert_eq!(resumes, ["à faire (1 sur 1)", "à faire (1 sur 1)", "déjà fait", "rien à faire (absent)"]);

    let rapport = engine::appliquer(&plan, &Selection::Defaut, true, false).unwrap();
    assert_eq!(rapport.erreurs, 0);
    let resultats: Vec<&str> = rapport.instantane.elements.iter().map(|e| e.operations[0].resultat.as_str()).collect();
    assert_eq!(resultats, ["ok", "ok", "deja"]);
    let instantane = std::path::Path::new(&rapport.dossier).join("instantane.json");
    let relu: Instantane = engine::read_instantane(&instantane).unwrap();
    assert_eq!(relu, rapport.instantane);
    assert!(engine::apercu(&plan).iter().take(3).all(|e| e.resume == "déjà fait"));

    let voulu = garde::etat_valide(&journal::journaux_dir(true));
    assert!(voulu.iter().any(|f| f.quoi.contains("Existante")));

    let (_, erreurs) = engine::annuler(&instantane, true, false).unwrap();
    assert_eq!(erreurs, 0);
    assert!(journal::est_annule(instantane.parent().unwrap()));
    assert_eq!(crate::utils::registry::read_dword(CLE, "Existante").unwrap(), Some(5));
    assert_eq!(crate::utils::registry::read_dword(CLE, "Absente").unwrap(), None);
    windows_registry::CURRENT_USER.remove_tree(r"Software\Wintyx-Essai-Plan").expect("nettoyage");
}

#[test]
fn la_garde_oublie_une_operation_retiree_du_plan() {
    use super::types::{FaitOp, Operation};
    let fait = |nom: &str| FaitOp {
        op: Operation::Appx { nom: nom.into() },
        quoi: nom.into(),
        avant: None,
        apres: None,
        resultat: "ok".into(),
        message: String::new(),
    };
    let voulu = vec![fait("Microsoft.Windows.DevHome"), fait("Microsoft.OutlookForWindows")];
    let plan = storage::parse_plan(r#"{ "version": "1.0.0", "elements": [ { "id": "bloat", "titre": "Bloat",
      "operations": [ { "type": "appx", "nom": "Microsoft.Windows.DevHome" } ] } ] }"#)
    .unwrap();
    let ids = garde::identites(std::slice::from_ref(&plan));

    let (gardees, oubliees) = garde::filtrer_par_plans(voulu.clone(), Some(&ids));
    assert_eq!(gardees.iter().map(|f| f.quoi.as_str()).collect::<Vec<_>>(), ["Microsoft.Windows.DevHome"]);
    assert_eq!(oubliees, 1);

    let (toutes, aucune) = garde::filtrer_par_plans(voulu, None);
    assert_eq!((toutes.len(), aucune), (2, 0));
}

#[test]
fn selection_refuse_un_element_inconnu() {
    let plan = storage::parse_plan(PLAN_ESSAI).unwrap();
    assert!(engine::select(&plan, &Selection::Ids(vec!["inconnu".into()])).is_err());
    assert_eq!(engine::select(&plan, &Selection::Tout).unwrap().len(), 4);
    assert_eq!(engine::select(&plan, &Selection::Defaut).unwrap().len(), 3);
}

#[test]
fn instantane_d_optimiser_windows_se_relit() {
    let ancien = r#"{ "mode": "appliquer", "mesureAvant": { "date": "2026-01-01T10:00:00", "processus": 300, "ramUtiliseeGo": 9.6, "servicesLances": 165 },
      "pointRestauration": "créé",
      "elements": [ { "id": "a", "titre": "A", "operations": [
        { "op": { "type": "service", "nom": "Essai", "demarrage": "Manual", "arreter": true }, "quoi": "Service", "avant": { "present": true, "mode": "Automatic", "etat": "Running", "libelle": "Automatic, Running", "conforme": false }, "apres": null, "resultat": "ok", "message": "" },
        { "op": { "type": "registre", "cle": "HKCU:\\Software\\X", "nom": "V", "genre": "DWord", "valeur": 0 }, "quoi": "Registre", "avant": { "present": true, "existe": false, "valeur": null, "genre": null, "libelle": "absent", "conforme": false }, "apres": null, "resultat": "deja", "message": "" }
      ] } ] }"#;
    let inst: Instantane = serde_json::from_str(ancien).unwrap();
    assert_eq!(inst.elements[0].operations.len(), 2);
    assert_eq!(inst.elements[0].operations[0].avant.as_ref().unwrap().etat_texte(), Some("Running"));
}
