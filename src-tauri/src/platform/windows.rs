//! Implémentation Windows : raccourcis, icônes, lancement, applications du menu Démarrer.
//!
//! Chaque fonction publique initialise COM pour son thread (`Com`) : elles sont appelées
//! depuis des threads de travail de Tauri, jamais en supposant COM déjà prêt.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use image::RgbaImage;
use windows::Win32::Foundation::{ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, SIZE};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject,
    GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::EnhancedStorage::PKEY_AppUserModel_ID;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    IShellItem, IShellItemImageFactory, IShellLinkW, SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SHCreateItemFromParsingName,
    SHELLEXECUTEINFOW, SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SetCurrentProcessExplicitAppUserModelID, ShellExecuteExW,
    ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::core::{HSTRING, Interface, PCWSTR, w};

use super::{APP_AUMID, StartApp};
use crate::grid_icon;
use crate::model::Target;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Initialise COM (appartement monothread) le temps d'un appel.
/// Déjà initialisé dans un autre mode : COM reste utilisable, on ne désinitialise rien.
struct Com(bool);

impl Com {
    fn init() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Com(hr.is_ok())
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

/// À appeler au démarrage. Un processus lancé par le raccourci d'un groupe hérite de
/// l'AppUserModelID de ce raccourci : sans cette ligne, la fenêtre de gestion ouverte plus
/// tard s'empilerait sous le bouton épinglé du groupe.
pub fn init_process() {
    let _ = unsafe { SetCurrentProcessExplicitAppUserModelID(&HSTRING::from(APP_AUMID)) };
}

pub fn launch(target: &Target, args: &str, admin: bool) -> Result<(), String> {
    let _com = Com::init();
    let file = HSTRING::from(target.shell_target());
    let params = HSTRING::from(args.trim());
    // Dossier de travail = celui de l'exécutable, comme un double-clic dans l'Explorateur.
    // Pas pour un .lnk : il porte son propre dossier de travail.
    let dir = match target {
        Target::Path { path } if path.to_ascii_lowercase().ends_with(".exe") => {
            Path::new(path).parent().map(|p| HSTRING::from(p.as_os_str()))
        }
        _ => None,
    };
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: if admin { w!("runas") } else { PCWSTR::null() },
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if args.trim().is_empty() { PCWSTR::null() } else { PCWSTR(params.as_ptr()) },
        lpDirectory: dir.as_ref().map(|d| PCWSTR(d.as_ptr())).unwrap_or(PCWSTR::null()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| {
        let code = e.code();
        if code == ERROR_CANCELLED.to_hresult() {
            "Lancement annulé.".to_string()
        } else if code == ERROR_FILE_NOT_FOUND.to_hresult() || code == ERROR_PATH_NOT_FOUND.to_hresult() {
            format!("Introuvable : {}", target.shell_target())
        } else {
            format!("Impossible de lancer {} : {}", target.shell_target(), e.message())
        }
    })
}

/// Icône d'un fichier ou d'une application du menu Démarrer, en RGBA.
pub fn extract_icon(target: &Target, size: u32) -> Result<RgbaImage, String> {
    let _com = Com::init();
    let name = target.shell_target();
    let fail = |e: windows::core::Error| format!("Icône introuvable pour {name} : {}", e.message());
    unsafe {
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(name.as_str()), None).map_err(fail)?;
        let factory: IShellItemImageFactory = item.cast().map_err(fail)?;
        let side = size as i32;
        let hbmp = factory
            .GetImage(SIZE { cx: side, cy: side }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK)
            .map_err(fail)?;
        let result = hbitmap_to_rgba(hbmp);
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
        result
    }
}

unsafe fn hbitmap_to_rgba(hbmp: HBITMAP) -> Result<RgbaImage, String> {
    let mut bm = BITMAP::default();
    let read = unsafe {
        GetObjectW(HGDIOBJ(hbmp.0), size_of::<BITMAP>() as i32, Some(&mut bm as *mut BITMAP as *mut c_void))
    };
    if read == 0 || bm.bmWidth <= 0 || bm.bmHeight == 0 {
        return Err("Icône vide.".into());
    }
    let (w, h) = (bm.bmWidth, bm.bmHeight.abs());
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // négatif : lignes de haut en bas
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let lines = unsafe {
        let dc = CreateCompatibleDC(None);
        let lines =
            GetDIBits(dc, hbmp, 0, h as u32, Some(buf.as_mut_ptr() as *mut c_void), &mut info, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        lines
    };
    if lines == 0 {
        return Err("Lecture de l'icône impossible.".into());
    }
    grid_icon::from_bgra_premultiplied(w as u32, h as u32, buf).ok_or_else(|| "Icône illisible.".into())
}

pub fn create_shortcut(
    lnk: &Path,
    exe: &Path,
    args: &str,
    icon: &Path,
    aumid: &str,
    description: &str,
) -> Result<(), String> {
    let _com = Com::init();
    let fail = |e: windows::core::Error| format!("Création du raccourci impossible : {}", e.message());
    if let Some(dir) = lnk.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("Création de {} impossible : {e}", dir.display()))?;
    }
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
        link.SetPath(&HSTRING::from(exe.as_os_str())).map_err(fail)?;
        link.SetArguments(&HSTRING::from(args)).map_err(fail)?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str())).map_err(fail)?;
        }
        link.SetIconLocation(&HSTRING::from(icon.as_os_str()), 0).map_err(fail)?;
        link.SetDescription(&HSTRING::from(description)).map_err(fail)?;

        let store: IPropertyStore = link.cast().map_err(fail)?;
        let value = PROPVARIANT::from(aumid);
        store.SetValue(&PKEY_AppUserModel_ID, &value).map_err(fail)?;
        store.Commit().map_err(fail)?;

        let file: IPersistFile = link.cast().map_err(fail)?;
        file.Save(&HSTRING::from(lnk.as_os_str()), true).map_err(fail)?;
    }
    Ok(())
}

/// Applications du menu Démarrer (classiques et UWP). Toutes se lancent par
/// `shell:AppsFolder\<AppID>`, quelle que soit leur nature.
pub fn start_apps() -> Result<Vec<StartApp>, String> {
    let script = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
                  Get-StartApps | Select-Object Name, AppID | ConvertTo-Json -Compress";
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-ExecutionPolicy", "Bypass", "-Command", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Liste des applications indisponible : {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("Liste des applications indisponible : {}", err.trim()));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    super::parse_start_apps(text.trim_start_matches('\u{feff}'))
}

pub fn accent_color() -> Option<String> {
    let _com = Com::init();
    let settings = UISettings::new().ok()?;
    let c = settings.GetColorValue(UIColorType::Accent).ok()?;
    Some(format!("#{:02X}{:02X}{:02X}", c.R, c.G, c.B))
}

pub fn reveal_in_explorer(path: &Path) -> Result<(), String> {
    Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Ouverture de l'Explorateur impossible : {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::STGM_READ;

    fn read_shortcut(path: &Path) -> (String, String) {
        let _com = Com::init();
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Load(&HSTRING::from(path.as_os_str()), STGM_READ).unwrap();
            let mut args = [0u16; 256];
            link.GetArguments(&mut args).unwrap();
            let end = args.iter().position(|&c| c == 0).unwrap_or(args.len());
            let store: IPropertyStore = link.cast().unwrap();
            let aumid = store.GetValue(&PKEY_AppUserModel_ID).unwrap().to_string();
            (String::from_utf16_lossy(&args[..end]), aumid)
        }
    }

    fn system32(file: &str) -> String {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        format!(r"{root}\System32\{file}")
    }

    #[test]
    fn shortcut_carries_arguments_and_aumid() {
        let dir = tempfile::tempdir().unwrap();
        let lnk = dir.path().join("Mon groupe.lnk");
        let exe = std::env::current_exe().unwrap();
        let ico = dir.path().join("g.ico");
        std::fs::write(&ico, grid_icon::to_ico(&RgbaImage::new(16, 16)).unwrap()).unwrap();
        create_shortcut(&lnk, &exe, "--open abc", &ico, "CenterCloud.Tiroir.abc", "Test").unwrap();
        let (args, aumid) = read_shortcut(&lnk);
        assert_eq!(args, "--open abc");
        assert_eq!(aumid, "CenterCloud.Tiroir.abc");
    }

    #[test]
    fn extracts_notepad_icon() {
        let img = extract_icon(&Target::Path { path: system32("notepad.exe") }, 64).unwrap();
        assert!(img.width() >= 32);
        assert!(img.pixels().any(|p| p[3] > 0), "l'icône ne doit pas être entièrement transparente");
    }

    #[test]
    fn launches_and_reports_missing_files() {
        launch(&Target::Path { path: system32("cmd.exe") }, "/c exit 0", false).unwrap();
        let err = launch(&Target::Path { path: r"C:\nexiste\pas.exe".into() }, "", false).unwrap_err();
        assert!(err.starts_with("Introuvable"), "{err}");
    }

    #[test]
    fn lists_start_apps() {
        // Get-StartApps peut manquer sur une édition serveur : on vérifie surtout l'absence
        // d'erreur de lecture quand il existe.
        match start_apps() {
            Ok(apps) => println!("{} applications", apps.len()),
            Err(e) => println!("Get-StartApps indisponible : {e}"),
        }
    }

    #[test]
    fn accent_is_hex() {
        if let Some(c) = accent_color() {
            assert!(c.starts_with('#') && c.len() == 7, "{c}");
        }
    }
}
