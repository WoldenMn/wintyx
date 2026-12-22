//! Operation `tache` : une tache planifiee (chemin et nom, `*` admis dans le nom)
//! desactivee ; le retour la reactive si elle etait active.

use super::super::types::OpState;
use super::check_text;
use crate::utils::{constants, process};

pub(super) fn validate(chemin: &str, nom: &str) -> Result<(), String> {
    if !chemin.starts_with('\\') || !chemin.ends_with('\\') {
        return Err(format!("chemin de tâche à écrire entre deux \\ : {chemin}"));
    }
    if chemin.len() > 1 {
        check_text("chemin de tâche", chemin, "\\{}")?;
    }
    check_text("nom de tâche", nom, "*{}")
}

fn powershell(script: &str) -> process::CmdResult {
    process::run(
        "powershell.exe",
        &format!("-NoProfile -ExecutionPolicy Bypass -Command \"{script}\""),
        constants::TIMEOUT_VERY_LONG,
    )
}

/// Ligne `TACHE|<nom>|<etat>|<coupee 0 ou 1>`, ou `ABSENT`.
pub(super) fn parse_read(stdout: &str) -> Result<OpState, String> {
    let line = stdout
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("TACHE|") || *l == "ABSENT")
        .ok_or_else(|| format!("lecture de la tâche illisible : {}", stdout.trim()))?;
    if line == "ABSENT" {
        return Ok(OpState::absent("absente"));
    }
    let parts: Vec<&str> = line.splitn(4, '|').collect();
    let [_, nom_reel, state, coupee] = parts[..] else {
        return Err(format!("lecture de la tâche illisible : {line}"));
    };
    let coupee = coupee == "1";
    let libelle = if coupee && state != "Disabled" {
        "Disabled, instance en cours".to_string()
    } else if coupee {
        "Disabled".to_string()
    } else {
        state.to_string()
    };
    Ok(OpState {
        present: true,
        conforme: coupee,
        libelle,
        nom_reel: Some(nom_reel.to_string()),
        etat: Some(if coupee { "Disabled".into() } else { state.into() }),
        ..Default::default()
    })
}

pub(super) fn read(chemin: &str, nom: &str) -> Result<OpState, String> {
    let script = format!(
        "$t = @(Get-ScheduledTask -TaskPath '{p}' -ErrorAction SilentlyContinue | Where-Object {{ $_.TaskName -like '{n}' }}) | Select-Object -First 1; \
         if (-not $t) {{ 'ABSENT' }} else {{ $c = ($t.State -eq 'Disabled') -or ($t.Settings -and -not $t.Settings.Enabled); \
         'TACHE|{{0}}|{{1}}|{{2}}' -f $t.TaskName, $t.State, [int]$c }}",
        p = process::escape_powershell(chemin),
        n = process::escape_powershell(nom),
    );
    let r = powershell(&script);
    if !r.success {
        return Err(format!("Get-ScheduledTask a échoué (code {}) : {}", r.exit_code, r.stderr.trim()));
    }
    parse_read(&r.stdout)
}

fn switch(chemin: &str, avant: &OpState, verbe: &str) -> Result<(), String> {
    let nom_reel = avant.nom_reel.as_deref().ok_or("nom réel de la tâche inconnu")?;
    let script = format!(
        "Get-ScheduledTask -TaskPath '{}' -TaskName '{}' -ErrorAction Stop | {verbe}-ScheduledTask -ErrorAction Stop | Out-Null",
        process::escape_powershell(chemin),
        process::escape_powershell(nom_reel),
    );
    let r = powershell(&script);
    if r.success {
        Ok(())
    } else {
        Err(format!("{verbe}-ScheduledTask {chemin}{nom_reel} a échoué : {}", r.stderr.trim()))
    }
}

pub(super) fn apply(chemin: &str, avant: &OpState) -> Result<(), String> {
    switch(chemin, avant, "Disable")
}

pub(super) fn restore(chemin: &str, avant: &OpState) -> Result<(), String> {
    if avant.etat_texte() == Some("Disabled") {
        return Ok(());
    }
    switch(chemin, avant, "Enable")
}
