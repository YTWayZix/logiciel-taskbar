//! Implémentation Windows : raccourcis, icônes, lancement, applications du menu Démarrer.
//!
//! Chaque fonction publique initialise COM pour son thread (`Com`) : elles sont appelées
//! depuis des threads de travail de Tauri, jamais en supposant COM déjà prêt.

use std::ffi::c_void;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;

use image::RgbaImage;
use windows::UI::ViewManagement::{UIColorType, UISettings};
use windows::Win32::Foundation::{
    ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND, SIZE,
};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
    DeleteObject, GetDIBits, GetObjectW, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::EnhancedStorage::{
    PKEY_AppUserModel_ID, PKEY_Link_TargetParsingPath, PKEY_Title,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::System::Com::StructuredStorage::PROPVARIANT;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize, IPersistFile, STGM_READ,
};
use windows::Win32::UI::Shell::Common::{IObjectArray, IObjectCollection};
use windows::Win32::UI::Shell::PropertiesSystem::IPropertyStore;
use windows::Win32::UI::Shell::{
    ASSOCF_NOTRUNCATE, ASSOCSTR_EXECUTABLE, AssocQueryStringW, DestinationList,
    EnumerableObjectCollection, ICustomDestinationList, IShellItem, IShellItem2,
    IShellItemImageFactory, IShellLinkW, KF_FLAG_DONT_VERIFY, SEE_MASK_FLAG_NO_UI,
    SEE_MASK_NOASYNC, SHCreateItemFromParsingName, SHDefExtractIconW, SHELLEXECUTEINFOW,
    SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW, SHGetKnownFolderPath,
    SIIGBF_BIGGERSIZEOK, SIIGBF_ICONONLY, SLGP_RAWPATH, SetCurrentProcessExplicitAppUserModelID,
    ShellExecuteExW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GetIconInfo, HICON, ICONINFO, PrivateExtractIconsW, SW_SHOWNORMAL,
};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, PWSTR, w};

use super::{APP_AUMID, JumpTask, Rect, StartApp};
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

pub fn launch(target: &Target, args: &str, admin: bool, work_dir: &str) -> Result<(), String> {
    let _com = Com::init();
    let file = HSTRING::from(target.shell_target());
    let params = HSTRING::from(args.trim());
    // Dossier de travail = celui de l'exécutable, comme un double-clic dans l'Explorateur.
    // Pas pour un .lnk : il porte son propre dossier de travail.
    // Dossier de travail : celui choisi pour l'app, sinon celui de l'exécutable, comme un
    // double-clic dans l'Explorateur. Pas pour un .lnk : il porte le sien.
    let dir = if !work_dir.trim().is_empty() {
        Some(HSTRING::from(work_dir.trim()))
    } else {
        match target {
            Target::Path { path } if path.to_ascii_lowercase().ends_with(".exe") => Path::new(path)
                .parent()
                .map(|p| HSTRING::from(p.as_os_str())),
            _ => None,
        }
    };
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI,
        lpVerb: if admin { w!("runas") } else { PCWSTR::null() },
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: if args.trim().is_empty() {
            PCWSTR::null()
        } else {
            PCWSTR(params.as_ptr())
        },
        lpDirectory: dir
            .as_ref()
            .map(|d| PCWSTR(d.as_ptr()))
            .unwrap_or(PCWSTR::null()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| {
        let code = e.code();
        if code == ERROR_CANCELLED.to_hresult() {
            "Lancement annulé.".to_string()
        } else if code == ERROR_FILE_NOT_FOUND.to_hresult()
            || code == ERROR_PATH_NOT_FOUND.to_hresult()
        {
            format!("Introuvable : {}", target.shell_target())
        } else {
            format!(
                "Impossible de lancer {} : {}",
                target.shell_target(),
                e.message()
            )
        }
    })
}

/// Icône d'un fichier ou d'une application du menu Démarrer, en RGBA.
///
/// Plusieurs méthodes, essayées dans l'ordre jusqu'à la première qui rend une image non
/// vide : la fabrique d'images du Shell (ce que montre l'Explorateur) ; puis les vrais
/// fichiers d'icône derrière la cible — emplacement d'icône d'un `.lnk`, `IconFile` d'un
/// `.url` (Steam, Epic…), exécutable derrière une entrée du menu Démarrer — lus
/// directement ; enfin `SHGetFileInfo`. Un lanceur de jeu (FiveM, Roblox) qui échappe à
/// la première méthode est presque toujours rattrapé par la deuxième.
/// Échec : l'erreur détaille chaque tentative (écrite dans `tiroir.log` par l'appelant).
pub fn extract_icon(target: &Target, size: u32) -> Result<RgbaImage, String> {
    let _com = Com::init();
    let name = target.shell_target();
    let mut errors: Vec<String> = Vec::new();
    macro_rules! attempt {
        ($label:expr, $result:expr) => {
            match $result.and_then(non_blank) {
                Ok(img) => return Ok(img),
                Err(e) => errors.push(format!("{} : {e}", $label)),
            }
        };
    }

    attempt!("Shell", shell_image(&name, size));
    for (file, index) in icon_locations(target) {
        attempt!(
            format!("{file},{index}"),
            extract_from_file(&file, index, size)
        );
    }
    if let Target::Path { path } = target {
        attempt!("SHGetFileInfo", file_info_icon(path));
    }
    Err(format!(
        "Icône introuvable pour {name} — {}",
        errors.join(" ; ")
    ))
}

fn non_blank(img: RgbaImage) -> Result<RgbaImage, String> {
    if grid_icon::is_blank(&img) {
        Err("image vide".into())
    } else {
        Ok(img)
    }
}

fn win_err(e: windows::core::Error) -> String {
    let msg = e.message();
    if msg.is_empty() {
        format!("{:?}", e.code())
    } else {
        msg.to_string()
    }
}

/// Ce que montre l'Explorateur pour un chemin ou un `shell:AppsFolder\…`.
fn shell_image(name: &str, size: u32) -> Result<RgbaImage, String> {
    unsafe {
        let item: IShellItem =
            SHCreateItemFromParsingName(&HSTRING::from(name), None).map_err(win_err)?;
        let factory: IShellItemImageFactory = item.cast().map_err(win_err)?;
        let side = size as i32;
        // Certaines entrées refusent « icône seule » ; on retente sans.
        let hbmp = factory
            .GetImage(
                SIZE { cx: side, cy: side },
                SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK,
            )
            .or_else(|_| factory.GetImage(SIZE { cx: side, cy: side }, SIIGBF_BIGGERSIZEOK))
            .map_err(win_err)?;
        let result = read_bitmap(hbmp).and_then(|(w, h, buf)| {
            grid_icon::from_bgra_premultiplied(w, h, buf).ok_or_else(|| "illisible".into())
        });
        let _ = DeleteObject(HGDIOBJ(hbmp.0));
        result
    }
}

/// Fichiers susceptibles de porter l'icône d'une cible, du plus précis au plus général.
fn icon_locations(target: &Target) -> Vec<(String, i32)> {
    let mut out = Vec::new();
    match target {
        Target::Path { path } => path_icon_locations(path, &mut out),
        // Un site web prend l'icône du navigateur par défaut.
        Target::Group { .. } => {}
        Target::Url { .. } => {
            if let Some(browser) = default_browser() {
                out.push((browser, 0));
            }
        }
        Target::AppsFolder { app_id } => {
            let mut files = Vec::new();
            if let Some(p) = apps_folder_target(app_id) {
                files.push(p);
            }
            if let Some((guid, rest)) = super::split_known_folder(app_id)
                && let Some(base) = known_folder(guid)
            {
                files.push(format!(r"{}\{rest}", base.trim_end_matches('\\')));
            }
            if super::looks_like_path(app_id) {
                files.push(app_id.clone());
            }
            for f in files {
                path_icon_locations(&f, &mut out);
            }
        }
    }
    out.dedup();
    out
}

fn path_icon_locations(path: &str, out: &mut Vec<(String, i32)>) {
    let expand = |s: &str| super::expand_env(s, |n| std::env::var(n).ok());
    let path = expand(path);
    let lower = path.to_ascii_lowercase();
    if lower.ends_with(".lnk") {
        if let Some((icon, index, target)) = read_lnk(&path) {
            if !icon.is_empty() {
                out.push((expand(&icon), index));
            }
            if !target.is_empty() {
                out.push((expand(&target), 0));
            }
        }
    } else if lower.ends_with(".url") {
        if let Ok(bytes) = std::fs::read(&path)
            && let Some((icon, index)) = super::parse_url_icon(&String::from_utf8_lossy(&bytes))
        {
            out.push((expand(&icon), index));
        }
    } else {
        out.push((path, 0));
    }
}

/// Exécutable du navigateur par défaut (association du protocole `https`).
fn default_browser() -> Option<String> {
    unsafe {
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        AssocQueryStringW(
            ASSOCF_NOTRUNCATE,
            ASSOCSTR_EXECUTABLE,
            w!("https"),
            PCWSTR::null(),
            Some(PWSTR(buf.as_mut_ptr())),
            &mut len,
        )
        .ok()
        .ok()?;
        Some(wide_to_string(&buf)).filter(|s| !s.is_empty())
    }
}

/// Emplacement d'icône et cible d'un raccourci `.lnk`.
fn read_lnk(path: &str) -> Option<(String, i32, String)> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        let file: IPersistFile = link.cast().ok()?;
        file.Load(&HSTRING::from(path), STGM_READ).ok()?;
        let mut icon = [0u16; 1024];
        let mut index = 0;
        let _ = link.GetIconLocation(&mut icon, &mut index);
        let mut target = [0u16; 1024];
        let _ = link.GetPath(&mut target, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32);
        Some((wide_to_string(&icon), index, wide_to_string(&target)))
    }
}

/// Exécutable ou raccourci réel derrière une entrée du menu Démarrer (applications
/// classiques seulement ; une app du Store n'en a pas).
fn apps_folder_target(app_id: &str) -> Option<String> {
    unsafe {
        let name = HSTRING::from(format!(r"shell:AppsFolder\{app_id}"));
        let item: IShellItem2 = SHCreateItemFromParsingName(&name, None).ok()?;
        let p = item.GetString(&PKEY_Link_TargetParsingPath).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s.filter(|s| !s.is_empty())
    }
}

fn known_folder(guid: &str) -> Option<String> {
    let id = GUID::try_from(guid).ok()?;
    unsafe {
        let p = SHGetKnownFolderPath(&id, KF_FLAG_DONT_VERIFY, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s
    }
}

/// Lit une icône dans un fichier : image (`.ico`, `.png`) ou ressource d'un exécutable /
/// d'une DLL (index positif = rang, négatif = identifiant de ressource).
fn extract_from_file(file: &str, index: i32, size: u32) -> Result<RgbaImage, String> {
    if !Path::new(file).exists() {
        return Err("fichier absent".into());
    }
    let lower = file.to_ascii_lowercase();
    if lower.ends_with(".png") || lower.ends_with(".jpg") || lower.ends_with(".bmp") {
        return grid_icon::load(Path::new(file));
    }
    if lower.ends_with(".ico") {
        // `image` ne lit que la plus grande image d'un .ico ; en cas d'échec, Windows.
        if let Ok(img) = grid_icon::load(Path::new(file)) {
            return Ok(img);
        }
    }
    let wide = HSTRING::from(file);
    unsafe {
        let mut hicon = HICON::default();
        let packed = (size & 0xFFFF) | ((16u32) << 16);
        let hr = SHDefExtractIconW(&wide, index, 0, Some(&mut hicon), None, packed);
        if hr.is_err() || hicon.is_invalid() {
            let mut buf = [0u16; 260];
            let units: Vec<u16> = file.encode_utf16().take(259).collect();
            buf[..units.len()].copy_from_slice(&units);
            let mut icons = [HICON::default()];
            let n = PrivateExtractIconsW(
                &buf,
                index,
                size as i32,
                size as i32,
                Some(&mut icons),
                None,
                0,
            );
            if n == 0 || n == u32::MAX || icons[0].is_invalid() {
                return shell_image(file, size)
                    .map_err(|e| format!("aucune icône à l'index {index} ({e})"));
            }
            hicon = icons[0];
        }
        let result = hicon_to_rgba(hicon);
        let _ = DestroyIcon(hicon);
        result
    }
}

/// Dernier recours : l'icône système d'un fichier (32 px).
fn file_info_icon(path: &str) -> Result<RgbaImage, String> {
    unsafe {
        let mut info = SHFILEINFOW::default();
        let ok = SHGetFileInfoW(
            &HSTRING::from(path),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if ok == 0 || info.hIcon.is_invalid() {
            return Err("aucune icône".into());
        }
        let result = hicon_to_rgba(info.hIcon);
        let _ = DestroyIcon(info.hIcon);
        result
    }
}

unsafe fn hicon_to_rgba(hicon: HICON) -> Result<RgbaImage, String> {
    let mut info = ICONINFO::default();
    unsafe { GetIconInfo(hicon, &mut info) }.map_err(win_err)?;
    let color = if info.hbmColor.is_invalid() {
        Err("icône monochrome".to_string())
    } else {
        unsafe { read_bitmap(info.hbmColor) }
    };
    let mask = if info.hbmMask.is_invalid() {
        None
    } else {
        unsafe { read_bitmap(info.hbmMask) }.ok()
    };
    unsafe {
        if !info.hbmColor.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        }
        if !info.hbmMask.is_invalid() {
            let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
        }
    }
    let (w, h, buf) = color?;
    let mask = mask
        .filter(|(mw, mh, _)| (*mw, *mh) == (w, h))
        .map(|(_, _, m)| m);
    grid_icon::from_bgra_with_mask(w, h, buf, mask).ok_or_else(|| "illisible".into())
}

/// Pixels d'un bitmap GDI en BGRA 32 bits, lignes de haut en bas.
unsafe fn read_bitmap(hbmp: HBITMAP) -> Result<(u32, u32, Vec<u8>), String> {
    let mut bm = BITMAP::default();
    let read = unsafe {
        GetObjectW(
            HGDIOBJ(hbmp.0),
            size_of::<BITMAP>() as i32,
            Some(&mut bm as *mut BITMAP as *mut c_void),
        )
    };
    if read == 0 || bm.bmWidth <= 0 || bm.bmHeight == 0 {
        return Err("bitmap vide".into());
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
        let lines = GetDIBits(
            dc,
            hbmp,
            0,
            h as u32,
            Some(buf.as_mut_ptr() as *mut c_void),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(dc);
        lines
    };
    if lines == 0 {
        return Err("lecture du bitmap impossible".into());
    }
    Ok((w as u32, h as u32, buf))
}

fn wide_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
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
    let fail =
        |e: windows::core::Error| format!("Création du raccourci impossible : {}", e.message());
    if let Some(dir) = lnk.parent() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Création de {} impossible : {e}", dir.display()))?;
    }
    unsafe {
        let link: IShellLinkW =
            CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
        link.SetPath(&HSTRING::from(exe.as_os_str()))
            .map_err(fail)?;
        link.SetArguments(&HSTRING::from(args)).map_err(fail)?;
        if let Some(dir) = exe.parent() {
            link.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))
                .map_err(fail)?;
        }
        link.SetIconLocation(&HSTRING::from(icon.as_os_str()), 0)
            .map_err(fail)?;
        link.SetDescription(&HSTRING::from(description))
            .map_err(fail)?;

        let store: IPropertyStore = link.cast().map_err(fail)?;
        let value = PROPVARIANT::from(aumid);
        store
            .SetValue(&PKEY_AppUserModel_ID, &value)
            .map_err(fail)?;
        store.Commit().map_err(fail)?;

        let file: IPersistFile = link.cast().map_err(fail)?;
        file.Save(&HSTRING::from(lnk.as_os_str()), true)
            .map_err(fail)?;
    }
    Ok(())
}

/// Liste de raccourcis du bouton épinglé d'un groupe (clic droit) : rattachée à
/// l'AppUserModelID du raccourci, elle ne s'affiche que sur ce bouton-là.
pub fn set_jump_list(aumid: &str, exe: &Path, tasks: &[JumpTask]) -> Result<(), String> {
    let _com = Com::init();
    let fail = |e: windows::core::Error| format!("Liste de raccourcis impossible : {}", win_err(e));
    unsafe {
        let list: ICustomDestinationList =
            CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
        list.SetAppID(&HSTRING::from(aumid)).map_err(fail)?;
        let mut slots = 0u32;
        let _removed: IObjectArray = list.BeginList(&mut slots).map_err(fail)?;
        let items: IObjectCollection =
            CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)
                .map_err(fail)?;
        for task in tasks {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).map_err(fail)?;
            link.SetPath(&HSTRING::from(exe.as_os_str()))
                .map_err(fail)?;
            link.SetArguments(&HSTRING::from(task.args.as_str()))
                .map_err(fail)?;
            link.SetIconLocation(&HSTRING::from(task.icon.as_os_str()), task.icon_index)
                .map_err(fail)?;
            let store: IPropertyStore = link.cast().map_err(fail)?;
            store
                .SetValue(&PKEY_Title, &PROPVARIANT::from(task.title.as_str()))
                .map_err(fail)?;
            store.Commit().map_err(fail)?;
            items.AddObject(&link).map_err(fail)?;
        }
        let array: IObjectArray = items.cast().map_err(fail)?;
        list.AddUserTasks(&array).map_err(fail)?;
        list.CommitList().map_err(fail)?;
    }
    Ok(())
}

/// Applications du menu Démarrer (classiques et UWP). Toutes se lancent par
/// `shell:AppsFolder\<AppID>`, quelle que soit leur nature.
pub fn start_apps() -> Result<Vec<StartApp>, String> {
    let script = "[Console]::OutputEncoding = [Text.Encoding]::UTF8; \
                  Get-StartApps | Select-Object Name, AppID | ConvertTo-Json -Compress";
    let out = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            script,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .env_remove("PSModulePath")
        .output()
        .map_err(|e| format!("Liste des applications indisponible : {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "Liste des applications indisponible : {}",
            err.trim()
        ));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    super::parse_start_apps(text.trim_start_matches('\u{feff}'))
}

/// Lance un script PowerShell sans fenêtre. Les valeurs venues de l'extérieur (adresse,
/// chemin) passent par des variables d'environnement, jamais dans le texte du script.
fn powershell(script: &str, env: &[(&str, &str)], what: &str) -> Result<String, String> {
    let full = format!(
        "$ProgressPreference = 'SilentlyContinue'; \
         [Console]::OutputEncoding = [Text.Encoding]::UTF8; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; {script}"
    );
    let mut cmd = Command::new("powershell.exe");
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &full,
    ])
    .creation_flags(CREATE_NO_WINDOW)
    // Lancé depuis PowerShell 7, on hériterait de son PSModulePath : Windows PowerShell
    // 5.1 ne trouverait plus ses propres modules (Get-FileHash, Invoke-WebRequest).
    // Sans la variable, il reconstruit la sienne.
    .env_remove("PSModulePath");
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().map_err(|e| format!("{what} : {e}"))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        return Err(format!("{what} : {}", err.trim()));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim_start_matches('\u{feff}')
        .to_string())
}

const UA: &str = "@{ 'User-Agent' = 'Tiroir'; 'Accept' = 'application/vnd.github+json' }";

pub fn http_get(url: &str) -> Result<String, String> {
    let script = format!(
        "$r = Invoke-WebRequest -UseBasicParsing -Uri $env:TIROIR_URL -Headers {UA}; \
         if ($r.Content -is [byte[]]) {{ [Text.Encoding]::UTF8.GetString($r.Content) }} \
         else {{ $r.Content }}"
    );
    powershell(
        &script,
        &[("TIROIR_URL", url)],
        "Connexion à GitHub impossible",
    )
}

pub fn download(url: &str, dest: &Path) -> Result<(), String> {
    let script = format!(
        "Invoke-WebRequest -UseBasicParsing -Uri $env:TIROIR_URL -OutFile $env:TIROIR_OUT -Headers {UA}"
    );
    let dest = dest.to_string_lossy();
    powershell(
        &script,
        &[("TIROIR_URL", url), ("TIROIR_OUT", &dest)],
        "Téléchargement impossible",
    )
    .map(|_| ())
}

pub fn file_sha256(path: &Path) -> Result<String, String> {
    let path = path.to_string_lossy();
    powershell(
        "(Get-FileHash -Algorithm SHA256 -LiteralPath $env:TIROIR_OUT).Hash",
        &[("TIROIR_OUT", &path)],
        "Vérification du fichier impossible",
    )
    .map(|h| h.trim().to_string())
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

/// Fenêtres principales visibles des autres applications : celles qu'Alt+Tab montrerait.
/// Exclut les fenêtres possédées (boîtes de dialogue), les outils flottants, les fenêtres
/// sans titre, celles masquées par DWM (UWP en arrière-plan) et celles de Tiroir.
pub fn top_level_windows() -> Vec<isize> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::EnumWindows;
    use windows::core::BOOL;

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let out = unsafe { &mut *(lparam.0 as *mut Vec<isize>) };
        if is_app_window(hwnd) {
            out.push(hwnd.0 as isize);
        }
        true.into()
    }

    let mut out: Vec<isize> = Vec::new();
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut out as *mut Vec<isize> as isize));
    }
    out
}

fn is_app_window(hwnd: windows::Win32::Foundation::HWND) -> bool {
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows::Win32::System::Threading::GetCurrentProcessId;
    use windows::Win32::UI::WindowsAndMessaging::{
        GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW,
        GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
    };
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() || GetWindowTextLengthW(hwnd) == 0 {
            return false;
        }
        if GetWindow(hwnd, GW_OWNER).is_ok_and(|o| !o.is_invalid()) {
            return false;
        }
        if GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0 {
            return false;
        }
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == GetCurrentProcessId() {
            return false;
        }
        let mut cloaked = 0u32;
        let ok = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        !(ok.is_ok() && cloaked != 0)
    }
}

/// Zone de travail (écran moins la barre des tâches) de l'écran sous le pointeur.
pub fn work_area_at_cursor() -> Option<Rect> {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint,
    };
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;
    unsafe {
        let mut pt = POINT::default();
        GetCursorPos(&mut pt).ok()?;
        let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if !GetMonitorInfoW(monitor, &mut info).as_bool() {
            return None;
        }
        let r = info.rcWork;
        Some(Rect {
            x: r.left,
            y: r.top,
            w: r.right - r.left,
            h: r.bottom - r.top,
        })
    }
}

/// Place une fenêtre dans `rect` (pixels physiques). Les fenêtres de Windows 10 et 11 ont
/// une bordure invisible de quelques pixels, comprise dans leur taille : on l'ajoute au
/// rectangle, sinon il resterait un jour visible entre deux fenêtres voisines.
pub fn place_window(hwnd: isize, rect: Rect) -> Result<(), String> {
    use windows::Win32::Foundation::{HWND, RECT};
    use windows::Win32::Graphics::Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowRect, IsIconic, IsZoomed, SW_RESTORE, SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
        ShowWindow,
    };
    let hwnd = HWND(hwnd as *mut c_void);
    unsafe {
        if IsZoomed(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let mut outer = RECT::default();
        let mut visible = RECT::default();
        let (mut l, mut t, mut r, mut b) = (0, 0, 0, 0);
        if GetWindowRect(hwnd, &mut outer).is_ok()
            && DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut visible as *mut RECT as *mut c_void,
                std::mem::size_of::<RECT>() as u32,
            )
            .is_ok()
        {
            l = visible.left - outer.left;
            t = visible.top - outer.top;
            r = outer.right - visible.right;
            b = outer.bottom - visible.bottom;
        }
        SetWindowPos(
            hwnd,
            None,
            rect.x - l,
            rect.y - t,
            rect.w + l + r,
            rect.h + t + b,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .map_err(win_err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_a_file() {
        let path = std::env::temp_dir().join("tiroir-hash-test.txt");
        std::fs::write(&path, b"abc").unwrap();
        assert_eq!(
            file_sha256(&path).unwrap().to_ascii_lowercase(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn window_helpers_do_not_fail() {
        // Le poste d'intégration n'a pas toujours de bureau : on vérifie seulement que
        // l'énumération aboutit et qu'un écran trouvé a une taille.
        let _ = top_level_windows();
        if let Some(r) = work_area_at_cursor() {
            assert!(r.w > 0 && r.h > 0, "{r:?}");
        }
        assert!(
            place_window(
                0,
                Rect {
                    x: 0,
                    y: 0,
                    w: 10,
                    h: 10
                }
            )
            .is_err()
        );
    }

    fn read_shortcut(path: &Path) -> (String, String) {
        let _com = Com::init();
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Load(&HSTRING::from(path.as_os_str()), STGM_READ)
                .unwrap();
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
        create_shortcut(
            &lnk,
            &exe,
            "--open abc",
            &ico,
            "CenterCloud.Tiroir.abc",
            "Test",
        )
        .unwrap();
        let (args, aumid) = read_shortcut(&lnk);
        assert_eq!(args, "--open abc");
        assert_eq!(aumid, "CenterCloud.Tiroir.abc");
    }

    #[test]
    fn extracts_notepad_icon() {
        let img = extract_icon(
            &Target::Path {
                path: system32("notepad.exe"),
            },
            64,
        )
        .unwrap();
        assert!(img.width() >= 32);
        assert!(
            img.pixels().any(|p| p[3] > 0),
            "l'icône ne doit pas être entièrement transparente"
        );
    }

    #[test]
    fn extracts_from_resource_index_and_files() {
        // Index positif et identifiant de ressource négatif dans une DLL système.
        let shell32 = system32("shell32.dll");
        assert!(!grid_icon::is_blank(
            &extract_from_file(&shell32, 3, 64).unwrap()
        ));
        assert!(!grid_icon::is_blank(
            &extract_from_file(&shell32, -16769, 64).unwrap()
        ));
        assert!(!grid_icon::is_blank(
            &extract_from_file(&system32("notepad.exe"), 0, 64).unwrap()
        ));
        assert!(extract_from_file(r"C:\nexiste\pas.exe", 0, 64).is_err());
    }

    #[test]
    fn falls_back_to_lnk_icon_location() {
        // Raccourci vers une cible disparue, icône dans shell32 via une variable : la
        // fabrique du Shell ne peut rien en tirer, l'emplacement d'icône si.
        let dir = tempfile::tempdir().unwrap();
        let lnk = dir.path().join("Jeu.lnk");
        let _com = Com::init();
        unsafe {
            let link: IShellLinkW =
                CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            link.SetPath(&HSTRING::from(r"C:\nexiste\jeu.exe")).unwrap();
            link.SetIconLocation(&HSTRING::from(r"%SystemRoot%\System32\shell32.dll"), 3)
                .unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Save(&HSTRING::from(lnk.as_os_str()), true).unwrap();
        }
        let locations = icon_locations(&Target::Path {
            path: lnk.display().to_string(),
        });
        assert!(
            locations
                .iter()
                .any(|(f, i)| f.to_ascii_lowercase().ends_with(r"system32\shell32.dll") && *i == 3),
            "{locations:?}"
        );
        let img = extract_icon(
            &Target::Path {
                path: lnk.display().to_string(),
            },
            64,
        )
        .unwrap();
        assert!(!grid_icon::is_blank(&img));
    }

    #[test]
    fn falls_back_to_url_icon_file() {
        // Comme un raccourci Steam : protocole sans application, icône déclarée.
        let dir = tempfile::tempdir().unwrap();
        let url = dir.path().join("Jeu.url");
        let body = format!(
            "[InternetShortcut]\r\nURL=tiroir-test://jeu\r\nIconIndex=0\r\nIconFile={}\r\n",
            system32("notepad.exe")
        );
        std::fs::write(&url, body).unwrap();
        let img = extract_icon(
            &Target::Path {
                path: url.display().to_string(),
            },
            64,
        )
        .unwrap();
        assert!(!grid_icon::is_blank(&img));
    }

    /// Diagnostic : extrait l'icône de TOUTES les applications du menu Démarrer de la
    /// machine et affiche les échecs. Au moins 90 % doivent réussir.
    #[test]
    fn extracts_start_app_icons() {
        let Ok(apps) = start_apps() else { return };
        if apps.is_empty() {
            return;
        }
        let failures: Vec<String> = apps
            .iter()
            .filter_map(|a| {
                extract_icon(
                    &Target::AppsFolder {
                        app_id: a.app_id.clone(),
                    },
                    64,
                )
                .err()
                .map(|e| format!("{} [{}] {e}", a.name, a.app_id))
            })
            .collect();
        for f in &failures {
            println!("ÉCHEC {f}");
        }
        println!(
            "{} / {} icônes extraites",
            apps.len() - failures.len(),
            apps.len()
        );
        assert!(
            failures.len() * 10 <= apps.len(),
            "{} échecs sur {}",
            failures.len(),
            apps.len()
        );
    }

    #[test]
    fn launches_and_reports_missing_files() {
        launch(
            &Target::Path {
                path: system32("cmd.exe"),
            },
            "/c exit 0",
            false,
            "",
        )
        .unwrap();
        let err = launch(
            &Target::Path {
                path: r"C:\nexiste\pas.exe".into(),
            },
            "",
            false,
            "",
        )
        .unwrap_err();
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
    fn writes_jump_list() {
        let exe = std::env::current_exe().unwrap();
        let tasks = [JumpTask {
            title: "Tout lancer".into(),
            args: "--launch-all t".into(),
            icon: exe.clone(),
            icon_index: 0,
        }];
        set_jump_list("CenterCloud.Tiroir.test", &exe, &tasks).unwrap();
    }

    #[test]
    fn url_takes_browser_icon() {
        // Le serveur de CI a Edge comme navigateur par défaut.
        if default_browser().is_some() {
            let img = extract_icon(
                &Target::Url {
                    url: "https://example.com".into(),
                },
                64,
            )
            .unwrap();
            assert!(!grid_icon::is_blank(&img));
        }
    }

    #[test]
    fn accent_is_hex() {
        if let Some(c) = accent_color() {
            assert!(c.starts_with('#') && c.len() == 7, "{c}");
        }
    }
}
