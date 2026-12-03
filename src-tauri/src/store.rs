//! Lecture et écriture de `groups.json`, export et import.

use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::model::{Group, STORE_VERSION, Store};

pub const STORE_FILE: &str = "groups.json";
const EXPORT_FORMAT: &str = "tiroir";

/// Charge le magasin. Fichier absent → magasin vide. Fichier illisible → il est mis de
/// côté sous un autre nom, puis magasin vide : on ne l'écrase jamais sans trace.
pub fn load(path: &Path) -> Result<Store, String> {
    let raw = match fs::read_to_string(path) {
        Ok(raw) => raw,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Store::default()),
        Err(e) => return Err(format!("Lecture de {} impossible : {e}", path.display())),
    };
    match serde_json::from_str::<Store>(&raw) {
        Ok(store) => Ok(store),
        Err(_) => {
            let backup = path.with_extension(format!("json.bad-{}", now_secs()));
            fs::rename(path, &backup).map_err(|e| {
                format!(
                    "{} est illisible et n'a pas pu être mis de côté : {e}",
                    path.display()
                )
            })?;
            Ok(Store::default())
        }
    }
}

/// Écriture atomique : un fichier temporaire à côté, puis renommage. Une coupure en plein
/// enregistrement laisse l'ancien fichier intact.
pub fn save(path: &Path, store: &Store) -> Result<(), String> {
    let mut store = store.clone();
    store.version = STORE_VERSION;
    let json = serde_json::to_string_pretty(&store).map_err(|e| e.to_string())?;
    write_atomic(path, json.as_bytes())
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| format!("Création de {} impossible : {e}", dir.display()))?;
    }
    let tmp = tmp_path(path);
    let result = (|| {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)
    })();
    result.map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("Écriture de {} impossible : {e}", path.display())
    })
}

fn tmp_path(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Serialize, Deserialize)]
struct ExportFile {
    format: String,
    version: u32,
    groups: Vec<Group>,
}

pub fn export(path: &Path, groups: &[Group]) -> Result<(), String> {
    let file = ExportFile {
        format: EXPORT_FORMAT.into(),
        version: STORE_VERSION,
        groups: groups.to_vec(),
    };
    let json = serde_json::to_string_pretty(&file).map_err(|e| e.to_string())?;
    write_atomic(path, json.as_bytes())
}

/// Lit un export. Les groupes reçoivent de nouveaux identifiants : l'import AJOUTE, il ne
/// remplace jamais un groupe existant, même s'il vient de la même machine.
pub fn import(path: &Path) -> Result<Vec<Group>, String> {
    let raw = fs::read_to_string(path)
        .map_err(|e| format!("Lecture de {} impossible : {e}", path.display()))?;
    let file: ExportFile = serde_json::from_str(&raw)
        .map_err(|_| "Ce fichier n'est pas un export Tiroir valide.".to_string())?;
    if file.format != EXPORT_FORMAT {
        return Err("Ce fichier n'est pas un export Tiroir valide.".into());
    }
    file.groups
        .into_iter()
        .map(|g| g.normalized().map(|g| g.duplicated("")))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Group;

    #[test]
    fn missing_file_gives_empty_store() {
        let dir = tempfile::tempdir().unwrap();
        let s = load(&dir.path().join(STORE_FILE)).unwrap();
        assert!(s.groups.is_empty());
    }

    #[test]
    fn save_then_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join(STORE_FILE);
        let mut s = Store::default();
        s.groups.push(Group::new("Dev"));
        save(&path, &s).unwrap();
        assert_eq!(load(&path).unwrap(), s);
        assert!(!tmp_path(&path).exists());
    }

    #[test]
    fn corrupt_file_is_set_aside_not_lost() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(STORE_FILE);
        fs::write(&path, "{ pas du json").unwrap();
        let s = load(&path).unwrap();
        assert!(s.groups.is_empty());
        let kept: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| {
                e.file_name()
                    .to_string_lossy()
                    .starts_with("groups.json.bad-")
            })
            .collect();
        assert_eq!(kept.len(), 1);
        assert_eq!(fs::read_to_string(kept[0].path()).unwrap(), "{ pas du json");
    }

    #[test]
    fn import_appends_with_new_ids() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("export.tiroir.json");
        let g = Group::new("Jeux");
        export(&path, std::slice::from_ref(&g)).unwrap();
        let imported = import(&path).unwrap();
        assert_eq!(imported.len(), 1);
        assert_eq!(imported[0].name, "Jeux");
        assert_ne!(imported[0].id, g.id);
    }

    #[test]
    fn import_rejects_foreign_json() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        fs::write(&path, r#"{"format":"autre","version":1,"groups":[]}"#).unwrap();
        assert!(import(&path).is_err());
        fs::write(&path, r#"[1,2,3]"#).unwrap();
        assert!(import(&path).is_err());
    }
}
