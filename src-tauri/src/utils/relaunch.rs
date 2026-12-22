//! Relance de Wintyx en administrateur sans perdre l'instance elevee.
//!
//! Le plugin d'instance unique ferme toute instance qui demarre pendant qu'une
//! autre tient son verrou : une instance elevee lancee avant la sortie de
//! l'appelante se fermait donc aussitot, en silence. L'appelante passe son PID a
//! la nouvelle (`--relance-admin <pid>`), qui attend sa fin avant de demarrer
//! Tauri.

use std::time::Duration;

use super::{admin, constants, logger};

pub const RELAUNCH_FLAG: &str = "--relance-admin";

#[derive(Debug, PartialEq, Eq)]
pub enum WaitOutcome {
    Exited,
    TimedOut,
    Unavailable(String),
}

pub fn relaunch_parameters(previous_pid: u32) -> String {
    format!("{RELAUNCH_FLAG} {previous_pid}")
}

pub fn previous_pid_from_args(args: &[String]) -> Option<u32> {
    let pos = args.iter().position(|a| a == RELAUNCH_FLAG)?;
    args.get(pos + 1)?.parse().ok()
}

/// A appeler avant le demarrage de Tauri : si l'instance vient d'une relance en
/// administrateur, journalise son demarrage et attend la fin de l'appelante.
pub fn wait_for_previous_instance() {
    let args: Vec<String> = std::env::args().collect();
    let Some(pid) = previous_pid_from_args(&args) else { return };
    logger::info(
        "admin",
        &format!("Instance relancee demarree (jeton eleve : {}), attente de la fin de l'instance {pid}", admin::is_admin()),
    );
    match wait_for_process_exit(pid, Duration::from_millis(constants::RELAUNCH_WAIT_PREVIOUS_MS)) {
        WaitOutcome::Exited => logger::info("admin", "Instance precedente terminee, demarrage de l'instance elevee"),
        WaitOutcome::TimedOut => logger::warn(
            "admin",
            &format!("Instance {pid} toujours vivante apres {} ms : l'instance unique peut fermer celle-ci", constants::RELAUNCH_WAIT_PREVIOUS_MS),
        ),
        WaitOutcome::Unavailable(e) => logger::warn("admin", &format!("Attente de l'instance {pid} impossible : {e}")),
    }
}

#[cfg(windows)]
mod ffi {
    pub type Handle = *mut core::ffi::c_void;
    pub const SYNCHRONIZE: u32 = 0x0010_0000;
    pub const WAIT_OBJECT_0: u32 = 0;
    pub const WAIT_TIMEOUT: u32 = 0x102;
    pub const ERROR_INVALID_PARAMETER: i32 = 87;
    pub const ERROR_CANCELLED: i32 = 1223;
    pub const SEE_MASK_NOASYNC: u32 = 0x100;
    pub const SW_SHOWNORMAL: i32 = 1;

    #[repr(C)]
    pub struct ShellExecuteInfoW {
        pub cb_size: u32,
        pub f_mask: u32,
        pub hwnd: Handle,
        pub lp_verb: *const u16,
        pub lp_file: *const u16,
        pub lp_parameters: *const u16,
        pub lp_directory: *const u16,
        pub n_show: i32,
        pub h_inst_app: Handle,
        pub lp_id_list: Handle,
        pub lp_class: *const u16,
        pub hkey_class: Handle,
        pub dw_hot_key: u32,
        pub h_icon_or_monitor: Handle,
        pub h_process: Handle,
    }

    #[link(name = "kernel32")]
    extern "system" {
        pub fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
        pub fn WaitForSingleObject(handle: Handle, ms: u32) -> u32;
        pub fn CloseHandle(handle: Handle) -> i32;
    }

    #[link(name = "shell32")]
    extern "system" {
        pub fn ShellExecuteExW(info: *mut ShellExecuteInfoW) -> i32;
    }
}

#[cfg(windows)]
pub fn wait_for_process_exit(pid: u32, timeout: Duration) -> WaitOutcome {
    // SAFETY: OpenProcess ne lit que ses arguments ; un handle non nul nous
    // appartient et est ferme ci-dessous.
    let handle = unsafe { ffi::OpenProcess(ffi::SYNCHRONIZE, 0, pid) };
    if handle.is_null() {
        let err = std::io::Error::last_os_error();
        return if err.raw_os_error() == Some(ffi::ERROR_INVALID_PARAMETER) {
            WaitOutcome::Exited
        } else {
            WaitOutcome::Unavailable(format!("OpenProcess: {err}"))
        };
    }
    let ms = u32::try_from(timeout.as_millis()).unwrap_or(u32::MAX - 1);
    // SAFETY: `handle` est un handle SYNCHRONIZE valide, ferme une seule fois.
    let status = unsafe { ffi::WaitForSingleObject(handle, ms) };
    let err = std::io::Error::last_os_error();
    unsafe { ffi::CloseHandle(handle) };
    match status {
        ffi::WAIT_OBJECT_0 => WaitOutcome::Exited,
        ffi::WAIT_TIMEOUT => WaitOutcome::TimedOut,
        other => WaitOutcome::Unavailable(format!("WaitForSingleObject {other:#x}: {err}")),
    }
}

#[cfg(not(windows))]
pub fn wait_for_process_exit(_pid: u32, _timeout: Duration) -> WaitOutcome {
    WaitOutcome::Unavailable("Windows seulement".into())
}

#[derive(Debug, PartialEq, Eq)]
pub enum LaunchError {
    Cancelled,
    Failed(String),
}

/// Lance `exe` en administrateur et attend la reponse a l'invite UAC, sans delai :
/// l'utilisateur peut prendre le temps qu'il veut pour repondre.
#[cfg(windows)]
pub fn launch_elevated(exe: &std::path::Path, parameters: &str) -> Result<(), LaunchError> {
    use std::os::windows::ffi::OsStrExt;
    let wide = |s: &std::ffi::OsStr| s.encode_wide().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let verb = wide(std::ffi::OsStr::new("runas"));
    let file = wide(exe.as_os_str());
    let params = wide(std::ffi::OsStr::new(parameters));
    let mut info = ffi::ShellExecuteInfoW {
        cb_size: std::mem::size_of::<ffi::ShellExecuteInfoW>() as u32,
        f_mask: ffi::SEE_MASK_NOASYNC,
        hwnd: std::ptr::null_mut(),
        lp_verb: verb.as_ptr(),
        lp_file: file.as_ptr(),
        lp_parameters: params.as_ptr(),
        lp_directory: std::ptr::null(),
        n_show: ffi::SW_SHOWNORMAL,
        h_inst_app: std::ptr::null_mut(),
        lp_id_list: std::ptr::null_mut(),
        lp_class: std::ptr::null(),
        hkey_class: std::ptr::null_mut(),
        dw_hot_key: 0,
        h_icon_or_monitor: std::ptr::null_mut(),
        h_process: std::ptr::null_mut(),
    };
    // SAFETY: `info` est un SHELLEXECUTEINFOW complet dont cbSize est juste ; les
    // chaines terminees par zero vivent jusqu'a la fin de l'appel ; sans
    // SEE_MASK_NOCLOSEPROCESS aucun handle n'est rendu.
    if unsafe { ffi::ShellExecuteExW(&mut info) } != 0 {
        return Ok(());
    }
    let err = std::io::Error::last_os_error();
    if err.raw_os_error() == Some(ffi::ERROR_CANCELLED) {
        Err(LaunchError::Cancelled)
    } else {
        Err(LaunchError::Failed(format!("ShellExecuteExW: {err}")))
    }
}

#[cfg(not(windows))]
pub fn launch_elevated(_exe: &std::path::Path, _parameters: &str) -> Result<(), LaunchError> {
    Err(LaunchError::Failed("Windows seulement".into()))
}

#[cfg(test)]
#[path = "relaunch_tests.rs"]
mod tests;
