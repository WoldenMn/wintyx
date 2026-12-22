use super::*;

fn dossier_temporaire(nom: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("wintyx-garde-{nom}-{}", crate::utils::temp_file::random_token()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn controler(chemin: &Path) -> process::CmdResult {
    powershell(&format!("$c = '{}'; {}; 'protege'", chemin.display(), script_controle()))
}

#[test]
fn le_dossier_de_la_garde_est_sous_program_files() {
    let d = dossier_garde().unwrap();
    let pf = crate::utils::known_folders::program_files_dir().unwrap();
    assert_eq!(d, pf.join("Wintyx").join("garde"));
    assert!(!d.starts_with(std::env::var("USERPROFILE").unwrap()), "{}", d.display());
}

#[test]
fn poser_exe_copie_puis_ne_reecrit_pas_une_copie_identique() {
    let src = dossier_temporaire("src");
    let dst = dossier_temporaire("dst");
    let source = src.join("wintyx-cli.exe");
    std::fs::write(&source, b"v1").unwrap();
    let cible = poser_exe(&source, &dst).unwrap();
    assert_eq!(cible, dst.join("wintyx-cli.exe"));
    assert_eq!(std::fs::read(&cible).unwrap(), b"v1");
    let date = std::fs::metadata(&cible).unwrap().modified().unwrap();
    poser_exe(&source, &dst).unwrap();
    assert_eq!(std::fs::metadata(&cible).unwrap().modified().unwrap(), date, "copie identique réécrite");
    std::fs::write(&source, b"v2").unwrap();
    poser_exe(&source, &dst).unwrap();
    assert_eq!(std::fs::read(&cible).unwrap(), b"v2", "nouvelle version non recopiée");
}

#[test]
fn poser_exe_depuis_la_copie_elle_meme_ne_touche_a_rien() {
    let dst = dossier_temporaire("meme");
    let cible = dst.join("wintyx-cli.exe");
    std::fs::write(&cible, b"v1").unwrap();
    assert_eq!(poser_exe(&cible, &dst).unwrap(), cible);
    assert_eq!(std::fs::read(&cible).unwrap(), b"v1");
}

#[test]
fn poser_exe_source_absente_est_une_erreur() {
    let dst = dossier_temporaire("absente");
    let e = poser_exe(&dst.join("rien.exe"), &dst).unwrap_err();
    assert!(e.contains("lecture de"), "{e}");
}

#[test]
fn le_controle_refuse_un_exe_du_profil() {
    let d = dossier_temporaire("profil");
    let exe = d.join("wintyx-cli.exe");
    std::fs::write(&exe, b"x").unwrap();
    let r = controler(&exe);
    assert!(!r.success, "un fichier du profil passe le contrôle : {}", r.stdout);
    assert!(r.stderr.contains("propriétaire") || r.stderr.contains("écriture ouverte"), "{}", r.stderr);
}

#[test]
fn le_controle_accepte_un_exe_systeme() {
    let windir = std::env::var("SystemRoot").unwrap();
    let r = controler(&Path::new(&windir).join("System32").join("conhost.exe"));
    assert!(r.success && last_line(&r) == "protege", "stdout {} / stderr {}", r.stdout, r.stderr);
}

#[test]
fn le_script_repointe_une_tache_existante_vers_la_copie() {
    let s = script_activer(r"C:\Program Files\Wintyx\garde\wintyx-cli.exe");
    assert!(s.contains(r"$c = 'C:\Program Files\Wintyx\garde\wintyx-cli.exe'"), "{s}");
    assert!(s.contains("Set-ScheduledTask -TaskName $n -Action $a"), "{s}");
    assert!(s.contains("Register-ScheduledTask"), "{s}");
    assert!(s.contains("-RunLevel Highest"), "{s}");
    assert!(s.contains("tâche non repointée"), "{s}");
    assert!(!s.contains('"'), "un guillemet double casserait -Command : {s}");
    let controle = s.find("$sur =").unwrap();
    assert!(controle < s.find("New-ScheduledTaskAction").unwrap(), "le contrôle doit précéder la tâche");
}
