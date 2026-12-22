//! Operation `appx` : une appli du Store, nommee exactement, desinstallee pour
//! l'utilisateur. Le retour ouvre sa page du Store : une appli ne se reinstalle pas
//! en silence.

use serde::Deserialize;

use super::super::types::OpState;
use super::{check_text, Ctx};
use crate::utils::{constants, process};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Paquet {
    pub name: String,
    #[serde(default)]
    pub package_full_name: String,
    #[serde(default)]
    pub package_family_name: String,
}

pub(super) fn validate(nom: &str) -> Result<(), String> {
    check_text("nom d'appli", nom, "")
}

fn powershell(script: &str, timeout: u64) -> process::CmdResult {
    process::run("powershell.exe", &format!("-NoProfile -ExecutionPolicy Bypass -Command \"{script}\""), timeout)
}

/// `ConvertTo-Json` rend un objet seul pour un paquet unique, un tableau sinon.
pub(super) fn parse_packages(stdout: &str) -> Result<Vec<Paquet>, String> {
    let texte = stdout.trim();
    if texte.is_empty() {
        return Ok(Vec::new());
    }
    let json: serde_json::Value = serde_json::from_str(texte).map_err(|e| format!("liste des applis illisible : {e}"))?;
    let items = match json {
        serde_json::Value::Array(a) => a,
        obj @ serde_json::Value::Object(_) => vec![obj],
        _ => Vec::new(),
    };
    items
        .into_iter()
        .map(|v| serde_json::from_value(v).map_err(|e| format!("appli illisible : {e}")))
        .collect()
}

fn packages(ctx: &mut Ctx) -> Result<&Vec<Paquet>, String> {
    if ctx.appx.is_none() {
        let r = powershell(
            "Get-AppxPackage | Select-Object Name, PackageFullName, PackageFamilyName | ConvertTo-Json -Compress",
            constants::TIMEOUT_EXTRA,
        );
        if !r.success {
            return Err(format!("lecture des applis du Store impossible (code {}) : {}", r.exit_code, r.stderr.trim()));
        }
        ctx.appx = Some(parse_packages(&r.stdout)?);
    }
    Ok(ctx.appx.get_or_insert_with(Vec::new))
}

pub(super) fn read(nom: &str, ctx: &mut Ctx) -> Result<OpState, String> {
    let found = packages(ctx)?.iter().find(|p| p.name.eq_ignore_ascii_case(nom)).cloned();
    Ok(match found {
        None => OpState::absent("non installée"),
        Some(p) => OpState {
            present: true,
            conforme: false,
            libelle: "installée".into(),
            complet: Some(p.package_full_name),
            famille: Some(p.package_family_name),
            ..Default::default()
        },
    })
}

pub(super) fn apply(avant: &OpState, ctx: &mut Ctx) -> Result<(), String> {
    let complet = avant.complet.as_deref().ok_or("nom complet de l'appli inconnu")?;
    let r = powershell(
        &format!("Remove-AppxPackage -Package '{}' -ErrorAction Stop", process::escape_powershell(complet)),
        constants::TIMEOUT_EXTRA,
    );
    ctx.appx = None;
    if r.success {
        Ok(())
    } else {
        Err(format!("Remove-AppxPackage a rendu le code {} : {}", r.exit_code, r.stderr.trim()))
    }
}

pub(super) fn restore(avant: &OpState) -> Result<(), String> {
    let famille = avant.famille.as_deref().ok_or("famille de l'appli inconnue")?;
    check_text("famille d'appli", famille, "")?;
    let r = process::run(
        "cmd.exe",
        &format!("/c start \"\" \"ms-windows-store://pdp/?PFN={famille}\""),
        constants::TIMEOUT_SHORT,
    );
    if r.success {
        Ok(())
    } else {
        Err(format!("page du Store non ouverte (code {})", r.exit_code))
    }
}
