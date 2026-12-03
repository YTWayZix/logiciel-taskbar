//! Mises à jour : la dernière version publiée sur GitHub est comparée à celle qui tourne.
//! Une version installée télécharge l'installateur, vérifie son empreinte SHA-256 contre
//! `SHA256SUMS.txt` (publié par la CI dans la même version), le lance et se ferme. La
//! version portable ouvre la page de téléchargement : elle n'a rien à mettre à jour sur
//! place.
//!
//! Seule une version PUBLIÉE est proposée : les brouillons créés par la CI à chaque tag
//! ne sont vus de personne tant qu'on ne les publie pas.

use serde::Serialize;

use crate::model::Target;
use crate::platform;

pub const REPO: &str = "YTWayZix/logiciel-taskbar";
pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
const SUMS: &str = "SHA256SUMS.txt";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub page: String,
    pub setup_url: Option<String>,
    pub sums_url: Option<String>,
    /// Vrai pour une version installée (désinstalleur présent à côté de l'exécutable).
    pub can_install: bool,
}

/// `v1.2.3`, `1.2`, `1.2.3-beta` → (1, 2, 3). Les parties absentes valent 0.
pub fn parse_version(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().trim_start_matches(['v', 'V']);
    let core = core.split(['-', '+']).next()?;
    let mut parts = core.split('.').map(|p| p.parse::<u64>());
    let major = parts.next()?.ok()?;
    let minor = parts.next().unwrap_or(Ok(0)).ok()?;
    let patch = parts.next().unwrap_or(Ok(0)).ok()?;
    Some((major, minor, patch))
}

pub fn is_newer(current: &str, candidate: &str) -> bool {
    match (parse_version(current), parse_version(candidate)) {
        (Some(c), Some(n)) => n > c,
        _ => false,
    }
}

/// Réponse de `releases/latest`. `None` pour un brouillon ou une préversion.
pub fn parse_release(json: &str, can_install: bool) -> Result<Option<UpdateInfo>, String> {
    let v: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("Réponse de GitHub illisible : {e}"))?;
    if v["draft"].as_bool() == Some(true) || v["prerelease"].as_bool() == Some(true) {
        return Ok(None);
    }
    let tag = v["tag_name"].as_str().ok_or("Version sans numéro.")?;
    let mut setup_url = None;
    let mut sums_url = None;
    for asset in v["assets"].as_array().into_iter().flatten() {
        let name = asset["name"].as_str().unwrap_or_default();
        let url = asset["browser_download_url"].as_str().map(str::to_string);
        if name.to_ascii_lowercase().ends_with("-setup.exe") {
            setup_url = url;
        } else if name.eq_ignore_ascii_case(SUMS) {
            sums_url = url;
        }
    }
    Ok(Some(UpdateInfo {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        notes: v["body"].as_str().unwrap_or_default().trim().to_string(),
        page: v["html_url"]
            .as_str()
            .map(str::to_string)
            .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/latest")),
        setup_url,
        sums_url,
        can_install,
    }))
}

/// Empreinte attendue d'un fichier dans un `SHA256SUMS.txt` (`<hex>  <nom>` ou
/// `<hex> *<nom>`), en minuscules.
pub fn expected_hash(sums: &str, file: &str) -> Option<String> {
    sums.lines().find_map(|line| {
        let (hash, name) = line.trim().split_once(char::is_whitespace)?;
        let name = name.trim().trim_start_matches('*');
        (name.eq_ignore_ascii_case(file)
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit()))
        .then(|| hash.to_ascii_lowercase())
    })
}

fn installed() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("uninstall.exe").exists()))
        .unwrap_or(false)
}

/// Une version plus récente que celle qui tourne, ou `None`.
pub fn check() -> Result<Option<UpdateInfo>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let json = match platform::http_get(&url) {
        Ok(j) => j,
        // Aucune version publiée : rien à proposer, ce n'est pas une panne.
        Err(e) if e.contains("404") => return Ok(None),
        Err(e) => return Err(e),
    };
    Ok(parse_release(&json, installed())?.filter(|u| is_newer(CURRENT, &u.version)))
}

/// Version installée : télécharge, vérifie, lance l'installateur (l'appelant ferme
/// ensuite Tiroir). Version portable : ouvre la page de téléchargement. Rend `true` si
/// l'installateur a été lancé.
pub fn install(info: &UpdateInfo) -> Result<bool, String> {
    let (Some(setup), Some(sums), true) = (&info.setup_url, &info.sums_url, info.can_install)
    else {
        platform::launch(
            &Target::Url {
                url: info.page.clone(),
            },
            "",
            false,
            "",
        )?;
        return Ok(false);
    };
    let name = setup.rsplit('/').next().unwrap_or("Tiroir-setup.exe");
    let dir = std::env::temp_dir().join("tiroir-update");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Dossier temporaire : {e}"))?;
    let path = dir.join(name);
    let expected = expected_hash(&platform::http_get(sums)?, name)
        .ok_or("Empreinte de l'installateur absente de la version publiée.")?;
    platform::download(setup, &path)?;
    let actual = platform::file_sha256(&path)?.to_ascii_lowercase();
    if actual != expected {
        let _ = std::fs::remove_file(&path);
        return Err(
            "Le fichier téléchargé ne correspond pas à la version publiée : installation annulée."
                .into(),
        );
    }
    std::process::Command::new(&path)
        .current_dir(&dir)
        .spawn()
        .map_err(|e| format!("Lancement de l'installateur impossible : {e}"))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(parse_version("v1.2.3"), Some((1, 2, 3)));
        assert_eq!(parse_version("0.2"), Some((0, 2, 0)));
        assert_eq!(parse_version("1.0.0-beta.2"), Some((1, 0, 0)));
        assert_eq!(parse_version("pas une version"), None);
        assert!(is_newer("0.1.0", "v0.2.0"));
        assert!(
            is_newer("0.9.9", "0.10.0"),
            "comparaison numérique, pas alphabétique"
        );
        assert!(!is_newer("0.2.0", "0.2.0"));
        assert!(!is_newer("0.2.0", "0.1.9"));
        assert!(!is_newer("0.2.0", "n'importe quoi"));
    }

    #[test]
    fn reads_release() {
        let json = r#"{"tag_name":"v0.2.0","draft":false,"prerelease":false,
            "html_url":"https://github.com/x/y/releases/tag/v0.2.0","body":" Nouveautés \n",
            "assets":[
              {"name":"Tiroir-portable.exe","browser_download_url":"https://d/p.exe"},
              {"name":"Tiroir_0.2.0_x64-setup.exe","browser_download_url":"https://d/Tiroir_0.2.0_x64-setup.exe"},
              {"name":"SHA256SUMS.txt","browser_download_url":"https://d/SHA256SUMS.txt"}]}"#;
        let u = parse_release(json, true).unwrap().unwrap();
        assert_eq!(u.version, "0.2.0");
        assert_eq!(u.notes, "Nouveautés");
        assert_eq!(
            u.setup_url.as_deref(),
            Some("https://d/Tiroir_0.2.0_x64-setup.exe")
        );
        assert_eq!(u.sums_url.as_deref(), Some("https://d/SHA256SUMS.txt"));
        assert!(u.can_install);
        let draft = r#"{"tag_name":"v9.0.0","draft":true,"assets":[]}"#;
        assert_eq!(parse_release(draft, true).unwrap(), None);
        assert!(parse_release("<html>", true).is_err());
    }

    #[test]
    fn finds_hash() {
        let h = "A".repeat(64);
        let sums = format!(
            "{}  Tiroir-portable.exe\n{h} *Tiroir_0.2.0_x64-setup.exe\n",
            "b".repeat(64)
        );
        assert_eq!(
            expected_hash(&sums, "Tiroir_0.2.0_x64-setup.exe"),
            Some("a".repeat(64))
        );
        assert_eq!(
            expected_hash(&sums, "tiroir-portable.exe"),
            Some("b".repeat(64))
        );
        assert_eq!(expected_hash(&sums, "absent.exe"), None);
        assert_eq!(expected_hash("court  x.exe", "x.exe"), None);
    }
}
