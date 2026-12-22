use std::process::{Child, Command};
use std::time::{Duration, Instant};

use super::*;

fn args(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

fn ping_child(count: u32) -> Child {
    Command::new("ping")
        .args(["-n", &count.to_string(), "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("ping lance")
}

#[test]
fn la_relance_transmet_le_pid_de_l_instance_appelante() {
    let params = relaunch_parameters(4242);
    let parts: Vec<String> = std::iter::once("wintyx.exe".to_string())
        .chain(params.split_whitespace().map(String::from))
        .collect();
    assert_eq!(previous_pid_from_args(&parts), Some(4242));
}

#[test]
fn sans_drapeau_aucune_attente() {
    assert_eq!(previous_pid_from_args(&args(&["wintyx.exe", "--page", "machine-plan"])), None);
}

#[test]
fn drapeau_sans_pid_valide_ignore() {
    assert_eq!(previous_pid_from_args(&args(&["wintyx.exe", RELAUNCH_FLAG])), None);
    assert_eq!(previous_pid_from_args(&args(&["wintyx.exe", RELAUNCH_FLAG, "abc"])), None);
}

#[cfg(windows)]
#[test]
fn attend_la_fin_d_un_processus_qui_se_termine() {
    let mut child = ping_child(2);
    let start = Instant::now();
    let outcome = wait_for_process_exit(child.id(), Duration::from_secs(10));
    let _ = child.wait();
    assert_eq!(outcome, WaitOutcome::Exited);
    assert!(start.elapsed() >= Duration::from_millis(500), "a rendu sans attendre");
}

#[cfg(windows)]
#[test]
fn rend_la_main_au_delai_si_le_processus_vit_encore() {
    let mut child = ping_child(8);
    let outcome = wait_for_process_exit(child.id(), Duration::from_millis(300));
    let _ = child.kill();
    let _ = child.wait();
    assert_eq!(outcome, WaitOutcome::TimedOut);
}

#[cfg(windows)]
#[test]
fn un_processus_deja_termine_compte_comme_fini() {
    let mut child = ping_child(1);
    let pid = child.id();
    child.wait().expect("ping fini");
    drop(child);
    assert_eq!(wait_for_process_exit(pid, Duration::from_secs(2)), WaitOutcome::Exited);
}
