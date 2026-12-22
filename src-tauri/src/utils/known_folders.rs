//! Dossiers connus de Windows : le Bureau suit la redirection (OneDrive, profil
//! itinerant) que `USERPROFILE\Desktop` ne voit pas ; `Program Files` est lu au
//! systeme, pas dans une variable d'environnement que l'utilisateur peut changer.

use std::path::PathBuf;

#[repr(C)]
struct Guid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

const FOLDERID_DESKTOP: Guid = Guid {
    data1: 0xB4BF_CC3A,
    data2: 0xDB2C,
    data3: 0x424C,
    data4: [0xB0, 0x29, 0x7F, 0xE9, 0x9A, 0x87, 0xC6, 0x41],
};

const FOLDERID_PROGRAM_FILES: Guid = Guid {
    data1: 0x905E_63B6,
    data2: 0xC1BF,
    data3: 0x494E,
    data4: [0xB2, 0x9C, 0x65, 0xB7, 0x32, 0xD3, 0xD2, 0x1A],
};

#[link(name = "shell32")]
extern "system" {
    fn SHGetKnownFolderPath(
        rfid: *const Guid,
        flags: u32,
        token: *mut core::ffi::c_void,
        path: *mut *mut u16,
    ) -> i32;
}

#[link(name = "ole32")]
extern "system" {
    fn CoTaskMemFree(ptr: *mut core::ffi::c_void);
}

pub fn desktop_dir() -> PathBuf {
    known_desktop().unwrap_or_else(fallback_desktop)
}

/// `Program Files` de la machine (64 bits pour un binaire 64 bits), ou `None`
/// si Windows ne le donne pas : l'appelant refuse alors plutot que de deviner.
pub fn program_files_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_PROGRAM_FILES)
}

fn known_desktop() -> Option<PathBuf> {
    known_folder(&FOLDERID_DESKTOP)
}

fn known_folder(id: &Guid) -> Option<PathBuf> {
    let mut raw: *mut u16 = std::ptr::null_mut();
    // SAFETY : `raw` est un pointeur de sortie valide ; en cas de succes la
    // chaine UTF-16 terminee par NUL est allouee par le systeme et liberee
    // par CoTaskMemFree apres copie.
    let hr = unsafe { SHGetKnownFolderPath(id, 0, std::ptr::null_mut(), &mut raw) };
    if raw.is_null() {
        return None;
    }
    let path = if hr >= 0 {
        // SAFETY : succes -> `raw` pointe une chaine NUL-terminee ; on la parcourt
        // jusqu'au NUL sans depasser sa fin.
        let len = (0..).take_while(|&i| unsafe { *raw.add(i) } != 0).count();
        let slice = unsafe { std::slice::from_raw_parts(raw, len) };
        Some(PathBuf::from(String::from_utf16_lossy(slice)))
    } else {
        None
    };
    // SAFETY : `raw` a ete alloue par SHGetKnownFolderPath, y compris en cas d'echec.
    unsafe { CoTaskMemFree(raw as *mut core::ffi::c_void) };
    path
}

fn fallback_desktop() -> PathBuf {
    let profile = std::env::var("USERPROFILE").unwrap_or_else(|_| {
        let drive = std::env::var("SYSTEMDRIVE").unwrap_or_else(|_| "C:".to_string());
        PathBuf::from(drive).join("Users").join("Default").to_string_lossy().to_string()
    });
    PathBuf::from(profile).join("Desktop")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_files_is_resolved_to_an_existing_directory() {
        let dir = program_files_dir().expect("SHGetKnownFolderPath doit repondre");
        assert!(dir.is_dir() && dir.is_absolute(), "{}", dir.display());
    }

    #[test]
    fn desktop_is_resolved_to_an_existing_directory() {
        let dir = known_desktop().expect("SHGetKnownFolderPath doit repondre");
        assert!(dir.is_dir(), "{}", dir.display());
    }

    #[test]
    fn fallback_ends_with_desktop() {
        assert!(fallback_desktop().ends_with("Desktop"));
    }
}
