use super::*;

fn fichier(nom: &str) -> PathBuf {
    let dir = crate::utils::paths::wintyx_roaming_dir().join(format!("essai-reglages-{nom}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("reglages.json")
}

fn laisse(identite: &str, element: &str) -> Laisse {
    Laisse::new(identite.into(), element, format!("Opération {identite}"), GESTE_LAISSE)
}

fn relu(path: &Path) -> Map<String, Value> {
    match lire(path) {
        Lecture::Lu(map) => map,
        autre => panic!("reglages.json devait se relire : {autre:?}"),
    }
}

fn a_cote(path: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(path.parent().unwrap())
        .unwrap()
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with("reglages.json.illisible-"))
        .collect()
}

#[test]
fn absent_ou_vide_rien_n_est_laisse_et_rien_n_est_dit() {
    let path = fichier("absent");
    assert_eq!(lire(&path), Lecture::Absent);
    assert_eq!(laisses(&path), Laisses::default());
    assert!(publier_etat(&path));

    std::fs::write(&path, "  \n").unwrap();
    assert_eq!(lire(&path), Lecture::Vide);
    assert_eq!(laisses(&path), Laisses::default());
    assert_eq!(laisser(&path, vec![laisse("a", "x")]).unwrap(), None, "un fichier vide se remplace sans rien perdre");
    assert_eq!(laisses(&path).liste.len(), 1);
    assert!(a_cote(&path).is_empty());
}

#[test]
fn illisible_rien_n_est_laisse_le_fichier_est_mis_de_cote_et_c_est_dit() {
    let path = fichier("illisible");
    std::fs::write(&path, "{ \"publierEtat\": false, ").unwrap();
    let l = laisses(&path);
    assert!(l.liste.is_empty());
    assert!(l.note.as_deref().unwrap().contains("illisible"), "{l:?}");
    assert!(publier_etat(&path), "un reglage illisible laisse la publication active");

    let note = laisser(&path, vec![laisse("a", "x")]).unwrap().expect("la mise de cote doit etre dite");
    assert!(note.contains("mis de côté"), "{note}");
    let cote = a_cote(&path);
    assert_eq!(cote.len(), 1, "l'ancien fichier doit etre garde a cote");
    assert_eq!(std::fs::read_to_string(&cote[0]).unwrap(), "{ \"publierEtat\": false, ");
    assert_eq!(laisses(&path).liste.len(), 1);
}

#[test]
fn pas_un_objet_compte_comme_illisible_et_n_est_jamais_remplace_par_un_objet_vide_en_silence() {
    let path = fichier("tableau");
    std::fs::write(&path, "[1, 2]").unwrap();
    assert!(matches!(lire(&path), Lecture::Illisible(_)));
    let note = modifier(&path, |map| {
        map.insert(CLE_PUBLIER.into(), Value::Bool(false));
        Ok(())
    })
    .unwrap();
    assert!(note.is_some());
    assert_eq!(a_cote(&path).len(), 1);
    assert!(!publier_etat(&path));
}

#[test]
fn l_ecriture_garde_les_autres_cles_et_met_l_aide_en_tete() {
    let path = fichier("autres-cles");
    std::fs::write(&path, "\u{feff}{ \"publierEtat\": false, \"autreOutil\": { \"x\": 3 } }").unwrap();
    laisser(&path, vec![laisse("a", "x")]).unwrap();
    let map = relu(&path);
    assert_eq!(map.get(CLE_PUBLIER), Some(&Value::Bool(false)));
    assert_eq!(map.get("autreOutil"), Some(&serde_json::json!({ "x": 3 })));
    let texte = std::fs::read_to_string(&path).unwrap();
    let aide = texte.find("\"_aide\"").expect("_aide absent");
    assert!(aide < texte.find("\"gardeLaisses\"").unwrap() && aide < texte.find("\"publierEtat\"").unwrap(), "{texte}");
    assert!(map[CLE_AIDE].get(CLE_LAISSES).and_then(Value::as_str).unwrap().contains("retire sa ligne"));
    assert!(map[CLE_AIDE].get(CLE_PUBLIER).is_some());
}

#[test]
fn laisser_puis_suivre_une_identite_ne_se_double_pas() {
    let path = fichier("laisser-suivre");
    laisser(&path, vec![laisse("a", "x"), laisse("b", "x"), laisse("c", "y")]).unwrap();
    laisser(&path, vec![Laisse::new("a".into(), "x", "Opération a".into(), GESTE_VALEUR_REMISE)]).unwrap();
    let l = laisses(&path);
    assert_eq!(l.liste.len(), 3, "une identite deja laissee est remplacee : {l:?}");
    assert_eq!(l.liste.iter().find(|x| x.identite == "a").unwrap().geste, GESTE_VALEUR_REMISE);
    assert!(!l.liste.iter().find(|x| x.identite == "b").unwrap().le.is_empty());

    let (retirees, note) = suivre(&path, |l| l.element == "x").unwrap();
    assert_eq!((retirees, note), (2, None));
    assert_eq!(laisses(&path).identites(), HashSet::from(["c".to_string()]));
}

#[test]
fn une_ligne_illisible_est_ignoree_a_la_lecture_et_gardee_a_l_ecriture() {
    let path = fichier("ligne-illisible");
    std::fs::write(&path, r#"{ "gardeLaisses": [ { "identite": "a", "element": "x" }, { "sans": "identite" }, 7 ] }"#).unwrap();
    let l = laisses(&path);
    assert_eq!(l.liste.len(), 1);
    assert!(l.note.as_deref().unwrap().contains("2 ligne(s)"), "{l:?}");
    suivre(&path, |_| true).unwrap();
    let map = relu(&path);
    assert_eq!(map[CLE_LAISSES].as_array().unwrap().len(), 2, "une ligne qu'on ne sait pas lire ne disparait pas");
}

#[test]
fn garde_laisses_qui_n_est_pas_une_liste_n_est_jamais_ecrase() {
    let path = fichier("pas-une-liste");
    let texte = r#"{ "gardeLaisses": "a" }"#;
    std::fs::write(&path, texte).unwrap();
    assert!(laisses(&path).note.is_some());
    assert!(laisser(&path, vec![laisse("a", "x")]).unwrap_err().contains("pas une liste"));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), texte);
}

#[test]
fn un_fichier_inaccessible_n_est_ni_ecarte_ni_ecrit() {
    let path = fichier("inaccessible");
    std::fs::create_dir_all(&path).unwrap();
    assert!(matches!(lire(&path), Lecture::Inaccessible(_)), "{:?}", lire(&path));
    assert!(laisses(&path).note.is_some());
    assert!(laisser(&path, vec![laisse("a", "x")]).unwrap_err().contains("rien n'a été écrit"));
    assert!(path.is_dir() && a_cote(&path).is_empty());
}

#[test]
fn couper_la_publication_met_de_cote_un_reglage_illisible_et_le_dit() {
    use crate::commands::machine_plans::etat;
    let path = super::path();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "{ casse").unwrap();
    let note = etat::set_publication(false).unwrap().expect("la mise de cote doit etre dite");
    assert!(note.contains("mis de côté"), "{note}");
    assert!(!etat::publication_active());
    let cote = a_cote(&path);
    assert_eq!(std::fs::read_to_string(&cote[0]).unwrap(), "{ casse");
    assert_eq!(etat::set_publication(true).unwrap(), None);
    std::fs::remove_file(&path).unwrap();
}
