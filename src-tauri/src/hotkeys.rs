//! Raccourci clavier global par groupe (ex. `Ctrl+Alt+1`) : ouvre la popup sans cliquer.

use std::str::FromStr;

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::model::Store;
use crate::popup;
use crate::state::AppState;

/// Notre écriture (`Ctrl+Alt+Win+K`) → celle du plugin (`ctrl+alt+super+K`).
pub fn parse(hotkey: &str) -> Option<Shortcut> {
    let text = hotkey
        .split('+')
        .map(|part| match part.trim() {
            p if p.eq_ignore_ascii_case("win") => "super",
            p => p,
        })
        .collect::<Vec<_>>()
        .join("+");
    if text.is_empty() {
        return None;
    }
    Shortcut::from_str(&text).ok()
}

/// Groupe dont le raccourci correspond à celui pressé.
pub fn group_for(store: &Store, pressed: &Shortcut) -> Option<String> {
    store
        .groups
        .iter()
        .find(|g| parse(&g.hotkey).is_some_and(|s| s == *pressed))
        .map(|g| g.id.clone())
}

pub fn on_shortcut(app: &AppHandle, shortcut: &Shortcut, event: ShortcutEvent) {
    if event.state != ShortcutState::Pressed {
        return;
    }
    let store = app.state::<AppState>().snapshot();
    if let Some(id) = group_for(&store, shortcut)
        && let Err(e) = popup::open(app, &id)
    {
        app.state::<AppState>()
            .log(&format!("Raccourci clavier : {e}"));
    }
}

/// Réenregistre tous les raccourcis. Rend une phrase si certains sont refusés (déjà pris
/// par une autre application, ou illisibles).
pub fn register_all(app: &AppHandle) -> Option<String> {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let store = app.state::<AppState>().snapshot();
    let mut refused = Vec::new();
    for g in store.groups.iter().filter(|g| !g.hotkey.trim().is_empty()) {
        let ok = parse(&g.hotkey).is_some_and(|s| gs.register(s).is_ok());
        if !ok {
            refused.push(format!("{} ({})", g.hotkey, g.name));
        }
    }
    (!refused.is_empty()).then(|| {
        format!(
            "Raccourci indisponible, déjà utilisé par une autre application : {}",
            refused.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Group;

    #[test]
    fn parses_our_notation() {
        assert!(parse("Ctrl+Alt+1").is_some());
        assert!(parse("Ctrl+Shift+K").is_some());
        assert!(parse("Win+Alt+F5").is_some());
        // Toutes les touches que l'interface sait capturer.
        for k in [
            "Ctrl+Numpad3",
            "Alt+Space",
            "Ctrl+PageUp",
            "Ctrl+Home",
            "Ctrl+Insert",
            "F24",
        ] {
            assert!(parse(k).is_some(), "{k}");
        }
        assert_eq!(parse("Ctrl+Alt+1"), parse("ctrl+alt+1"));
        assert!(parse("").is_none());
        assert!(parse("Ctrl+Pas une touche").is_none());
    }

    #[test]
    fn finds_group_by_shortcut() {
        let mut s = Store::default();
        let mut a = Group::new("a");
        a.hotkey = "Ctrl+Alt+1".into();
        let b = Group::new("b");
        s.groups = vec![b, a.clone()];
        assert_eq!(group_for(&s, &parse("Ctrl+Alt+1").unwrap()), Some(a.id));
        assert_eq!(group_for(&s, &parse("Ctrl+Alt+2").unwrap()), None);
    }
}
