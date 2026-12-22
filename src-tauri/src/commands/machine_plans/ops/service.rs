//! Operation `service` : type de demarrage voulu, arret si demande ; le retour
//! remet le type et relance le service s'il tournait.

use std::time::Duration;

use super::super::types::OpState;
use super::check_text;
use crate::utils::{constants, process, registry};

const SC_SERVICE_ABSENT: i32 = 1060;
const SC_SERVICE_NOT_ACTIVE: i32 = 1062;
const ARRET_ESSAIS: u32 = 40;
const ARRET_PAS_MS: u64 = 500;

pub(super) fn validate(nom: &str, demarrage: &str) -> Result<(), String> {
    check_text("nom de service", nom, "")?;
    sc_start_value(demarrage).map(|_| ())
}

/// Valeur `start=` de `sc.exe config` pour un type de demarrage.
fn sc_start_value(mode: &str) -> Result<&'static str, String> {
    match mode {
        "Manual" => Ok("demand"),
        "Disabled" => Ok("disabled"),
        "Automatic" => Ok("auto"),
        "AutomaticDelayedStart" => Ok("delayed-auto"),
        autre => Err(format!("type de démarrage inconnu : {autre}")),
    }
}

/// Type de demarrage lu dans la cle du service, nomme comme `Win32_Service`.
pub(super) fn mode_from_start(start: u32, delayed: bool) -> String {
    match start {
        0 => "Boot".into(),
        1 => "System".into(),
        2 if delayed => "AutomaticDelayedStart".into(),
        2 => "Automatic".into(),
        3 => "Manual".into(),
        4 => "Disabled".into(),
        autre => format!("Inconnu ({autre})"),
    }
}

/// Etat du service d'apres `sc.exe query` (mots-cles anglais, stables d'une langue a l'autre).
pub(super) fn state_from_query(stdout: &str) -> Option<&'static str> {
    let upper = stdout.to_uppercase();
    [
        ("STOP_PENDING", "Stop Pending"),
        ("START_PENDING", "Start Pending"),
        ("CONTINUE_PENDING", "Continue Pending"),
        ("PAUSE_PENDING", "Pause Pending"),
        ("RUNNING", "Running"),
        ("STOPPED", "Stopped"),
        ("PAUSED", "Paused"),
    ]
    .into_iter()
    .find(|(mot, _)| upper.contains(mot))
    .map(|(_, etat)| etat)
}

fn sc(args: &str) -> process::CmdResult {
    process::run("sc.exe", args, constants::TIMEOUT_LONG)
}

fn reported(r: &process::CmdResult, code: i32) -> bool {
    r.exit_code == code || r.stdout.contains(&code.to_string())
}

fn query_state(nom: &str) -> Result<Option<&'static str>, String> {
    let r = sc(&format!("query \"{nom}\""));
    if reported(&r, SC_SERVICE_ABSENT) {
        return Ok(None);
    }
    state_from_query(&r.stdout)
        .map(Some)
        .ok_or_else(|| format!("état du service {nom} illisible (sc query, code {})", r.exit_code))
}

pub(super) fn read(nom: &str, voulu: &str) -> Result<OpState, String> {
    let cle = format!(r"{}\{}", constants::REG_SERVICES, nom);
    let Some(start) = registry::read_dword(&cle, "Start")? else {
        return Ok(OpState::absent("absent"));
    };
    let Some(etat) = query_state(nom)? else {
        return Ok(OpState::absent("absent"));
    };
    let delayed = registry::read_dword(&cle, "DelayedAutostart")?.unwrap_or(0) == 1;
    let mode = mode_from_start(start, delayed);
    Ok(OpState {
        present: true,
        conforme: mode == voulu,
        libelle: format!("{mode}, {etat}"),
        mode: Some(mode),
        etat: Some(etat.into()),
        ..Default::default()
    })
}

fn set_start(nom: &str, mode: &str) -> Result<(), String> {
    let r = sc(&format!("config \"{nom}\" start= {}", sc_start_value(mode)?));
    if r.success {
        Ok(())
    } else {
        Err(format!("sc config {nom} start= {mode} a échoué (code {}) : {}", r.exit_code, r.stdout.trim()))
    }
}

fn wait_stopped(nom: &str) -> Result<(), String> {
    for _ in 0..ARRET_ESSAIS {
        if query_state(nom)? == Some("Stopped") {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(ARRET_PAS_MS));
    }
    Err(format!("le service {nom} ne s'est pas arrêté en 20 s"))
}

pub(super) fn apply(nom: &str, demarrage: &str, arreter: bool, avant: &OpState) -> Result<(), String> {
    set_start(nom, demarrage)?;
    if arreter && avant.etat_texte() == Some("Running") {
        let r = sc(&format!("stop \"{nom}\""));
        if !r.success && !reported(&r, SC_SERVICE_NOT_ACTIVE) {
            return Err(format!("sc stop {nom} a échoué (code {}) : {}", r.exit_code, r.stdout.trim()));
        }
        wait_stopped(nom)?;
    }
    Ok(())
}

pub(super) fn restore(nom: &str, avant: &OpState) -> Result<(), String> {
    let mode = avant.mode.as_deref().ok_or("type de démarrage d'avant inconnu")?;
    set_start(nom, mode)?;
    if avant.etat_texte() == Some("Running") && query_state(nom)? != Some("Running") {
        let r = sc(&format!("start \"{nom}\""));
        if !r.success {
            return Err(format!("sc start {nom} a échoué (code {}) : {}", r.exit_code, r.stdout.trim()));
        }
    }
    Ok(())
}
