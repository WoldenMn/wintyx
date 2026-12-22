use super::super::types::{OpState, Operation};
use super::*;
use serde_json::json;

#[test]
fn describe_reprend_les_libelles_d_optimiser_windows() {
    let reg = Operation::Registre {
        cle: r"HKCU:\Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager".into(),
        nom: "SilentInstalledAppsEnabled".into(),
        genre: "DWord".into(),
        valeur: json!(0),
    };
    assert_eq!(describe(&reg), r"Registre Microsoft\Windows\CurrentVersion\ContentDeliveryManager\SilentInstalledAppsEnabled = 0");
    let svc = Operation::Service { nom: "Essai Service".into(), demarrage: "Manual".into(), arreter: true };
    assert_eq!(describe(&svc), "Service « Essai Service » : Manual, arrêté");
    let store = Operation::DemarrageStore { paquet: "Editeur.Appli_abc123".into(), tache: "Appli.Start".into() };
    assert_eq!(describe(&store), "Démarrage de l'appli Editeur.Appli : désactivé");
}

#[test]
fn validate_refuse_les_cibles_dangereuses() {
    let cas = [
        Operation::Service { nom: "x\" & calc".into(), demarrage: "Manual".into(), arreter: false },
        Operation::Service { nom: "Essai".into(), demarrage: "Toujours".into(), arreter: false },
        Operation::Tache { chemin: "Essai".into(), nom: "x".into() },
        Operation::Tache { chemin: "\\".into(), nom: "x'; Remove-Item".into() },
        Operation::Appx { nom: "Editeur.*".into() },
        Operation::Demarrage { ruche: "HKCU:RunOnce".into(), nom: "x".into() },
        Operation::Registre { cle: r"HKCU:\Environment".into(), nom: "x".into(), genre: "DWord".into(), valeur: json!(1) },
        Operation::Registre { cle: r"HKCU:\Software\Essai".into(), nom: "x".into(), genre: "GenreInvalide".into(), valeur: json!(1) },
    ];
    for op in &cas {
        assert!(validate(op).is_err(), "devait être refusé : {op:?}");
    }
    let ok = Operation::Tache { chemin: r"\Editeur\Sous Dossier\".into(), nom: "Agent {GUID}*".into() };
    assert!(validate(&ok).is_ok());
}

#[test]
fn service_traduit_les_types_et_les_etats() {
    assert_eq!(service::mode_from_start(2, true), "AutomaticDelayedStart");
    assert_eq!(service::mode_from_start(3, false), "Manual");
    assert_eq!(service::state_from_query("SERVICE_NAME: x\n  ÉTAT  : 4  RUNNING"), Some("Running"));
    assert_eq!(service::state_from_query("STATE : 3  STOP_PENDING"), Some("Stop Pending"));
    assert_eq!(service::state_from_query("rien"), None);
}

#[test]
fn tache_lit_une_instance_en_cours_d_une_tache_coupee() {
    let etat = tache::parse_read("TACHE|Agent|Running|1").unwrap();
    assert!(etat.conforme);
    assert_eq!(etat.libelle, "Disabled, instance en cours");
    assert_eq!(etat.etat_texte(), Some("Disabled"));
    assert_eq!(tache::parse_read("ABSENT").unwrap(), OpState::absent("absente"));
    assert!(tache::parse_read("autre chose").is_err());
}

#[test]
fn appx_lit_un_objet_seul_ou_un_tableau() {
    let un = appx::parse_packages(r#"{"Name":"A","PackageFullName":"A_1","PackageFamilyName":"A_f"}"#).unwrap();
    assert_eq!(un.len(), 1);
    let deux = appx::parse_packages(r#"[{"Name":"A"},{"Name":"B"}]"#).unwrap();
    assert_eq!(deux.len(), 2);
    assert!(appx::parse_packages("").unwrap().is_empty());
}

#[test]
fn demarrage_lit_le_bit_de_desactivation() {
    assert!(demarrage::is_disabled(&[3, 0, 0, 0]));
    assert!(!demarrage::is_disabled(&[2, 0, 0, 0]));
    assert!(!demarrage::is_disabled(&[]));
    let octets = demarrage::disabled_bytes(std::time::SystemTime::now());
    assert_eq!(octets.len(), 12);
    assert!(demarrage::is_disabled(&octets));
}

#[test]
fn cibles_absentes_rendues_absentes_et_conformes() {
    let mut ctx = Ctx::default();
    let absents = [
        Operation::Service { nom: "WintyxServiceQuiNExistePas".into(), demarrage: "Manual".into(), arreter: true },
        Operation::Tache { chemin: "\\".into(), nom: "WintyxTacheQuiNExistePas".into() },
        Operation::Demarrage { ruche: "HKCU:Run".into(), nom: "WintyxEntreeQuiNExistePas".into() },
        Operation::DemarrageStore { paquet: "Wintyx.Inexistant_x".into(), tache: "Tache".into() },
        Operation::Appx { nom: "Wintyx.Paquet.Inexistant".into() },
    ];
    for op in &absents {
        let etat = read(op, &mut ctx).unwrap_or_else(|e| panic!("{op:?} : {e}"));
        assert!(!etat.present && etat.conforme, "{op:?} : {etat:?}");
    }
}

#[test]
fn registre_applique_puis_remet_l_absence_et_la_valeur() {
    let cle = r"HKCU:\Software\Wintyx-Essai-Ops";
    let mut ctx = Ctx::default();
    let op = Operation::Registre { cle: cle.into(), nom: "V".into(), genre: "DWord".into(), valeur: json!(0) };
    let avant = read(&op, &mut ctx).unwrap();
    assert_eq!(avant.existe, Some(false));
    apply(&op, &avant, &mut ctx).unwrap();
    assert!(read(&op, &mut ctx).unwrap().conforme);
    restore(&op, &avant).unwrap();
    assert_eq!(read(&op, &mut ctx).unwrap().existe, Some(false));

    let texte = Operation::Registre { cle: cle.into(), nom: "S".into(), genre: "String".into(), valeur: json!("1") };
    crate::utils::registry::write_value(r"HKCU\Software\Wintyx-Essai-Ops", "S", &crate::utils::registry::RegData::String("0".into())).unwrap();
    let avant = read(&texte, &mut ctx).unwrap();
    assert!(!avant.conforme);
    apply(&texte, &avant, &mut ctx).unwrap();
    restore(&texte, &avant).unwrap();
    let relu = read(&texte, &mut ctx).unwrap();
    assert!(same_state(&texte, &avant, &relu));
    windows_registry::CURRENT_USER.remove_tree(r"Software\Wintyx-Essai-Ops").expect("nettoyage");
}
