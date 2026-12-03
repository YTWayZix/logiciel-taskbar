//! Tout ce qui parle au système. Une seule interface, deux implémentations :
//! `windows.rs` (la vraie) et `other.rs` (bouchons, pour compiler et développer
//! l'interface hors Windows).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartApp {
    pub name: String,
    pub app_id: String,
}

/// Entrée de la liste de raccourcis (clic droit sur le bouton épinglé d'un groupe).
#[derive(Debug, Clone)]
pub struct JumpTask {
    pub title: String,
    pub args: String,
    pub icon: std::path::PathBuf,
    pub icon_index: i32,
}

/// Rectangle d'écran en pixels physiques.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// Identifiant d'application de Tiroir lui-même (fenêtre de gestion).
pub const APP_AUMID: &str = "CenterCloud.Tiroir";

/// Identifiant propre au raccourci d'un groupe. Sans lui, Windows rangerait tous les
/// groupes épinglés derrière un seul bouton de la barre des tâches.
pub fn group_aumid(group_id: &str) -> String {
    format!("{APP_AUMID}.{group_id}")
}

/// Lit la sortie JSON de `Get-StartApps | Select Name, AppID | ConvertTo-Json`.
/// PowerShell rend un objet seul s'il n'y a qu'une application, un tableau sinon.
/// Résultat trié par nom, sans doublon d'AppID ni entrée vide.
pub fn parse_start_apps(json: &str) -> Result<Vec<StartApp>, String> {
    #[derive(serde::Deserialize)]
    struct Raw {
        #[serde(rename = "Name", default)]
        name: Option<String>,
        #[serde(rename = "AppID", default)]
        app_id: Option<String>,
    }
    let json = json.trim();
    if json.is_empty() {
        return Ok(Vec::new());
    }
    let raws: Vec<Raw> = if json.starts_with('[') {
        serde_json::from_str(json)
    } else {
        serde_json::from_str::<Raw>(json).map(|r| vec![r])
    }
    .map_err(|e| format!("Liste des applications illisible : {e}"))?;

    let mut seen = std::collections::HashSet::new();
    let mut apps: Vec<StartApp> = raws
        .into_iter()
        .filter_map(|r| {
            let name = r.name?.trim().to_string();
            let app_id = r.app_id?.trim().to_string();
            (!name.is_empty() && !app_id.is_empty()).then_some(StartApp { name, app_id })
        })
        .filter(|a| seen.insert(a.app_id.clone()))
        .collect();
    apps.sort_by_key(|a| a.name.to_lowercase());
    Ok(apps)
}

/// Remplace les `%VARIABLE%` par leur valeur (les emplacements d'icône des raccourcis en
/// contiennent souvent : `%SystemRoot%\System32\shell32.dll`). Variable inconnue : laissée
/// telle quelle.
pub fn expand_env(s: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match lookup(name) {
                    Some(v) => out.push_str(&v),
                    None => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            Some(_) => {
                // `%%` : littéral, on garde les deux et on avance après.
                out.push_str("%%");
                rest = &after[1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

/// Icône déclarée dans un fichier `.url` (section `[InternetShortcut]`) : chemin et index.
/// Steam, Epic et les jeux installés par lanceur passent tous par là.
pub fn parse_url_icon(text: &str) -> Option<(String, i32)> {
    let mut file = None;
    let mut index = 0;
    for line in text.lines() {
        if let Some((key, value)) = line.trim().split_once('=') {
            match key.trim().to_ascii_lowercase().as_str() {
                "iconfile" => file = Some(value.trim().trim_matches('"').to_string()),
                "iconindex" => index = value.trim().parse().unwrap_or(0),
                _ => {}
            }
        }
    }
    file.filter(|f| !f.is_empty()).map(|f| (f, index))
}

/// Les applications classiques du menu Démarrer ont un AppID de la forme
/// `{GUID-de-dossier-connu}\chemin\relatif.exe` (ex. `{F38BF404-…}\Roblox\…` pour
/// `%LOCALAPPDATA%`). Rend le GUID (sans accolades) et le chemin relatif.
pub fn split_known_folder(app_id: &str) -> Option<(&str, &str)> {
    let rest = app_id.strip_prefix('{')?;
    let (guid, tail) = rest.split_once('}')?;
    let tail = tail.strip_prefix('\\')?;
    (guid.len() == 36 && !tail.is_empty()).then_some((guid, tail))
}

/// Vrai pour un chemin absolu Windows (`C:\…` ou `\\serveur\…`).
pub fn looks_like_path(s: &str) -> bool {
    let b = s.as_bytes();
    (b.len() > 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/'))
        || s.starts_with("\\\\")
}

/// Emplacement d'icône `chemin,index` (registre, `DefaultIcon`) → chemin et index.
pub fn split_icon_location(s: &str) -> (String, i32) {
    let s = s.trim().trim_matches('"');
    if let Some((path, idx)) = s.rsplit_once(',')
        && let Ok(i) = idx.trim().parse()
    {
        return (path.trim().trim_matches('"').to_string(), i);
    }
    (s.to_string(), 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_expansion() {
        let lookup = |n: &str| {
            n.eq_ignore_ascii_case("SystemRoot")
                .then(|| r"C:\Windows".to_string())
        };
        assert_eq!(
            expand_env(r"%SystemRoot%\System32\shell32.dll", lookup),
            r"C:\Windows\System32\shell32.dll"
        );
        assert_eq!(expand_env(r"%INCONNU%\x", lookup), r"%INCONNU%\x");
        assert_eq!(expand_env("100%", lookup), "100%");
        assert_eq!(expand_env("a %% b", lookup), "a %% b");
        assert_eq!(expand_env("sans variable", lookup), "sans variable");
    }

    #[test]
    fn url_icon() {
        let steam = "[{000214A0-0000-0000-C000-000000000046}]\r\nProp3=19,0\r\n[InternetShortcut]\r\n\
                     IDList=\r\nIconIndex=0\r\nURL=steam://rungameid/570\r\n\
                     IconFile=C:\\Program Files (x86)\\Steam\\steam\\games\\abc.ico\r\n";
        assert_eq!(
            parse_url_icon(steam),
            Some((
                r"C:\Program Files (x86)\Steam\steam\games\abc.ico".into(),
                0
            ))
        );
        assert_eq!(parse_url_icon("[InternetShortcut]\nURL=https://x"), None);
        assert_eq!(
            parse_url_icon("IconFile=\"C:\\a.exe\"\nIconIndex=-3"),
            Some((r"C:\a.exe".into(), -3))
        );
    }

    #[test]
    fn known_folder_app_ids() {
        assert_eq!(
            split_known_folder(r"{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}\FiveM\FiveM.exe"),
            Some(("F1B32785-6FBA-4FCF-9D55-7B8E7F157091", r"FiveM\FiveM.exe"))
        );
        assert_eq!(
            split_known_folder("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"),
            None
        );
        assert_eq!(split_known_folder("{court}\\x"), None);
        assert!(looks_like_path(r"C:\Users\x\Roblox.exe"));
        assert!(looks_like_path(r"\\nas\jeux\a.exe"));
        assert!(!looks_like_path("com.roblox.player"));
    }

    #[test]
    fn icon_locations() {
        assert_eq!(
            split_icon_location(r#""C:\a b\x.exe",-101"#),
            (r"C:\a b\x.exe".into(), -101)
        );
        assert_eq!(split_icon_location(r"C:\x.exe,2"), (r"C:\x.exe".into(), 2));
        assert_eq!(split_icon_location(r"C:\x.ico"), (r"C:\x.ico".into(), 0));
    }

    #[test]
    fn parses_array_object_and_empty() {
        let many = r#"[{"Name":"Paint","AppID":"Microsoft.Paint_8wekyb3d8bbwe!App"},
            {"Name":"calculatrice","AppID":"Calc!App"},
            {"Name":"","AppID":"x"},{"Name":"Doublon","AppID":"Calc!App"},{"Name":"Sans id"}]"#;
        let apps = parse_start_apps(many).unwrap();
        let names: Vec<_> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["calculatrice", "Paint"]);

        let one = parse_start_apps(r#"{"Name":"Edge","AppID":"MSEdge"}"#).unwrap();
        assert_eq!(
            one,
            vec![StartApp {
                name: "Edge".into(),
                app_id: "MSEdge".into()
            }]
        );

        assert!(parse_start_apps("  ").unwrap().is_empty());
        assert!(parse_start_apps("pas du json").is_err());
    }

    #[test]
    fn group_aumid_is_distinct_per_group() {
        assert_ne!(group_aumid("a"), group_aumid("b"));
        assert!(group_aumid("a").starts_with(APP_AUMID));
    }
}

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use self::windows::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use self::other::*;
