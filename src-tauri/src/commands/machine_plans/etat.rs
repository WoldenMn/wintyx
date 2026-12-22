//! Fichier d'etat public `%LOCALAPPDATA%\Wintyx\etat.json`, pour tout outil de
//! supervision ou script : resume du plan de machine et de la garde, ecrit apres
//! chaque apercu, application ou passage de garde. Rien d'identifiant (ni machine,
//! ni utilisateur, ni chemin). Interrupteur : `publierEtat` de
//! `%APPDATA%\Wintyx\reglages.json` (vrai par defaut) ; coupe, le fichier est retire.
//!
//! Schema 1 : { schema, version, ecritLe, reglages { total, enPlace, aFaire,
//! illisibles }, derives [{ id, titre }], applisRevenues [], garde { active,
//! prochaine, derniere }, remisParLaGarde [], laissesParLaGarde }. Les deux
//! dernieres cles s'ajoutent sans changer de schema : un lecteur qui ne les
//! connait pas les ignore.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use super::engine::ApercuElement;
use super::types::MachinePlan;
use crate::utils::{constants, process};

pub const SCHEMA: u32 = 1;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reglages {
    pub total: u32,
    pub en_place: u32,
    pub a_faire: u32,
    pub illisibles: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Derive {
    pub id: String,
    pub titre: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Garde {
    pub active: bool,
    pub prochaine: Option<String>,
    pub derniere: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EtatPublic {
    pub schema: u32,
    pub version: String,
    pub ecrit_le: String,
    pub reglages: Reglages,
    pub derives: Vec<Derive>,
    pub applis_revenues: Vec<String>,
    pub garde: Garde,
    /// Libelles de ce que le dernier passage de la garde a remis, sans donnee
    /// identifiante (`anonymiser`).
    pub remis_par_la_garde: Vec<String>,
    /// Operations que la garde a laissees au dernier passage (`gardeLaisses`).
    pub laisses_par_la_garde: u32,
}

fn etat_path() -> std::path::PathBuf {
    crate::utils::paths::wintyx_local_dir().join("etat.json")
}

/// La publication est-elle active ? Un reglage illisible la laisse active.
pub fn publication_active() -> bool {
    super::reglages::publier_etat(&super::reglages::path())
}

/// Active ou coupe la publication ; coupee, le fichier d'etat est retire. Rend la
/// phrase a dire si un `reglages.json` illisible a du etre mis de cote.
pub fn set_publication(active: bool) -> Result<Option<String>, String> {
    let note = super::reglages::modifier(&super::reglages::path(), |map| {
        map.insert(super::reglages::CLE_PUBLIER.into(), serde_json::Value::Bool(active));
        Ok(())
    })?;
    if !active {
        match std::fs::remove_file(etat_path()) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("etat.json non retiré : {e}")),
        }
    }
    Ok(note)
}

/// Remplace dans un libelle publie ce qui designerait la machine ou l'utilisateur
/// (dossier du profil, nom d'utilisateur, nom de machine) par la variable Windows.
pub fn anonymiser(texte: &str, remplacements: &[(&str, &str)]) -> String {
    let mut sortie = texte.to_string();
    for (valeur, variable) in remplacements {
        if valeur.len() < 3 {
            continue;
        }
        let bas = sortie.to_ascii_lowercase();
        let cible = valeur.to_ascii_lowercase();
        let mut morceaux = String::with_capacity(sortie.len());
        let mut debut = 0;
        for (i, _) in bas.match_indices(&cible) {
            if i < debut || !sortie.is_char_boundary(i) || !sortie.is_char_boundary(i + valeur.len()) {
                continue;
            }
            morceaux.push_str(&sortie[debut..i]);
            morceaux.push_str(variable);
            debut = i + valeur.len();
        }
        morceaux.push_str(&sortie[debut..]);
        sortie = morceaux;
    }
    sortie
}

/// Libelles remis par la garde, tels qu'ils peuvent sortir du poste.
pub fn libelles_publics(quoi: impl IntoIterator<Item = String>) -> Vec<String> {
    let env = |n: &str| std::env::var(n).unwrap_or_default();
    let (profil, utilisateur, machine) = (env("USERPROFILE"), env("USERNAME"), env("COMPUTERNAME"));
    let remplacements = [
        (profil.as_str(), "%USERPROFILE%"),
        (utilisateur.as_str(), "%USERNAME%"),
        (machine.as_str(), "%COMPUTERNAME%"),
    ];
    quoi.into_iter().map(|q| anonymiser(&q, &remplacements)).collect()
}

/// Comptes et derives tires d'un apercu : en place = deja fait, absent, ou ne
/// restant a faire que par des operations laissees (`gardeLaisses`) ;
/// derive = element recommande qui n'est pas en place.
pub fn reglages_from(plan: &MachinePlan, apercu: &[ApercuElement], laisses: &HashSet<String>) -> (Reglages, Vec<Derive>) {
    let mut r = Reglages { total: apercu.len() as u32, ..Default::default() };
    let mut derives = Vec::new();
    for (a, e) in apercu.iter().zip(&plan.elements) {
        let laissees = a
            .operations
            .iter()
            .zip(&e.operations)
            .filter(|(o, op)| o.etat.present && !o.etat.conforme && laisses.contains(&op.identity()))
            .count() as u32;
        let a_faire = a.a_faire.saturating_sub(laissees);
        if a.resume.starts_with("illisible") {
            r.illisibles += 1;
        } else if a_faire > 0 {
            r.a_faire += 1;
        } else {
            r.en_place += 1;
        }
        if e.defaut && (a_faire > 0 || a.resume.starts_with("illisible")) {
            derives.push(Derive { id: e.id.clone(), titre: e.titre.clone() });
        }
    }
    (r, derives)
}

/// Ligne `<etat>|<prochaine>|<derniere>` de la tache de garde.
pub(super) fn parse_garde(stdout: &str) -> Garde {
    let Some(line) = stdout.lines().map(str::trim).find(|l| l.matches('|').count() == 2) else {
        return Garde::default();
    };
    let f: Vec<&str> = line.split('|').collect();
    let date = |s: &str| (!s.is_empty()).then(|| s.to_string());
    Garde { active: f[0] == "Ready" || f[0] == "Running", prochaine: date(f[1]), derniere: date(f[2]) }
}

fn lire_garde() -> Garde {
    let script = format!(
        "$t = Get-ScheduledTask -TaskName '{}' -ErrorAction SilentlyContinue; if ($t) {{ $i = $t | Get-ScheduledTaskInfo; \
         $f = {{ param($d) if ($d -and $d.Year -gt 2000) {{ $d.ToString('s') }} else {{ '' }} }}; \
         '{{0}}|{{1}}|{{2}}' -f $t.State, (& $f $i.NextRunTime), (& $f $i.LastRunTime) }} else {{ 'absente||' }}",
        super::garde::NOM_TACHE
    );
    let r = process::run("powershell.exe", &format!("-NoProfile -ExecutionPolicy Bypass -Command \"{script}\""), constants::TIMEOUT_VERY_LONG);
    parse_garde(&r.stdout)
}

fn lire() -> EtatPublic {
    std::fs::read_to_string(etat_path())
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default()
}

/// Met a jour le fichier : `maj` change ce que la passe connait, le reste est garde.
/// Un echec se journalise sans arreter la passe qui l'a demande.
pub fn publier(maj: impl FnOnce(&mut EtatPublic)) {
    if !publication_active() {
        return;
    }
    let mut etat = lire();
    maj(&mut etat);
    etat.schema = SCHEMA;
    etat.version = env!("CARGO_PKG_VERSION").to_string();
    etat.ecrit_le = chrono::Local::now().format("%Y-%m-%dT%H:%M:%S").to_string();
    etat.garde = lire_garde();
    let ecrit = serde_json::to_string_pretty(&etat)
        .map_err(|e| e.to_string())
        .and_then(|t| crate::utils::fs_atomic::write_atomic(&etat_path(), t.as_bytes()).map_err(|e| e.to_string()));
    if let Err(e) = ecrit {
        crate::utils::logger::warn("machine_plans", &format!("etat.json non écrit : {e}"));
    }
}

pub fn publier_apercu(plan: &MachinePlan, apercu: &[ApercuElement]) {
    let laisses = super::reglages::laisses(&super::reglages::path()).identites();
    let (reglages, derives) = reglages_from(plan, apercu, &laisses);
    publier(|e| {
        e.reglages = reglages;
        e.derives = derives;
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commands::machine_plans::engine::ApercuElement;
    use crate::commands::machine_plans::types::PlanElement;

    fn element(id: &str, defaut: bool) -> PlanElement {
        PlanElement { id: id.into(), titre: format!("Titre {id}"), defaut, ..Default::default() }
    }

    fn apercu(id: &str, resume: &str, a_faire: u32) -> ApercuElement {
        ApercuElement { id: id.into(), resume: resume.into(), a_faire, operations: Vec::new() }
    }

    #[test]
    fn comptes_et_derives_du_plan() {
        let plan = MachinePlan {
            elements: vec![element("a", true), element("b", true), element("c", false), element("d", true)],
            ..Default::default()
        };
        let lus = [
            apercu("a", "déjà fait", 0),
            apercu("b", "à faire (1 sur 2)", 1),
            apercu("c", "à faire (1 sur 1)", 1),
            apercu("d", "illisible (1)", 0),
        ];
        let (r, derives) = reglages_from(&plan, &lus, &HashSet::new());
        assert_eq!(r, Reglages { total: 4, en_place: 1, a_faire: 2, illisibles: 1 });
        let ids: Vec<&str> = derives.iter().map(|d| d.id.as_str()).collect();
        assert_eq!(ids, ["b", "d"]);
    }

    #[test]
    fn une_operation_laissee_n_est_plus_une_derive() {
        use crate::commands::machine_plans::engine::ApercuOp;
        use crate::commands::machine_plans::types::{OpState, Operation};
        let appx = |nom: &str| Operation::Appx { nom: nom.into() };
        let revenue = || ApercuOp { quoi: String::new(), etat: OpState { present: true, conforme: false, ..Default::default() } };
        let mut bloat = element("bloat", true);
        bloat.operations = vec![appx("Microsoft.OutlookForWindows"), appx("Microsoft.MicrosoftOfficeHub")];
        let plan = MachinePlan { elements: vec![bloat], ..Default::default() };
        let lus = [ApercuElement { id: "bloat".into(), resume: "à faire (2 sur 2)".into(), a_faire: 2, operations: vec![revenue(), revenue()] }];
        let outlook: HashSet<String> = [appx("Microsoft.OutlookForWindows").identity()].into();
        let (r, derives) = reglages_from(&plan, &lus, &outlook);
        assert_eq!((r.a_faire, derives.len()), (1, 1), "OfficeHub reste à faire");
        let tout: HashSet<String> = plan.elements[0].operations.iter().map(Operation::identity).collect();
        let (r, derives) = reglages_from(&plan, &lus, &tout);
        assert_eq!((r.en_place, r.a_faire), (1, 0));
        assert!(derives.is_empty(), "un élément tout laissé reste signalé : {derives:?}");
    }

    #[test]
    fn garde_lue_depuis_la_tache() {
        assert_eq!(
            parse_garde("Ready|2026-01-05T12:00:00|"),
            Garde { active: true, prochaine: Some("2026-01-05T12:00:00".into()), derniere: None }
        );
        assert_eq!(parse_garde("absente||"), Garde::default());
        assert_eq!(parse_garde("rien"), Garde::default());
    }

    #[test]
    fn champs_publics_en_camel_case() {
        let texte = serde_json::to_string(&EtatPublic::default()).unwrap();
        for champ in ["\"schema\"", "\"ecritLe\"", "\"enPlace\"", "\"aFaire\"", "\"applisRevenues\"", "\"prochaine\""] {
            assert!(texte.contains(champ), "{champ} absent de {texte}");
        }
    }

    #[test]
    fn un_ancien_etat_sans_les_cles_de_la_garde_se_relit() {
        let ancien = r#"{ "schema": 1, "version": "2.20.4", "ecritLe": "2026-01-01T12:00:00", "reglages": { "total": 1, "enPlace": 1, "aFaire": 0, "illisibles": 0 }, "derives": [], "applisRevenues": [], "garde": { "active": true, "prochaine": null, "derniere": null } }"#;
        let etat: EtatPublic = serde_json::from_str(ancien).unwrap();
        assert_eq!(etat.reglages.total, 1);
        assert!(etat.remis_par_la_garde.is_empty());
        let texte = serde_json::to_string(&etat).unwrap();
        assert!(texte.contains("\"remisParLaGarde\"") && texte.contains("\"laissesParLaGarde\""), "{texte}");
    }

    #[test]
    fn les_libelles_publies_ne_portent_ni_profil_ni_utilisateur_ni_machine() {
        let remplacements = [
            (r"C:\Users\Exemple", "%USERPROFILE%"),
            ("Exemple", "%USERNAME%"),
            ("POSTE-ESSAI", "%COMPUTERNAME%"),
        ];
        let libelle = r"Registre Editeur\Chemin = c:\users\exemple\AppData\outil.exe sur poste-essai";
        assert_eq!(anonymiser(libelle, &remplacements), r"Registre Editeur\Chemin = %USERPROFILE%\AppData\outil.exe sur %COMPUTERNAME%");
        assert_eq!(anonymiser("Tâche \\StartCN : désactivée", &remplacements), "Tâche \\StartCN : désactivée");
        assert_eq!(anonymiser("abc", &[("", "%USERNAME%")]), "abc");
    }
}
