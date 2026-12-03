//! Commandes appelées par l'interface. Toutes rendent une phrase lisible en cas d'erreur.
//!
//! Les commandes qui touchent au système (icônes, raccourcis, PowerShell) sont `async` et
//! passent par `spawn_blocking` : elles ne doivent jamais geler l'interface.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_autostart::ManagerExt;

use crate::model::{Arrange, Group, Settings, Target};
use crate::platform::{self, StartApp};
use crate::state::{AppState, ResolvedApp, StateDto};
use crate::{popup, store};

type Res<T> = Result<T, String>;

async fn blocking<T, F>(app: AppHandle, f: F) -> Res<T>
where
    T: Send + 'static,
    F: FnOnce(&AppState) -> Res<T> + Send + 'static,
{
    tauri::async_runtime::spawn_blocking(move || f(&app.state::<AppState>()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn get_state(state: State<'_, AppState>) -> StateDto {
    state.dto(None)
}

/// Réenregistre les raccourcis clavier après un changement, et ajoute un éventuel refus
/// à l'avertissement rendu à l'interface.
fn with_hotkeys(app: &AppHandle, mut dto: StateDto) -> StateDto {
    if let Some(w) = crate::hotkeys::register_all(app) {
        dto.warning = Some(match dto.warning {
            Some(prev) => format!("{prev}\n{w}"),
            None => w,
        });
    }
    dto
}

#[tauri::command]
pub async fn save_group(app: AppHandle, group: Group) -> Res<StateDto> {
    let handle = app.clone();
    let hotkey_changed = {
        let s = app.state::<AppState>().snapshot();
        s.group(&group.id).map(|g| g.hotkey.as_str()) != Some(group.hotkey.trim())
    };
    let dto = blocking(app, move |state| {
        let mut group = group.normalized()?;
        let mut s = state.snapshot();
        // Le compteur de lancements appartient au serveur : la copie de l'interface peut
        // dater d'avant le dernier lancement.
        if let Some(old) = s.group(&group.id) {
            for app in &mut group.apps {
                app.launches = old.app(&app.id).map(|a| a.launches).unwrap_or(0);
            }
        }
        let previous = s.group(&group.id).map(|g| g.name.clone());
        s.upsert(group.clone());
        state.persist(&s)?;
        let warning = state.sync_group_files(&group, previous.as_deref()).err();
        // Les groupes qui contiennent celui-ci composent leur icône avec la sienne.
        let s = state.snapshot();
        for parent in s.groups.iter().filter(|p| {
            p.apps
                .iter()
                .any(|a| matches!(&a.target, Target::Group { group_id } if *group_id == group.id))
        }) {
            let _ = state.sync_group_files(parent, None);
        }
        state.prune_icons();
        Ok(state.dto(warning))
    })
    .await?;
    Ok(if hotkey_changed {
        with_hotkeys(&handle, dto)
    } else {
        dto
    })
}

/// Réextrait les icônes d'un groupe. Les apps toujours sans icône sont nommées dans le
/// bandeau d'avertissement, avec le chemin du journal qui détaille pourquoi.
#[tauri::command]
pub async fn refresh_icons(app: AppHandle, id: String) -> Res<StateDto> {
    blocking(app, move |state| {
        let group = state
            .snapshot()
            .group(&id)
            .cloned()
            .ok_or("Ce groupe n'existe plus.")?;
        let warning = match state.refresh_icons(&group) {
            Ok(missing) if missing.is_empty() => None,
            Ok(missing) => Some(format!(
                "Icône introuvable pour : {}. Détails dans {}",
                missing.join(", "),
                state.paths.log.display()
            )),
            Err(e) => Some(e),
        };
        Ok(state.dto(warning))
    })
    .await
}

#[tauri::command]
pub async fn delete_group(app: AppHandle, id: String) -> Res<StateDto> {
    let handle = app.clone();
    let dto = blocking(app, move |state| {
        let mut s = state.snapshot();
        let removed = s.remove(&id).ok_or("Ce groupe n'existe plus.")?;
        let parents = s.drop_subgroup_refs(&id);
        state.persist(&s)?;
        state.remove_group_files(&removed);
        for parent in &parents {
            let _ = state.sync_group_files(parent, None);
        }
        Ok(state.dto(None))
    })
    .await?;
    Ok(with_hotkeys(&handle, dto))
}

#[tauri::command]
pub async fn duplicate_group(app: AppHandle, id: String) -> Res<StateDto> {
    blocking(app, move |state| {
        let mut s = state.snapshot();
        let source = s.group(&id).cloned().ok_or("Ce groupe n'existe plus.")?;
        let copy = source.duplicated("(copie)");
        // Les icônes en cache sont recopiées sous les nouveaux identifiants.
        for (old, new) in source.apps.iter().zip(&copy.apps) {
            let _ = std::fs::copy(state.paths.app_icon(&old.id), state.paths.app_icon(&new.id));
        }
        let index = s
            .groups
            .iter()
            .position(|g| g.id == id)
            .map(|i| i + 1)
            .unwrap_or(s.groups.len());
        s.groups.insert(index, copy.clone());
        state.persist(&s)?;
        let warning = state.sync_group_files(&copy, None).err();
        Ok(state.dto(warning))
    })
    .await
}

#[tauri::command]
pub fn reorder_groups(state: State<'_, AppState>, ids: Vec<String>) -> Res<StateDto> {
    let mut s = state.snapshot();
    s.reorder(&ids);
    state.persist(&s)?;
    Ok(state.dto(None))
}

#[tauri::command]
pub fn set_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Res<StateDto> {
    let mut s = state.snapshot();
    s.settings = settings;
    state.persist(&s)?;
    crate::apply_theme(&app, s.settings.theme);
    Ok(state.dto(None))
}

#[tauri::command]
pub async fn resolve_paths(app: AppHandle, paths: Vec<String>) -> Res<Vec<ResolvedApp>> {
    blocking(app, move |state| {
        Ok(paths
            .into_iter()
            .filter(|p| !p.trim().is_empty())
            .map(|p| state.resolve(None, Target::Path { path: p }))
            .collect())
    })
    .await
}

#[tauri::command]
pub async fn resolve_start_apps(app: AppHandle, apps: Vec<StartApp>) -> Res<Vec<ResolvedApp>> {
    blocking(app, move |state| {
        Ok(apps
            .into_iter()
            .map(|a| state.resolve(Some(a.name), Target::AppsFolder { app_id: a.app_id }))
            .collect())
    })
    .await
}

/// Une seule cible quelconque (site web…) avec un nom choisi.
#[tauri::command]
pub async fn resolve_target(
    app: AppHandle,
    name: Option<String>,
    target: Target,
) -> Res<ResolvedApp> {
    blocking(app, move |state| {
        let name = name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty());
        Ok(state.resolve(name, target))
    })
    .await
}

#[tauri::command]
pub async fn list_start_apps(app: AppHandle) -> Res<Vec<StartApp>> {
    blocking(app, |_| platform::start_apps()).await
}

#[tauri::command]
pub async fn launch_app(
    app: AppHandle,
    group_id: String,
    app_id: String,
    from_popup: bool,
) -> Res<()> {
    let handle = app.clone();
    blocking(app, move |state| {
        let s = state.snapshot();
        let group = s.group(&group_id).ok_or("Ce groupe n'existe plus.")?;
        let entry = group
            .app(&app_id)
            .ok_or("Cette application n'est plus dans le groupe.")?;
        if let Target::Group { group_id: sub } = &entry.target {
            // Sous-groupe : sa popup remplace celle-ci, au même endroit.
            state.count_launch(&group_id, std::slice::from_ref(&app_id));
            return popup::open(&handle, sub);
        }
        platform::launch(&entry.target, &entry.args, entry.admin, &entry.work_dir)?;
        state.count_launch(&group_id, std::slice::from_ref(&app_id));
        if from_popup && s.settings.close_after_launch {
            popup::hide(&handle);
        }
        Ok(())
    })
    .await
}

/// Lance toutes les apps du groupe. Une app en échec n'arrête pas les suivantes ; les
/// erreurs sont regroupées dans un seul message.
pub fn launch_group(state: &AppState, group_id: &str) -> Res<()> {
    let s = state.snapshot();
    let group = s.group(group_id).ok_or("Ce groupe n'existe plus.")?;
    let mut launched = Vec::new();
    let mut errors = Vec::new();
    let before = (group.arrange != Arrange::Off).then(crate::session::snapshot);
    // Les sous-groupes ne sont pas lancés : « tout lancer » ne doit pas ouvrir de popup
    // ni boucler entre deux groupes qui se contiennent.
    for a in group
        .apps
        .iter()
        .filter(|a| !matches!(a.target, Target::Group { .. }))
    {
        match platform::launch(&a.target, &a.args, a.admin, &a.work_dir) {
            Ok(()) => launched.push(a.id.clone()),
            Err(e) => errors.push(e),
        }
    }
    state.count_launch(group_id, &launched);
    if let Some(before) = before {
        crate::session::arrange_later(before, launched.len(), group.arrange, state.log_path());
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("\n"))
    }
}

#[tauri::command]
pub async fn launch_all(app: AppHandle, group_id: String) -> Res<()> {
    let handle = app.clone();
    blocking(app, move |state| {
        let result = launch_group(state, &group_id);
        popup::hide(&handle);
        result
    })
    .await
}

/// Garantit que le raccourci existe, puis l'ouvre sélectionné dans l'Explorateur.
#[tauri::command]
pub async fn pin_group(app: AppHandle, group_id: String) -> Res<String> {
    blocking(app, move |state| {
        let s = state.snapshot();
        let group = s.group(&group_id).ok_or("Ce groupe n'existe plus.")?;
        let lnk = state.paths.shortcut(&group.name);
        if !lnk.exists() {
            state.sync_group_files(group, None)?;
        }
        platform::reveal_in_explorer(&lnk)?;
        Ok(lnk.display().to_string())
    })
    .await
}

#[tauri::command]
pub fn export_groups(
    state: State<'_, AppState>,
    path: String,
    ids: Option<Vec<String>>,
) -> Res<usize> {
    let s = state.snapshot();
    let groups: Vec<Group> = match ids {
        Some(ids) => s
            .groups
            .iter()
            .filter(|g| ids.contains(&g.id))
            .cloned()
            .collect(),
        None => s.groups.clone(),
    };
    store::export(&PathBuf::from(path), &groups)?;
    Ok(groups.len())
}

#[tauri::command]
pub async fn import_groups(app: AppHandle, path: String) -> Res<StateDto> {
    blocking(app, move |state| {
        let imported = store::import(&PathBuf::from(path))?;
        let count = imported.len();
        let mut s = state.snapshot();
        s.groups.extend(imported.iter().cloned());
        state.persist(&s)?;
        let warnings: Vec<String> = imported
            .iter()
            .filter_map(|g| state.sync_group_files(g, None).err())
            .collect();
        let warning = if count == 0 {
            Some("Le fichier ne contenait aucun groupe.".into())
        } else {
            warnings.first().cloned()
        };
        Ok(state.dto(warning))
    })
    .await
}

/// Importe les groupes de Taskbar Groups (`ObjectData.xml`, dossier `config`) ou d'AppGroup
/// (`appgroups.json`, sauvegarde `.agz`). Les icônes sont réextraites ici : celles des deux
/// outils d'origine ne sont pas reprises.
#[tauri::command]
pub async fn import_foreign(app: AppHandle, path: String) -> Res<StateDto> {
    let handle = app.clone();
    let dto = blocking(app, move |state| {
        let imported = crate::foreign::read_source(&PathBuf::from(path))?;
        let count = imported.len();
        let mut s = state.snapshot();
        s.groups.extend(imported.iter().cloned());
        state.persist(&s)?;
        let failures: Vec<String> = imported
            .iter()
            .filter_map(|g| state.sync_group_files(g, None).err())
            .collect();
        let warning = match (count, failures.first()) {
            (0, _) => Some("Aucun groupe trouvé à cet emplacement.".into()),
            (_, Some(f)) => Some(f.clone()),
            _ => None,
        };
        Ok(state.dto(warning))
    })
    .await?;
    Ok(with_hotkeys(&handle, dto))
}

/// Nouvelle version publiée, ou `None` si Tiroir est à jour.
#[tauri::command]
pub async fn check_update() -> Res<Option<crate::update::UpdateInfo>> {
    tauri::async_runtime::spawn_blocking(crate::update::check)
        .await
        .map_err(|e| e.to_string())?
}

/// Installe la nouvelle version (puis quitte), ou ouvre sa page pour la version portable.
#[tauri::command]
pub async fn install_update(app: AppHandle) -> Res<()> {
    let launched = tauri::async_runtime::spawn_blocking(|| {
        let info = crate::update::check()?.ok_or("Tiroir est déjà à jour.")?;
        crate::update::install(&info)
    })
    .await
    .map_err(|e| e.to_string())??;
    if launched {
        app.exit(0);
    }
    Ok(())
}

#[tauri::command]
pub fn get_autostart(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Res<bool> {
    let manager = app.autolaunch();
    let result = if enabled {
        manager.enable()
    } else {
        manager.disable()
    };
    result.map_err(|e| format!("Réglage du démarrage impossible : {e}"))?;
    Ok(manager.is_enabled().unwrap_or(enabled))
}

#[tauri::command]
pub fn popup_group(state: State<'_, AppState>) -> Option<String> {
    state.popup.lock().unwrap().group_id.clone()
}

#[tauri::command]
pub fn popup_ready(app: AppHandle) {
    popup::ready(&app);
}

#[tauri::command]
pub fn hide_popup(app: AppHandle) {
    popup::hide(&app);
}

#[tauri::command]
pub fn open_manager(app: AppHandle, group_id: Option<String>) {
    popup::hide(&app);
    crate::show_manager(&app, group_id.as_deref());
}
