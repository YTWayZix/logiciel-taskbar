//! Mises à jour par le module officiel de Tauri : `latest.json`, publié par la CI avec
//! chaque version, donne le numéro, l'adresse de l'installateur et sa signature. Le
//! module refuse tout installateur que la clé privée du projet n'a pas signé : un compte
//! GitHub piraté pourrait publier une version, pas la faire accepter. Clé publique dans
//! `tauri.conf.json` (`plugins.updater.pubkey`).
//!
//! Seule une version PUBLIÉE est vue : `releases/latest` ignore les brouillons créés par
//! la CI à chaque tag. La version portable n'a rien à mettre à jour sur place : elle ouvre
//! la page de téléchargement.

use serde::Serialize;
use tauri::AppHandle;
use tauri_plugin_updater::{Error as UpdaterError, UpdaterExt};

use crate::model::Target;
use crate::platform;

pub const CURRENT: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES: &str = "https://github.com/YTWayZix/logiciel-taskbar/releases/latest";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub version: String,
    pub notes: String,
    pub page: String,
    /// Vrai pour une version installée (désinstalleur présent à côté de l'exécutable).
    pub can_install: bool,
}

fn installed() -> bool {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("uninstall.exe").exists()))
        .unwrap_or(false)
}

fn fail(e: UpdaterError) -> String {
    format!("Mise à jour impossible : {e}")
}

async fn find(app: &AppHandle) -> Result<Option<tauri_plugin_updater::Update>, String> {
    match app.updater().map_err(fail)?.check().await {
        Ok(u) => Ok(u),
        // Aucune version publiée (ou sans `latest.json`) : rien à proposer, pas une panne.
        Err(UpdaterError::ReleaseNotFound) => Ok(None),
        Err(e) => Err(fail(e)),
    }
}

/// Une version plus récente que celle qui tourne, ou `None`.
pub async fn check(app: &AppHandle) -> Result<Option<UpdateInfo>, String> {
    Ok(find(app).await?.map(|u| UpdateInfo {
        version: u.version.clone(),
        notes: u.body.clone().unwrap_or_default().trim().to_string(),
        page: RELEASES.to_string(),
        can_install: installed(),
    }))
}

/// Version installée : télécharge, vérifie la signature, lance l'installateur (Tiroir se
/// ferme pendant l'installation et redémarre ensuite). Portable : ouvre la page.
/// Rend `true` si l'installation a été lancée.
pub async fn install(app: &AppHandle) -> Result<bool, String> {
    if !installed() {
        platform::launch(
            &Target::Url {
                url: RELEASES.into(),
            },
            "",
            false,
            "",
        )?;
        return Ok(false);
    }
    let update = find(app).await?.ok_or("Tiroir est déjà à jour.")?;
    update
        .download_and_install(|_, _| {}, || {})
        .await
        .map_err(fail)?;
    Ok(true)
}
