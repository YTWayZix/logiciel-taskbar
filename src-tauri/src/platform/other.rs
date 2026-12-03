//! Bouchons hors Windows : l'application compile, la fenêtre de gestion s'ouvre, mais
//! rien n'est lancé ni épinglé. Sert au développement de l'interface sous Linux / macOS.

use std::path::Path;

use image::RgbaImage;

use super::{JumpTask, Rect, StartApp};
use crate::model::Target;

const ONLY_WINDOWS: &str = "Disponible sous Windows uniquement.";

pub fn init_process() {}

pub fn launch(_target: &Target, _args: &str, _admin: bool, _work_dir: &str) -> Result<(), String> {
    Err(ONLY_WINDOWS.into())
}

pub fn extract_icon(_target: &Target, _size: u32) -> Result<RgbaImage, String> {
    Err(ONLY_WINDOWS.into())
}

pub fn create_shortcut(
    _lnk: &Path,
    _exe: &Path,
    _args: &str,
    _icon: &Path,
    _aumid: &str,
    _description: &str,
) -> Result<(), String> {
    Ok(())
}

pub fn set_jump_list(_aumid: &str, _exe: &Path, _tasks: &[JumpTask]) -> Result<(), String> {
    Ok(())
}

pub fn start_apps() -> Result<Vec<StartApp>, String> {
    Ok(Vec::new())
}

pub fn accent_color() -> Option<String> {
    None
}

pub fn reveal_in_explorer(_path: &Path) -> Result<(), String> {
    Err(ONLY_WINDOWS.into())
}

pub fn top_level_windows() -> Vec<isize> {
    Vec::new()
}

pub fn work_area_at_cursor() -> Option<Rect> {
    None
}

pub fn place_window(_hwnd: isize, _rect: Rect) -> Result<(), String> {
    Err(ONLY_WINDOWS.into())
}

pub fn http_get(_url: &str) -> Result<String, String> {
    Err(ONLY_WINDOWS.into())
}

pub fn download(_url: &str, _dest: &Path) -> Result<(), String> {
    Err(ONLY_WINDOWS.into())
}

pub fn file_sha256(_path: &Path) -> Result<String, String> {
    Err(ONLY_WINDOWS.into())
}
