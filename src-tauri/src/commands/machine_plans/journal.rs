//! Journaux d'un plan de machine : un dossier horodate par passage
//! (`<date>_<mode>`), son `journal.txt`, et la mesure du poste avant et apres.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use super::types::Mesure;
use crate::utils::{constants, process};

/// Dossier des journaux : `%LOCALAPPDATA%\Wintyx\Plans`, ou un dossier temporaire
/// pour un essai, qui ne se mele jamais aux vrais journaux.
pub fn journaux_dir(essai: bool) -> PathBuf {
    if essai {
        std::env::temp_dir().join("Wintyx-essai").join("Plans")
    } else {
        crate::utils::paths::wintyx_local_dir().join("Plans")
    }
}

/// Un passage : son dossier et son journal, recopie a l'ecran pour la ligne de commande.
pub struct Journal {
    pub dossier: PathBuf,
    echo: bool,
}

impl Journal {
    pub fn new(base: &Path, mode: &str, echo: bool) -> Result<Self, String> {
        let stamp = chrono::Local::now().format("%Y-%m-%d_%H%M%S").to_string();
        let mut dossier = base.join(format!("{stamp}_{mode}"));
        let mut n = 2;
        while dossier.exists() {
            dossier = base.join(format!("{stamp}-{n}_{mode}"));
            n += 1;
        }
        fs::create_dir_all(&dossier).map_err(|e| format!("dossier de journal {} : {e}", dossier.display()))?;
        Ok(Journal { dossier, echo })
    }

    pub fn ligne(&self, texte: &str) {
        if self.echo {
            println!("{texte}");
        }
        let entree = format!("{}  {texte}\n", chrono::Local::now().format("%H:%M:%S"));
        let ecrit = OpenOptions::new()
            .create(true)
            .append(true)
            .open(self.dossier.join("journal.txt"))
            .and_then(|mut f| f.write_all(entree.as_bytes()));
        if let Err(e) = ecrit {
            crate::utils::logger::warn("machine_plans", &format!("journal {} : {e}", self.dossier.display()));
        }
    }

    pub fn write_json<T: serde::Serialize>(&self, nom: &str, valeur: &T) -> Result<(), String> {
        let texte = serde_json::to_string_pretty(valeur).map_err(|e| e.to_string())?;
        crate::utils::fs_atomic::write_atomic(&self.dossier.join(nom), texte.as_bytes())
            .map_err(|e| format!("{nom} : {e}"))
    }
}

/// Ligne `<processus>|<ram en Go>|<services lances>` rendue par PowerShell.
pub(super) fn parse_mesure(stdout: &str) -> Option<Mesure> {
    let line = stdout.lines().map(str::trim).find(|l| l.matches('|').count() == 2)?;
    let f = process::parse_pipe_fields(line, 3)?;
    Some(Mesure {
        date: chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string(),
        processus: f[0].parse().ok()?,
        ram_utilisee_go: f[1].replace(',', ".").parse().ok()?,
        services_lances: f[2].parse().ok()?,
    })
}

/// Processus, memoire utilisee et services lances : la mesure d'avant et d'apres.
pub fn mesure() -> Option<Mesure> {
    let script = "$os = Get-CimInstance Win32_OperatingSystem; \
        $ram = [math]::Round(($os.TotalVisibleMemorySize - $os.FreePhysicalMemory) / 1MB, 1); \
        $svc = @(Get-CimInstance Win32_Service -Filter 'State=''Running''').Count; \
        '{0}|{1}|{2}' -f (Get-Process).Count, $ram.ToString([Globalization.CultureInfo]::InvariantCulture), $svc";
    let r = process::run(
        "powershell.exe",
        &format!("-NoProfile -ExecutionPolicy Bypass -Command \"{script}\""),
        constants::TIMEOUT_VERY_LONG,
    );
    let m = parse_mesure(&r.stdout);
    if m.is_none() {
        crate::utils::logger::warn("machine_plans", &format!("mesure illisible (code {}) : {}", r.exit_code, r.stderr.trim()));
    }
    m
}

/// Dossiers d'application (`*_appliquer`) du plus ancien au plus recent.
pub fn applications(base: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(base) else {
        return Vec::new();
    };
    let mut dossiers: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.ends_with("_appliquer")))
        .collect();
    dossiers.sort();
    dossiers
}

pub fn est_annule(dossier: &Path) -> bool {
    dossier.join("annule.txt").exists()
}
