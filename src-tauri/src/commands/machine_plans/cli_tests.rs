use super::*;

fn args(v: &[&str]) -> Args {
    Args::parse(&v.iter().map(|s| s.to_string()).collect::<Vec<_>>())
}

#[test]
fn banc_est_le_nom_du_mode_sans_garde_fous() {
    assert_eq!(mode_banc(&args(&["plan", "appliquer", "x", "--defaut", "--banc"])), (true, None));
}

#[test]
fn essai_reste_accepte_mais_previent_qu_il_ecrit() {
    let (banc, avertissement) = mode_banc(&args(&["plan", "appliquer", "x", "--defaut", "--essai"]));
    assert!(banc, "les lanceurs existants qui passent --essai gardent le meme mode");
    let avertissement = avertissement.expect("--essai doit prevenir");
    assert!(avertissement.contains("plan apercu"), "doit nommer le vrai essai a blanc : {avertissement}");
}

#[test]
fn sans_drapeau_mode_normal() {
    assert_eq!(mode_banc(&args(&["plan", "appliquer", "x", "--defaut"])), (false, None));
}

#[test]
fn l_aide_ne_presente_plus_essai_comme_option() {
    assert!(AIDE.contains("--banc"));
    assert!(!AIDE.contains("[--essai]"));
    assert!(AIDE.contains("plan apercu"));
}

#[test]
fn les_verbes_pour_garder_un_reglage_sont_dans_l_aide_et_reconnus() {
    for verbe in ["garde-laisser", "garde-suivre", "garde-laisses"] {
        assert!(AIDE.contains(&format!("plan {verbe}")), "{verbe} absent de l'aide");
    }
    let a = args(&["plan", "garde-laisser", "radeon-essai", "--plan", "poste"]);
    assert_eq!(a.positional, ["plan", "garde-laisser", "radeon-essai"]);
    assert_eq!(a.value("--plan"), Some("poste"));
    assert!(cli_garde::verbe("appliquer", &a, false).is_none());
}

#[test]
fn un_element_inconnu_est_refuse_par_laisser_comme_par_suivre() {
    let a = args(&["plan", "garde-laisser", "element-qui-n-existe-pas"]);
    for verbe in ["garde-laisser", "garde-suivre"] {
        let refus = cli_garde::verbe(verbe, &a, false).unwrap().err().expect("un id inconnu doit etre refuse");
        assert!(refus.contains("absent des plans installés"), "{verbe} : {refus}");
    }
}
