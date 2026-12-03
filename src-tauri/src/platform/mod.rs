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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_array_object_and_empty() {
        let many = r#"[{"Name":"Paint","AppID":"Microsoft.Paint_8wekyb3d8bbwe!App"},
            {"Name":"calculatrice","AppID":"Calc!App"},
            {"Name":"","AppID":"x"},{"Name":"Doublon","AppID":"Calc!App"},{"Name":"Sans id"}]"#;
        let apps = parse_start_apps(many).unwrap();
        let names: Vec<_> = apps.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["calculatrice", "Paint"]);

        let one = parse_start_apps(r#"{"Name":"Edge","AppID":"MSEdge"}"#).unwrap();
        assert_eq!(one, vec![StartApp { name: "Edge".into(), app_id: "MSEdge".into() }]);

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
