//! Lecture et ecriture d'une valeur registre de type quelconque, utilisees par les
//! plans de machine : une valeur se relit avec son type pour etre remise a
//! l'identique au retour arriere.

use windows_registry::Type;

use super::{backup, parse_root_and_subpath, read::is_not_found_code};

/// Contenu type d'une valeur registre. Les noms de genre suivent ceux de
/// `RegistryValueKind` (.NET) pour garder le format des plans et des instantanes.
#[derive(Debug, Clone, PartialEq)]
pub enum RegData {
    DWord(u32),
    QWord(u64),
    String(String),
    ExpandString(String),
    MultiString(Vec<String>),
    Binary(Vec<u8>),
}

impl RegData {
    pub fn genre(&self) -> &'static str {
        match self {
            RegData::DWord(_) => "DWord",
            RegData::QWord(_) => "QWord",
            RegData::String(_) => "String",
            RegData::ExpandString(_) => "ExpandString",
            RegData::MultiString(_) => "MultiString",
            RegData::Binary(_) => "Binary",
        }
    }

    /// Texte de la valeur, comme PowerShell l'ecrit dans une chaine (`"$valeur"`).
    pub fn display(&self) -> String {
        match self {
            RegData::DWord(v) => v.to_string(),
            RegData::QWord(v) => v.to_string(),
            RegData::String(s) | RegData::ExpandString(s) => s.clone(),
            RegData::MultiString(v) => v.join(" "),
            RegData::Binary(b) => b.iter().map(u8::to_string).collect::<Vec<_>>().join(" "),
        }
    }

    pub fn to_json(&self) -> serde_json::Value {
        match self {
            RegData::DWord(v) => serde_json::Value::from(*v),
            RegData::QWord(v) => serde_json::Value::from(*v),
            RegData::String(s) | RegData::ExpandString(s) => serde_json::Value::from(s.clone()),
            RegData::MultiString(v) => serde_json::Value::from(v.clone()),
            RegData::Binary(b) => serde_json::Value::from(b.clone()),
        }
    }

    /// Construit la donnee a ecrire a partir d'un genre et d'une valeur JSON.
    pub fn from_json(genre: &str, valeur: &serde_json::Value) -> Result<Self, String> {
        let texte = || match valeur {
            serde_json::Value::String(s) => Ok(s.clone()),
            serde_json::Value::Number(n) => Ok(n.to_string()),
            autre => Err(format!("valeur {autre} illisible pour le genre {genre}")),
        };
        let entier = || -> Result<u64, String> {
            match valeur {
                serde_json::Value::Number(n) => n.as_u64().ok_or_else(|| format!("{n} n'est pas un entier positif")),
                serde_json::Value::String(s) => s.trim().parse().map_err(|_| format!("« {s} » n'est pas un entier")),
                autre => Err(format!("valeur {autre} illisible pour le genre {genre}")),
            }
        };
        match genre {
            "DWord" => u32::try_from(entier()?).map(RegData::DWord).map_err(|_| "valeur hors des 32 bits".to_string()),
            "QWord" => entier().map(RegData::QWord),
            "String" => texte().map(RegData::String),
            "ExpandString" => texte().map(RegData::ExpandString),
            "MultiString" => serde_json::from_value(valeur.clone())
                .map(RegData::MultiString)
                .map_err(|e| format!("liste de chaines illisible : {e}")),
            "Binary" => serde_json::from_value(valeur.clone())
                .map(RegData::Binary)
                .map_err(|e| format!("octets illisibles : {e}")),
            autre => Err(format!("genre de valeur inconnu : {autre}")),
        }
    }
}

fn wide_to_string(wide: &[u16]) -> String {
    let end = wide.iter().position(|&c| c == 0).unwrap_or(wide.len());
    String::from_utf16_lossy(&wide[..end])
}

/// Lit une valeur avec son type. `Ok(None)` : cle ou valeur absente.
pub fn read_value(path: &str, name: &str) -> Result<Option<RegData>, String> {
    let (root, sub) = parse_root_and_subpath(path).ok_or_else(|| format!("chemin registre invalide '{path}'"))?;
    let key = match root.open(sub) {
        Ok(key) => key,
        Err(e) if is_not_found_code(e.code().0) => return Ok(None),
        Err(e) => return Err(format!("{path} : {}", e.message())),
    };
    let value = match key.get_value(name) {
        Ok(v) => v,
        Err(e) if is_not_found_code(e.code().0) => return Ok(None),
        Err(e) => return Err(format!("{path} ({name}) : {}", e.message())),
    };
    let data = match value.ty() {
        Type::U32 => RegData::DWord(u32::try_from(value).map_err(|e| e.message())?),
        Type::U64 => RegData::QWord(u64::try_from(value).map_err(|e| e.message())?),
        Type::String => RegData::String(wide_to_string(value.as_wide())),
        Type::ExpandString => RegData::ExpandString(wide_to_string(value.as_wide())),
        Type::MultiString => RegData::MultiString(Vec::<String>::try_from(value).map_err(|e| e.message())?),
        Type::Bytes | Type::Other(_) => RegData::Binary(value.to_vec()),
    };
    Ok(Some(data))
}

/// Ecrit une valeur typee, apres sauvegarde de l'ancienne (`RegistryBackups`).
pub fn write_value(path: &str, name: &str, data: &RegData) -> Result<(), String> {
    let (root, sub) = parse_root_and_subpath(path).ok_or_else(|| format!("chemin registre invalide '{path}'"))?;
    backup::backup_before_write(path, name);
    let key = root.create(sub).map_err(|e| format!("{path} : {}", e.message()))?;
    let written = match data {
        RegData::DWord(v) => key.set_u32(name, *v),
        RegData::QWord(v) => key.set_u64(name, *v),
        RegData::String(s) => key.set_string(name, s.as_str()),
        RegData::ExpandString(s) => key.set_expand_string(name, s.as_str()),
        RegData::MultiString(v) => {
            let refs: Vec<&str> = v.iter().map(String::as_str).collect();
            key.set_multi_string(name, &refs)
        }
        RegData::Binary(b) => key.set_bytes(name, Type::Bytes, b),
    };
    written.map_err(|e| format!("{path} ({name}) : {}", e.message()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ESSAI: &str = r"HKCU\Software\Wintyx-Essai-Typed";

    #[test]
    fn from_json_refuse_un_genre_inconnu() {
        assert!(RegData::from_json("GenreInvalide", &serde_json::json!(1)).is_err());
    }

    #[test]
    fn from_json_accepte_un_dword_en_texte_et_une_chaine_en_nombre() {
        assert_eq!(RegData::from_json("DWord", &serde_json::json!("7")).unwrap(), RegData::DWord(7));
        assert_eq!(RegData::from_json("String", &serde_json::json!(1)).unwrap(), RegData::String("1".into()));
    }

    #[test]
    fn ecriture_puis_relecture_garde_le_type() {
        let cas = [
            ("D", RegData::DWord(5)),
            ("S", RegData::String("1".into())),
            ("E", RegData::ExpandString("%TEMP%".into())),
            ("B", RegData::Binary(vec![3, 0, 0, 0, 1])),
        ];
        for (nom, data) in &cas {
            write_value(ESSAI, nom, data).unwrap();
            assert_eq!(read_value(ESSAI, nom).unwrap().as_ref(), Some(data));
        }
        assert_eq!(read_value(ESSAI, "Absente").unwrap(), None);
        assert_eq!(read_value(r"HKCU\Software\Wintyx-Cle-Qui-N-Existe-Pas", "x").unwrap(), None);
        windows_registry::CURRENT_USER
            .remove_tree(r"Software\Wintyx-Essai-Typed")
            .expect("nettoyage de la cle d'essai");
    }
}
