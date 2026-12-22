use super::*;
use crate::commands::machine_plans::garde::{garde_dans, tests::banc};
use crate::commands::machine_plans::storage;

const PLAN: &str = r#"{ "version": "1.0.0", "elements": [
  { "id": "radeon-panneau", "titre": "Panneau", "operations": [
    { "type": "tache", "chemin": "\\Editeur\\", "nom": "StartCN" },
    { "type": "tache", "chemin": "\\Editeur\\", "nom": "StartDVR" },
    { "type": "service", "nom": "EssaiService", "demarrage": "Manual" },
    { "type": "appx", "nom": "Editeur.Appli" } ] },
  { "id": "autre", "titre": "Autre", "operations": [ { "type": "appx", "nom": "Editeur.Autre" } ] } ] }"#;

fn fichier(nom: &str) -> std::path::PathBuf {
    let dir = crate::utils::paths::wintyx_roaming_dir().join(format!("essai-gestes-{nom}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("reglages.json")
}

fn suivi_de(plan: &MachinePlan, path: &Path, id: &str) -> (u32, u32) {
    let s = suivi(plan, &reglages::laisses(path));
    let e = s.elements.iter().find(|e| e.id == id).unwrap();
    (e.laissees, e.total)
}

#[test]
fn laisser_puis_suivre_un_element() {
    let plan = storage::parse_plan(PLAN).unwrap();
    let path = fichier("element");
    assert_eq!(suivi_de(&plan, &path, "radeon-panneau"), (0, 4));

    let (n, note) = laisser_element(&path, element(&plan, "radeon-panneau").unwrap()).unwrap();
    assert_eq!((n, note), (4, None));
    assert_eq!(suivi_de(&plan, &path, "radeon-panneau"), (4, 4));
    assert_eq!(suivi_de(&plan, &path, "autre"), (0, 1), "les autres elements restent suivis");
    let l = reglages::laisses(&path);
    assert!(l.liste.iter().all(|x| x.element == "radeon-panneau" && x.geste == GESTE_LAISSE && !x.quoi.is_empty()));
    assert!(l.liste.iter().any(|x| x.quoi == r"Tâche \Editeur\StartCN : désactivée"));

    let (n, _) = suivre_element(&path, "radeon-panneau", Some(element(&plan, "radeon-panneau").unwrap())).unwrap();
    assert_eq!(n, 4);
    assert_eq!(suivi_de(&plan, &path, "radeon-panneau"), (0, 4));
    assert!(element(&plan, "inconnu").is_err());
}

#[test]
fn element_partiellement_laisse_un_clic_le_remet_tout_suivi() {
    let plan = storage::parse_plan(PLAN).unwrap();
    let path = fichier("partiel");
    let op = &element(&plan, "radeon-panneau").unwrap().operations[1];
    reglages::laisser(&path, vec![Laisse::new(op.identity(), "radeon-panneau", ops::describe(op), GESTE_LAISSE)]).unwrap();
    assert_eq!(suivi_de(&plan, &path, "radeon-panneau"), (1, 4));

    suivre_element(&path, "radeon-panneau", Some(element(&plan, "radeon-panneau").unwrap())).unwrap();
    assert_eq!(suivi_de(&plan, &path, "radeon-panneau"), (0, 4));
}

#[test]
fn suivre_sans_plan_lisible_retire_les_lignes_qui_nomment_l_element() {
    let path = fichier("sans-plan");
    reglages::laisser(&path, vec![Laisse::new("x".into(), "radeon-relive", "Tâche".into(), GESTE_LAISSE), Laisse::new("y".into(), "autre", "Autre".into(), GESTE_LAISSE)]).unwrap();
    assert_eq!(suivre_element(&path, "radeon-relive", None).unwrap().0, 1);
    assert_eq!(suivre_tout(&path).unwrap().0, 1);
    assert!(reglages::laisses(&path).liste.is_empty());
}

#[test]
fn laisser_comme_ca_ne_prend_qu_une_ligne_du_dernier_passage() {
    let b = banc("laisser-remise");
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();
    assert!(laisser_remise(&b.reglages, &bilan, "inconnue").is_err());
    laisser_remise(&b.reglages, &bilan, &b.suivie.identity()).unwrap();
    let l = reglages::laisses(&b.reglages);
    assert_eq!(l.liste.len(), 1);
    assert_eq!((l.liste[0].element.as_str(), l.liste[0].geste.as_str()), ("radeon-essai", GESTE_LAISSE));
    assert_eq!(b.valeur("Suivie"), Some(0), "laisser comme ca garde la valeur mise par la garde");
}

#[test]
fn remettre_ma_valeur_remet_l_etat_trouve_puis_la_garde_la_laisse() {
    let b = banc("remettre");
    let bilan = garde_dans(&b.contexte(), true, false).unwrap();
    assert_eq!(b.valeur("Suivie"), Some(0));

    let r = remettre_valeur(&b.reglages, &b.base, &bilan, &b.suivie.identity(), true).unwrap();
    assert_eq!(r.libelle, "5");
    assert_eq!(b.valeur("Suivie"), Some(5), "la valeur trouvee par la garde est remise");
    let l = reglages::laisses(&b.reglages);
    assert_eq!((l.liste.len(), l.liste[0].geste.as_str()), (1, GESTE_VALEUR_REMISE));

    let suivant = garde_dans(&b.contexte(), true, false).unwrap();
    assert_eq!(b.valeur("Suivie"), Some(5), "le passage suivant ne la remet pas");
    assert_eq!((suivant.laisses, suivant.verifies), (1, 1));
    assert!(remettre_valeur(&b.reglages, &b.base, &bilan, "inconnue", true).is_err());
}
