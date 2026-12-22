//! Tache planifiee de la garde (`wintyx-garde`) : lecture de son etat, activation
//! chaque lundi a 12:00, coupure sans suppression.
//!
//! La tache tourne avec les droits eleves : elle lance une copie de `wintyx-cli.exe`
//! posee sous `Program Files\Wintyx\garde`, que seuls SYSTEM, les administrateurs et
//! TrustedInstaller peuvent ecrire. Celle du profil (`%LOCALAPPDATA%\Wintyx`) reste
//! modifiable par n'importe quel programme du compte, qui serait alors lance en
//! administrateur sans demande de Windows.

use std::path::{Path, PathBuf};

use crate::utils::{constants, process};

pub const NOM_TACHE: &str = "wintyx-garde";
const NOM_EXE: &str = "wintyx-cli.exe";

fn powershell(script: &str) -> process::CmdResult {
    process::run("powershell.exe", &format!("-NoProfile -ExecutionPolicy Bypass -Command \"{script}\""), constants::TIMEOUT_VERY_LONG)
}

fn last_line(r: &process::CmdResult) -> String {
    r.stdout.lines().map(str::trim).rfind(|l| !l.is_empty()).unwrap_or_default().to_string()
}

/// Etat de la tache planifiee : `Ready`, `Disabled`, `Running`, ou `absente`.
pub fn etat_tache() -> Result<String, String> {
    let r = powershell(&format!(
        "$t = Get-ScheduledTask -TaskName '{NOM_TACHE}' -ErrorAction SilentlyContinue; if ($t) {{ [string]$t.State }} else {{ 'absente' }}"
    ));
    if r.success {
        Ok(last_line(&r))
    } else {
        Err(format!("lecture de la tâche {NOM_TACHE} impossible : {}", r.stderr.trim()))
    }
}

/// Dossier protege de l'executable de la garde : `Program Files\Wintyx\garde`.
pub fn dossier_garde() -> Result<PathBuf, String> {
    crate::utils::known_folders::program_files_dir()
        .map(|p| p.join("Wintyx").join("garde"))
        .ok_or_else(|| "dossier Program Files introuvable : garde non activée".to_string())
}

/// Copie `source` dans `dossier` sous le nom `wintyx-cli.exe`, sauf si la copie
/// est deja identique ou si `source` est deja la copie.
pub fn poser_exe(source: &Path, dossier: &Path) -> Result<PathBuf, String> {
    let cible = dossier.join(NOM_EXE);
    if source == cible {
        return Ok(cible);
    }
    let octets = std::fs::read(source).map_err(|e| format!("lecture de {} : {e}", source.display()))?;
    if std::fs::read(&cible).is_ok_and(|actuel| actuel == octets) {
        return Ok(cible);
    }
    crate::utils::fs_atomic::write_atomic(&cible, &octets).map_err(|e| format!("copie vers {} : {e}", cible.display()))?;
    Ok(cible)
}

/// Script qui echoue si l'executable, son dossier ou le dossier parent ont un
/// proprietaire, ou un droit d'ecriture effectif, hors de SYSTEM, des
/// administrateurs et de TrustedInstaller. `$c` doit porter le chemin de l'exe.
pub fn script_controle() -> &'static str {
    "$sur = @('S-1-5-18','S-1-5-32-544','S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'); \
     $d = Split-Path -LiteralPath $c; \
     foreach ($p in @((Split-Path -LiteralPath $d), $d, $c)) { \
       $acl = Get-Acl -LiteralPath $p -ErrorAction Stop; \
       $o = $acl.GetOwner([Security.Principal.SecurityIdentifier]).Value; \
       if ($sur -notcontains $o) { throw ('propriétaire hors administrateurs (' + $o + ') : ' + $p) }; \
       foreach ($r in $acl.GetAccessRules($true, $true, [Security.Principal.SecurityIdentifier])) { \
         if ($r.AccessControlType -ne 'Allow' -or ([int]$r.PropagationFlags -band 2)) { continue }; \
         if (([long]$r.FileSystemRights -band 0x500D0156) -eq 0) { continue }; \
         if ($sur -notcontains $r.IdentityReference.Value) { throw ('écriture ouverte à ' + $r.IdentityReference.Value + ' : ' + $p) } } }"
}

/// Script d'activation : controle des droits, puis creation de la tache ou
/// repointage de celle qui existe vers `cli`, et activation.
pub fn script_activer(cli: &str) -> String {
    format!(
        "$c = '{cli}'; $n = '{NOM_TACHE}'; {controle}; \
         $a = New-ScheduledTaskAction -Execute (Join-Path $env:SystemRoot 'System32\\conhost.exe') -Argument ('--headless {{0}}{{1}}{{0}} plan garde' -f [char]34, $c); \
         if (Get-ScheduledTask -TaskName $n -ErrorAction SilentlyContinue) {{ Set-ScheduledTask -TaskName $n -Action $a -ErrorAction Stop | Out-Null; Enable-ScheduledTask -TaskName $n -ErrorAction Stop | Out-Null }} else {{ \
         $d = New-ScheduledTaskTrigger -Weekly -DaysOfWeek Monday -At '12:00'; \
         $p = New-ScheduledTaskPrincipal -UserId ([Security.Principal.WindowsIdentity]::GetCurrent().Name) -LogonType Interactive -RunLevel Highest; \
         $r = New-ScheduledTaskSettingsSet -StartWhenAvailable -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit (New-TimeSpan -Minutes 15); \
         Register-ScheduledTask -TaskName $n -Action $a -Trigger $d -Principal $p -Settings $r -Description 'Remet chaque lundi les réglages validés dans Wintyx (plans de machine) si une mise à jour les a défaits. Interrupteur : Wintyx, Couper la garde.' -ErrorAction Stop | Out-Null }}; \
         $t = Get-ScheduledTask -TaskName $n; \
         if (-not $t.Actions[0].Arguments.Contains($c)) {{ throw ('tâche non repointée : ' + $t.Actions[0].Arguments) }}; \
         [string]$t.State",
        controle = script_controle()
    )
}

/// Pose l'executable sous `Program Files`, puis cree ou repointe la tache :
/// chaque lundi a 12:00, rattrapee au demarrage suivant, 15 min au plus, avec
/// les droits eleves de l'utilisateur. Refuse si la copie reste modifiable sans droits.
pub fn activer(source: &Path) -> Result<String, String> {
    crate::utils::admin::require_admin("Activer la garde").map_err(|e| e.to_string())?;
    let cible = poser_exe(source, &dossier_garde()?)?;
    let cli = cible.display().to_string();
    if cli.contains(['\'', '"']) {
        return Err(format!("chemin de la ligne de commande refusé : {cli}"));
    }
    let r = powershell(&script_activer(&cli));
    let etat = last_line(&r);
    if r.success && etat == "Ready" {
        Ok(etat)
    } else {
        Err(format!("garde non activée (état {etat}) : {}", r.stderr.trim()))
    }
}

/// Desactive la tache sans la supprimer.
pub fn couper() -> Result<String, String> {
    crate::utils::admin::require_admin("Couper la garde").map_err(|e| e.to_string())?;
    if etat_tache()? == "absente" {
        return Ok("absente".into());
    }
    let r = powershell(&format!(
        "Disable-ScheduledTask -TaskName '{NOM_TACHE}' -ErrorAction Stop | Out-Null; [string](Get-ScheduledTask -TaskName '{NOM_TACHE}').State"
    ));
    let etat = last_line(&r);
    if r.success && etat == "Disabled" {
        Ok(etat)
    } else {
        Err(format!("garde non coupée (état {etat}) : {}", r.stderr.trim()))
    }
}

#[cfg(test)]
#[path = "garde_tache_tests.rs"]
mod tests;
