//! Ouverture directe d'une page : `wintyx.exe --page <id>` (raccourci, Stream Deck,
//! outil de supervision). Une seule instance : relancer Wintyx deja ouvert ramene sa
//! fenetre au premier plan et change de page.

/// Evenement envoye a la fenetre deja ouverte, avec l'id de la page.
pub const EVENT_OPEN_PAGE: &str = "ouvrir-page";

/// Id de page lu apres `--page` : minuscules, chiffres et tirets seulement.
pub fn page_from_args(args: &[String]) -> Option<String> {
    let id = args.iter().skip_while(|a| a.as_str() != "--page").nth(1)?;
    let ok = !id.is_empty() && id.len() <= 40 && id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    ok.then(|| id.clone())
}

#[tauri::command]
#[specta::specta]
pub fn get_start_page() -> Option<String> {
    page_from_args(&std::env::args().collect::<Vec<_>>())
}

/// Seconde instance : montre la fenetre existante et lui passe la page demandee.
pub fn on_second_instance(app: &tauri::AppHandle, argv: Vec<String>) {
    use tauri::{Emitter, Manager};
    if let Some(w) = app.get_webview_window("main") {
        let shown = w.unminimize().and_then(|_| w.show()).and_then(|_| w.set_focus());
        if let Err(e) = shown {
            crate::utils::logger::warn("start_page", &format!("fenêtre non ramenée : {e}"));
        }
    }
    if let Some(page) = page_from_args(&argv) {
        if let Err(e) = app.emit(EVENT_OPEN_PAGE, page) {
            crate::utils::logger::warn("start_page", &format!("page non transmise : {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::page_from_args;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn lit_la_page_apres_le_drapeau() {
        assert_eq!(page_from_args(&args(&["wintyx.exe", "--page", "machine-plan"])), Some("machine-plan".into()));
        assert_eq!(page_from_args(&args(&["wintyx.exe"])), None);
        assert_eq!(page_from_args(&args(&["wintyx.exe", "--page"])), None);
        assert_eq!(page_from_args(&args(&["wintyx.exe", "--page", "../x"])), None);
    }
}
