//! Données de Tiroir : groupes, applications, réglages.
//!
//! Tout ce module est pur (aucun accès disque ni système) : il se teste partout.

use serde::{Deserialize, Serialize};

pub const STORE_VERSION: u32 = 1;
pub const MIN_COLUMNS: u8 = 1;
pub const MAX_COLUMNS: u8 = 8;
pub const DEFAULT_COLUMNS: u8 = 4;
pub const MAX_NAME_LEN: usize = 60;

pub fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Store {
    pub version: u32,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub settings: Settings,
}

impl Default for Store {
    fn default() -> Self {
        Self {
            version: STORE_VERSION,
            groups: Vec::new(),
            settings: Settings::default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default)]
    pub theme: Theme,
    #[serde(default = "yes")]
    pub close_after_launch: bool,
    /// Cherche une nouvelle version à l'ouverture de la fenêtre de gestion.
    #[serde(default = "yes")]
    pub check_updates: bool,
    /// Guide pas à pas déjà vu : il ne s'ouvre plus tout seul.
    #[serde(default)]
    pub tour_done: bool,
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: Theme::System,
            close_after_launch: true,
            check_updates: true,
            tour_done: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub apps: Vec<AppEntry>,
    #[serde(default = "default_columns")]
    pub columns: u8,
    #[serde(default)]
    pub header: HeaderPosition,
    #[serde(default = "yes")]
    pub labels: bool,
    #[serde(default)]
    pub icon: GroupIcon,
    #[serde(default)]
    pub layout: Layout,
    #[serde(default)]
    pub sort: SortOrder,
    /// Icône de la barre des tâches en niveaux de gris.
    #[serde(default)]
    pub grayscale: bool,
    /// Raccourci clavier global (`Ctrl+Alt+1`), vide si aucun.
    #[serde(default)]
    pub hotkey: String,
    /// « Tout lancer » dispose ensuite les fenêtres apparues (mode session).
    #[serde(default)]
    pub arrange: Arrange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Arrange {
    /// Les fenêtres s'ouvrent où elles veulent.
    #[default]
    Off,
    /// Colonnes de même largeur, toute la hauteur de l'écran.
    Columns,
    /// Grille la plus carrée possible.
    Grid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Layout {
    /// Icônes en grille, nom dessous.
    #[default]
    Grid,
    /// Lignes : icône à gauche, nom à droite (comme les paramètres rapides de Windows).
    List,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SortOrder {
    /// Ordre choisi par glisser-déposer.
    #[default]
    Manual,
    /// Les plus lancées d'abord (compteur `launches`), à égalité l'ordre manuel.
    Usage,
}

fn default_columns() -> u8 {
    DEFAULT_COLUMNS
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum HeaderPosition {
    #[default]
    Top,
    Bottom,
    Hidden,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum GroupIcon {
    /// Icône composée à partir des quatre premières applications.
    #[default]
    Grid,
    /// Icône de la première application.
    First,
    /// Fichier choisi par l'utilisateur (.ico, .png, .exe).
    Custom { path: String },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub target: Target,
    #[serde(default)]
    pub args: String,
    #[serde(default)]
    pub admin: bool,
    /// Dossier de travail. Vide : celui de l'exécutable.
    #[serde(default)]
    pub work_dir: String,
    /// Nombre de lancements depuis Tiroir (tri « les plus utilisées »).
    #[serde(default)]
    pub launches: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum Target {
    /// Un fichier : .exe, .lnk, .url, document…
    Path { path: String },
    /// Une application du dossier « Applications » de Windows (UWP comprises).
    AppsFolder { app_id: String },
    /// Un site web, ouvert dans le navigateur par défaut.
    Url { url: String },
    /// Un autre groupe (sous-groupe) : un clic ouvre sa popup à la place.
    Group { group_id: String },
}

impl Target {
    /// Ce que l'on passe à ShellExecute.
    pub fn shell_target(&self) -> String {
        match self {
            Target::Path { path } => path.clone(),
            Target::AppsFolder { app_id } => format!("shell:AppsFolder\\{app_id}"),
            Target::Url { url } => url.clone(),
            Target::Group { group_id } => format!("tiroir:{group_id}"),
        }
    }
}

impl Group {
    pub fn new(name: &str) -> Self {
        Self {
            id: new_id(),
            name: name.to_string(),
            apps: Vec::new(),
            columns: DEFAULT_COLUMNS,
            header: HeaderPosition::Top,
            labels: true,
            icon: GroupIcon::Grid,
            layout: Layout::Grid,
            sort: SortOrder::Manual,
            grayscale: false,
            hotkey: String::new(),
            arrange: Arrange::Off,
        }
    }

    /// Applications dans l'ordre d'affichage de la popup.
    pub fn display_order(&self) -> Vec<&AppEntry> {
        let mut apps: Vec<&AppEntry> = self.apps.iter().collect();
        if self.sort == SortOrder::Usage {
            // Tri stable : à égalité de lancements, l'ordre manuel est conservé.
            apps.sort_by_key(|a| std::cmp::Reverse(a.launches));
        }
        apps
    }

    /// Ramène un groupe reçu de l'interface dans des bornes sûres.
    pub fn normalized(mut self) -> Result<Self, String> {
        let name = self.name.trim();
        if name.is_empty() {
            return Err("Le groupe doit avoir un nom.".into());
        }
        self.name = name.chars().take(MAX_NAME_LEN).collect();
        self.columns = self.columns.clamp(MIN_COLUMNS, MAX_COLUMNS);
        self.hotkey = self.hotkey.trim().to_string();
        for app in &mut self.apps {
            app.name = app.name.trim().chars().take(MAX_NAME_LEN).collect();
            if app.name.is_empty() {
                app.name = fallback_name(&app.target);
            }
        }
        Ok(self)
    }

    /// Copie avec de nouveaux identifiants, pour « Dupliquer » et l'import.
    pub fn duplicated(&self, suffix: &str) -> Self {
        let mut copy = self.clone();
        copy.id = new_id();
        if !suffix.is_empty() {
            copy.name = format!("{} {suffix}", self.name)
                .chars()
                .take(MAX_NAME_LEN)
                .collect();
        }
        for app in &mut copy.apps {
            app.id = new_id();
        }
        copy
    }

    pub fn app(&self, app_id: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|a| a.id == app_id)
    }
}

impl Store {
    pub fn group(&self, id: &str) -> Option<&Group> {
        self.groups.iter().find(|g| g.id == id)
    }

    /// Retire de tous les groupes les entrées qui pointent vers le groupe `id` (supprimé).
    /// Rend les groupes modifiés, pour réécrire leur icône.
    pub fn drop_subgroup_refs(&mut self, id: &str) -> Vec<Group> {
        let mut changed = Vec::new();
        for g in &mut self.groups {
            let before = g.apps.len();
            g.apps
                .retain(|a| !matches!(&a.target, Target::Group { group_id } if group_id == id));
            if g.apps.len() != before {
                changed.push(g.clone());
            }
        }
        changed
    }

    /// Remplace le groupe de même id, ou l'ajoute en fin de liste.
    pub fn upsert(&mut self, group: Group) {
        match self.groups.iter_mut().find(|g| g.id == group.id) {
            Some(slot) => *slot = group,
            None => self.groups.push(group),
        }
    }

    pub fn remove(&mut self, id: &str) -> Option<Group> {
        let index = self.groups.iter().position(|g| g.id == id)?;
        Some(self.groups.remove(index))
    }

    /// Réordonne selon `ids`. Les groupes absents de la liste gardent leur ordre, à la fin :
    /// un ordre partiel venu de l'interface ne doit jamais faire disparaître un groupe.
    pub fn reorder(&mut self, ids: &[String]) {
        let mut ordered = Vec::with_capacity(self.groups.len());
        for id in ids {
            if let Some(i) = self.groups.iter().position(|g| &g.id == id) {
                ordered.push(self.groups.remove(i));
            }
        }
        ordered.append(&mut self.groups);
        self.groups = ordered;
    }
}

/// Nom lisible tiré d'une cible : « C:\…\Code.exe » → « Code ».
pub fn fallback_name(target: &Target) -> String {
    match target {
        Target::Path { path } => {
            let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
            let stem = match file.rfind('.') {
                Some(0) | None => file,
                Some(i) => &file[..i],
            };
            if stem.is_empty() {
                "Application".into()
            } else {
                stem.to_string()
            }
        }
        Target::Group { .. } => "Groupe".into(),
        Target::Url { url } => {
            // « https://www.example.com/x » → « example.com »
            let host = url
                .split("://")
                .nth(1)
                .unwrap_or(url)
                .split(['/', '?', '#'])
                .next()
                .unwrap_or(url);
            let host = host.strip_prefix("www.").unwrap_or(host);
            if host.is_empty() {
                "Site web".into()
            } else {
                host.to_string()
            }
        }
        Target::AppsFolder { app_id } => {
            // « Microsoft.WindowsCalculator_8wekyb3d8bbwe!App » → « WindowsCalculator »
            let family = app_id.split('!').next().unwrap_or(app_id);
            let package = family.split('_').next().unwrap_or(family);
            package.rsplit('.').next().unwrap_or(package).to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(path: &str) -> AppEntry {
        AppEntry {
            id: new_id(),
            name: String::new(),
            target: Target::Path { path: path.into() },
            args: String::new(),
            admin: false,
            work_dir: String::new(),
            launches: 0,
        }
    }

    #[test]
    fn fallback_name_strips_folder_and_extension() {
        assert_eq!(
            fallback_name(&Target::Path {
                path: r"C:\Apps\Code.exe".into()
            }),
            "Code"
        );
        assert_eq!(
            fallback_name(&Target::Path {
                path: "/opt/my.app.lnk".into()
            }),
            "my.app"
        );
        assert_eq!(
            fallback_name(&Target::Path {
                path: r"C:\.hidden".into()
            }),
            ".hidden"
        );
        assert_eq!(
            fallback_name(&Target::AppsFolder {
                app_id: "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into()
            }),
            "WindowsCalculator"
        );
    }

    #[test]
    fn normalized_rejects_blank_name_and_clamps() {
        let mut g = Group::new("   ");
        assert!(g.clone().normalized().is_err());
        g.name = "  Dev  ".into();
        g.columns = 42;
        g.apps.push(app(r"C:\x\Terminal.exe"));
        let n = g.normalized().unwrap();
        assert_eq!(n.name, "Dev");
        assert_eq!(n.columns, MAX_COLUMNS);
        assert_eq!(n.apps[0].name, "Terminal");
    }

    #[test]
    fn duplicated_gets_fresh_ids() {
        let mut g = Group::new("Jeux");
        g.apps.push(app("a.exe"));
        let d = g.duplicated("(copie)");
        assert_ne!(d.id, g.id);
        assert_ne!(d.apps[0].id, g.apps[0].id);
        assert_eq!(d.name, "Jeux (copie)");
    }

    #[test]
    fn url_names_and_usage_order() {
        assert_eq!(
            fallback_name(&Target::Url {
                url: "https://www.youtube.com/feed".into()
            }),
            "youtube.com"
        );
        assert_eq!(
            fallback_name(&Target::Url {
                url: "mail.google.com".into()
            }),
            "mail.google.com"
        );
        let mut g = Group::new("g");
        for (name, n) in [("a", 1), ("b", 5), ("c", 1), ("d", 9)] {
            let mut e = app(name);
            e.name = name.into();
            e.launches = n;
            g.apps.push(e);
        }
        let names = |g: &Group| {
            g.display_order()
                .iter()
                .map(|a| a.name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&g), ["a", "b", "c", "d"]);
        g.sort = SortOrder::Usage;
        assert_eq!(names(&g), ["d", "b", "a", "c"]);
        // Ancien fichier sans les nouveaux champs : valeurs par défaut.
        let old: Group = serde_json::from_str(r#"{"id":"x","name":"n"}"#).unwrap();
        assert_eq!(
            (old.layout, old.sort, old.grayscale),
            (Layout::Grid, SortOrder::Manual, false)
        );
    }

    #[test]
    fn deleting_a_group_drops_its_subgroup_entries() {
        let mut s = Store::default();
        let child = Group::new("enfant");
        let mut parent = Group::new("parent");
        parent.apps.push(app("a.exe"));
        let mut sub = app("x");
        sub.target = Target::Group {
            group_id: child.id.clone(),
        };
        parent.apps.push(sub);
        s.groups = vec![parent.clone(), child.clone()];
        let changed = s.drop_subgroup_refs(&child.id);
        assert_eq!(changed.len(), 1);
        assert_eq!(s.group(&parent.id).unwrap().apps.len(), 1);
        assert!(s.drop_subgroup_refs("rien").is_empty());
    }

    #[test]
    fn reorder_keeps_unlisted_groups() {
        let mut s = Store::default();
        let (a, b, c) = (Group::new("a"), Group::new("b"), Group::new("c"));
        let ids = [a.id.clone(), b.id.clone(), c.id.clone()];
        s.groups = vec![a, b, c];
        s.reorder(&[ids[2].clone(), "inconnu".into(), ids[0].clone()]);
        let names: Vec<_> = s.groups.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["c", "a", "b"]);
    }

    #[test]
    fn upsert_replaces_or_appends() {
        let mut s = Store::default();
        let mut g = Group::new("a");
        s.upsert(g.clone());
        g.name = "b".into();
        s.upsert(g.clone());
        assert_eq!(s.groups.len(), 1);
        assert_eq!(s.groups[0].name, "b");
        s.upsert(Group::new("c"));
        assert_eq!(s.groups.len(), 2);
    }

    #[test]
    fn json_round_trip_and_defaults() {
        let raw = r#"{"version":1,"groups":[{"id":"x","name":"Dev","apps":[
            {"id":"a","name":"Calc","target":{"kind":"appsFolder","appId":"Calc!App"}}]}]}"#;
        let s: Store = serde_json::from_str(raw).unwrap();
        let g = &s.groups[0];
        assert_eq!(g.columns, DEFAULT_COLUMNS);
        assert!(g.labels);
        assert_eq!(g.icon, GroupIcon::Grid);
        assert!(s.settings.close_after_launch);
        assert_eq!(
            g.apps[0].target.shell_target(),
            r"shell:AppsFolder\Calc!App"
        );
        let back: Store = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}
