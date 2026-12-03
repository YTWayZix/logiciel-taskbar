//! État partagé : magasin en mémoire, chemins, cache d'icônes, icône et raccourci des groupes.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

use base64::Engine;
use serde::Serialize;

use crate::model::{AppEntry, Group, GroupIcon, Settings, Store, Target};
use crate::{cli, grid_icon, platform, store};

pub const ICON_SIZE: u32 = 64;

pub struct Paths {
    pub store_file: PathBuf,
    pub icons: PathBuf,
    pub group_icons: PathBuf,
    pub shortcuts: PathBuf,
    pub log: PathBuf,
}

impl Paths {
    pub fn new(data: &Path) -> Self {
        Self {
            store_file: data.join(store::STORE_FILE),
            icons: data.join("icons"),
            group_icons: data.join("group-icons"),
            shortcuts: data.join("Raccourcis"),
            log: data.join("tiroir.log"),
        }
    }

    pub fn app_icon(&self, entry_id: &str) -> PathBuf {
        self.icons.join(format!("{entry_id}.png"))
    }

    pub fn group_ico(&self, group_id: &str) -> PathBuf {
        self.group_icons.join(format!("{group_id}.ico"))
    }

    pub fn group_png(&self, group_id: &str) -> PathBuf {
        self.group_icons.join(format!("{group_id}.png"))
    }

    pub fn shortcut(&self, group_name: &str) -> PathBuf {
        self.shortcuts
            .join(format!("{}.lnk", safe_file_name(group_name)))
    }
}

pub struct Popup {
    /// Groupe affiché (ou en cours d'affichage) dans la popup.
    pub group_id: Option<String>,
    /// Dernier masquage par perte de focus : sert à reconnaître un second clic sur le
    /// bouton épinglé, qui doit FERMER la popup et non la rouvrir.
    pub hidden_at: Option<(String, Instant)>,
}

pub struct AppState {
    pub store: Mutex<Store>,
    pub paths: Paths,
    pub exe: PathBuf,
    pub accent: Option<String>,
    pub vibrancy: Mutex<bool>,
    pub popup: Mutex<Popup>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StateDto {
    pub groups: Vec<Group>,
    pub settings: Settings,
    pub icons: HashMap<String, String>,
    pub group_icons: HashMap<String, String>,
    pub accent: Option<String>,
    pub windows: bool,
    pub vibrancy: bool,
    pub warning: Option<String>,
    pub version: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedApp {
    pub entry: AppEntry,
    pub icon: Option<String>,
}

impl AppState {
    pub fn load(data: &Path, exe: PathBuf) -> Self {
        let paths = Paths::new(data);
        let store = store::load(&paths.store_file).unwrap_or_default();
        Self {
            store: Mutex::new(store),
            paths,
            exe,
            accent: platform::accent_color(),
            vibrancy: Mutex::new(false),
            popup: Mutex::new(Popup {
                group_id: None,
                hidden_at: None,
            }),
        }
    }

    pub fn snapshot(&self) -> Store {
        self.store.lock().unwrap().clone()
    }

    pub fn persist(&self, s: &Store) -> Result<(), String> {
        store::save(&self.paths.store_file, s)?;
        *self.store.lock().unwrap() = s.clone();
        Ok(())
    }

    pub fn dto(&self, warning: Option<String>) -> StateDto {
        let s = self.snapshot();
        let mut icons = HashMap::new();
        let mut group_icons = HashMap::new();
        for g in &s.groups {
            for a in &g.apps {
                if let Some(url) = data_url(&self.entry_icon(a)) {
                    icons.insert(a.id.clone(), url);
                }
            }
            if let Some(url) = data_url(&self.paths.group_png(&g.id)) {
                group_icons.insert(g.id.clone(), url);
            }
        }
        StateDto {
            groups: s.groups,
            settings: s.settings,
            icons,
            group_icons,
            accent: self.accent.clone(),
            windows: cfg!(windows),
            vibrancy: *self.vibrancy.lock().unwrap(),
            warning,
            version: crate::update::CURRENT,
        }
    }

    /// Construit une entrée pour une cible et met son icône en cache.
    pub fn resolve(&self, name: Option<String>, target: Target) -> ResolvedApp {
        let entry = AppEntry {
            id: crate::model::new_id(),
            name: name.unwrap_or_else(|| crate::model::fallback_name(&target)),
            target,
            args: String::new(),
            admin: false,
            work_dir: String::new(),
            launches: 0,
        };
        self.cache_icon(&entry);
        let icon = data_url(&self.entry_icon(&entry));
        ResolvedApp { entry, icon }
    }

    /// Extrait l'icône d'une entrée si elle manque. Rend `false` si elle reste introuvable :
    /// l'app reste lançable, l'interface affiche son initiale, et le détail de chaque
    /// tentative part dans `tiroir.log` (sans lui, impossible de savoir pourquoi une icône
    /// manque chez un utilisateur).
    pub fn cache_icon(&self, entry: &AppEntry) -> bool {
        // Un sous-groupe affiche l'icône composée de ce groupe, toujours à jour.
        if matches!(entry.target, Target::Group { .. }) {
            return self.entry_icon(entry).exists();
        }
        let path = self.paths.app_icon(&entry.id);
        if path.exists() {
            return true;
        }
        let result = platform::extract_icon(&entry.target, ICON_SIZE)
            .and_then(|img| grid_icon::to_png(&img))
            .and_then(|png| store::write_atomic(&path, &png));
        match result {
            Ok(()) => true,
            Err(e) => {
                self.log(&format!("{} : {e}", entry.name));
                false
            }
        }
    }

    /// Fichier de l'icône d'une entrée : cache propre, ou icône du groupe pour un sous-groupe.
    pub fn entry_icon(&self, entry: &AppEntry) -> PathBuf {
        match &entry.target {
            Target::Group { group_id } => self.paths.group_png(group_id),
            _ => self.paths.app_icon(&entry.id),
        }
    }

    /// Réextrait les icônes d'un groupe (après une mise à jour d'app, ou si une icône
    /// manquait). Rend les noms des apps toujours sans icône.
    pub fn refresh_icons(&self, group: &Group) -> Result<Vec<String>, String> {
        for app in &group.apps {
            let _ = fs::remove_file(self.paths.app_icon(&app.id));
        }
        let missing: Vec<String> = group
            .apps
            .iter()
            .filter(|a| !self.cache_icon(a))
            .map(|a| a.name.clone())
            .collect();
        self.sync_group_files(group, None)?;
        Ok(missing)
    }

    /// Ajoute une ligne au journal (voir [`append_log`]).
    pub fn log(&self, line: &str) {
        append_log(&self.paths.log, line);
    }

    pub fn log_path(&self) -> PathBuf {
        self.paths.log.clone()
    }

    /// Recompose l'icône du groupe et réécrit son raccourci. `previous_name` : nom avant
    /// modification, pour effacer l'ancien raccourci après un renommage.
    pub fn sync_group_files(
        &self,
        group: &Group,
        previous_name: Option<&str>,
    ) -> Result<(), String> {
        for app in &group.apps {
            self.cache_icon(app);
        }
        let image = self.group_image(group);
        let ico_path = self.paths.group_ico(&group.id);
        match &image {
            Some(img) => {
                store::write_atomic(&ico_path, &grid_icon::to_ico(img)?)?;
                store::write_atomic(&self.paths.group_png(&group.id), &grid_icon::to_png(img)?)?;
            }
            None => {
                let _ = fs::remove_file(self.paths.group_png(&group.id));
            }
        }
        if let Some(old) = previous_name
            && safe_file_name(old) != safe_file_name(&group.name)
        {
            let _ = fs::remove_file(self.paths.shortcut(old));
        }
        // Sans icône composée, le raccourci prend celle de Tiroir.
        let icon = if image.is_some() {
            ico_path
        } else {
            self.exe.clone()
        };
        let aumid = platform::group_aumid(&group.id);
        platform::create_shortcut(
            &self.paths.shortcut(&group.name),
            &self.exe,
            &cli::open_args(&group.id),
            &icon,
            &aumid,
            &format!("Groupe Tiroir : {}", group.name),
        )?;
        // Clic droit sur le bouton épinglé. Un échec n'empêche pas le groupe de marcher.
        let tasks = [
            platform::JumpTask {
                title: "Tout lancer".into(),
                args: cli::launch_all_args(&group.id),
                icon: icon.clone(),
                icon_index: 0,
            },
            platform::JumpTask {
                title: "Modifier le groupe".into(),
                args: cli::edit_args(&group.id),
                icon: self.exe.clone(),
                icon_index: 0,
            },
        ];
        if let Err(e) = platform::set_jump_list(&aumid, &self.exe, &tasks) {
            self.log(&format!("{} : {e}", group.name));
        }
        Ok(())
    }

    /// Compte un lancement (tri « les plus utilisées »). Échec d'écriture : sans gravité.
    pub fn count_launch(&self, group_id: &str, app_ids: &[String]) {
        let mut s = self.snapshot();
        let Some(g) = s.groups.iter_mut().find(|g| g.id == group_id) else {
            return;
        };
        for a in g.apps.iter_mut().filter(|a| app_ids.contains(&a.id)) {
            a.launches = a.launches.saturating_add(1);
        }
        let _ = self.persist(&s);
    }

    fn group_image(&self, group: &Group) -> Option<image::RgbaImage> {
        let img = self.group_image_color(group)?;
        Some(if group.grayscale {
            grid_icon::grayscale(&img)
        } else {
            img
        })
    }

    fn group_image_color(&self, group: &Group) -> Option<image::RgbaImage> {
        let app_icons = |limit: usize| -> Vec<image::RgbaImage> {
            group
                .apps
                .iter()
                .filter_map(|a| grid_icon::load(&self.entry_icon(a)).ok())
                .take(limit)
                .collect()
        };
        match &group.icon {
            GroupIcon::Grid => grid_icon::compose(&app_icons(4)),
            GroupIcon::First => grid_icon::compose(&app_icons(1)),
            GroupIcon::Custom { path } => {
                let p = Path::new(path);
                let ext = p
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let custom = if matches!(ext.as_str(), "exe" | "dll" | "lnk") {
                    platform::extract_icon(&Target::Path { path: path.clone() }, 256).ok()
                } else {
                    grid_icon::load(p).ok()
                };
                custom
                    .and_then(|img| grid_icon::compose(&[img]))
                    .or_else(|| grid_icon::compose(&app_icons(4)))
            }
        }
    }

    pub fn remove_group_files(&self, group: &Group) {
        let _ = fs::remove_file(self.paths.shortcut(&group.name));
        let _ = fs::remove_file(self.paths.group_ico(&group.id));
        let _ = fs::remove_file(self.paths.group_png(&group.id));
        for app in &group.apps {
            let _ = fs::remove_file(self.paths.app_icon(&app.id));
        }
    }

    /// Efface les icônes d'entrées qui n'existent plus (apps retirées, ajouts abandonnés).
    pub fn prune_icons(&self) {
        let s = self.snapshot();
        let live: std::collections::HashSet<String> = s
            .groups
            .iter()
            .flat_map(|g| g.apps.iter().map(|a| format!("{}.png", a.id)))
            .collect();
        if let Ok(entries) = fs::read_dir(&self.paths.icons) {
            for e in entries.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if name.ends_with(".png") && !live.contains(&name) {
                    let _ = fs::remove_file(e.path());
                }
            }
        }
    }
}

fn data_url(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    Some(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Nom de fichier Windows valide tiré d'un nom de groupe.
pub fn safe_file_name(name: &str) -> String {
    const RESERVED: [&str; 22] = [
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let cleaned = cleaned.trim().trim_end_matches(['.', ' ']).to_string();
    if cleaned.is_empty() || RESERVED.contains(&cleaned.to_ascii_uppercase().as_str()) {
        format!("Groupe {cleaned}").trim().to_string()
    } else {
        cleaned
    }
}

/// Ajoute une ligne horodatée au journal. Au-delà de 256 Ko, l'ancien journal devient
/// `tiroir.log.old` : le fichier ne grossit pas sans fin.
pub fn append_log(log: &Path, line: &str) {
    use std::io::Write;
    if fs::metadata(log)
        .map(|m| m.len() > 256 * 1024)
        .unwrap_or(false)
    {
        let _ = fs::rename(log, log.with_extension("log.old"));
    }
    if let Some(dir) = log.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(log) {
        let _ = writeln!(f, "[{ts}] {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safe_names() {
        assert_eq!(safe_file_name("Dev / Outils"), "Dev _ Outils");
        assert_eq!(safe_file_name("Jeux..."), "Jeux");
        assert_eq!(safe_file_name("con"), "Groupe con");
        assert_eq!(safe_file_name("  "), "Groupe");
        assert_eq!(safe_file_name("Créa: 2D?"), "Créa_ 2D_");
    }

    #[test]
    fn sync_writes_shortcut_and_cleans_old_name() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::load(dir.path(), PathBuf::from("tiroir.exe"));
        let mut g = Group::new("Dev");
        // Hors Windows, create_shortcut est un bouchon : on vérifie l'icône composée.
        let img = image::RgbaImage::from_pixel(64, 64, image::Rgba([1, 2, 3, 255]));
        let entry = state
            .resolve(
                Some("A".into()),
                Target::Path {
                    path: "a.exe".into(),
                },
            )
            .entry;
        store::write_atomic(
            &state.paths.app_icon(&entry.id),
            &grid_icon::to_png(&img).unwrap(),
        )
        .unwrap();
        g.apps.push(entry);
        state.sync_group_files(&g, None).unwrap();
        assert!(state.paths.group_ico(&g.id).exists());
        assert!(state.paths.group_png(&g.id).exists());

        fs::create_dir_all(&state.paths.shortcuts).unwrap();
        fs::write(state.paths.shortcut("Dev"), b"x").unwrap();
        let mut renamed = g.clone();
        renamed.name = "Code".into();
        state.sync_group_files(&renamed, Some("Dev")).unwrap();
        assert!(!state.paths.shortcut("Dev").exists());
    }

    #[test]
    fn missing_icon_is_logged_and_reported() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::load(dir.path(), PathBuf::from("tiroir.exe"));
        let mut g = Group::new("g");
        let entry = state
            .resolve(
                Some("Fantôme".into()),
                Target::Path {
                    path: r"C:\nexiste\pas.exe".into(),
                },
            )
            .entry;
        g.apps.push(entry);
        assert_eq!(
            state.refresh_icons(&g).unwrap(),
            vec!["Fantôme".to_string()]
        );
        let log = fs::read_to_string(&state.paths.log).unwrap();
        assert!(log.contains("Fantôme"), "{log}");
    }

    #[test]
    fn prune_removes_orphan_icons_only() {
        let dir = tempfile::tempdir().unwrap();
        let state = AppState::load(dir.path(), PathBuf::from("tiroir.exe"));
        let mut s = Store::default();
        let mut g = Group::new("g");
        let kept = state
            .resolve(
                None,
                Target::Path {
                    path: "a.exe".into(),
                },
            )
            .entry;
        g.apps.push(kept.clone());
        s.groups.push(g);
        state.persist(&s).unwrap();
        fs::create_dir_all(&state.paths.icons).unwrap();
        fs::write(state.paths.app_icon(&kept.id), b"png").unwrap();
        fs::write(state.paths.app_icon("orphelin"), b"png").unwrap();
        state.prune_icons();
        assert!(state.paths.app_icon(&kept.id).exists());
        assert!(!state.paths.app_icon("orphelin").exists());
    }
}
