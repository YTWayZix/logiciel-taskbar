//! Import des groupes d'autres lanceurs : Taskbar Groups (`config\<Nom>\ObjectData.xml`)
//! et AppGroup (`appgroups.json`, ou sa sauvegarde `.agz`, un zip qui le contient).
//!
//! Formats relevés dans le code source des deux projets (Category.cs / ProgramShortcut.cs,
//! JsonConfigHelper.cs / BackupHelper.cs). Parseurs purs, testés partout.

use std::io::Read;
use std::path::Path;

use crate::model::{AppEntry, Group, HeaderPosition, Target, fallback_name, new_id};

/// Lit un fichier ou un dossier et rend les groupes trouvés (nouveaux identifiants).
pub fn read_source(path: &Path) -> Result<Vec<Group>, String> {
    if path.is_dir() {
        return read_dir(path);
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let read = || {
        std::fs::read(path).map_err(|e| format!("Lecture de {} impossible : {e}", path.display()))
    };
    match ext.as_str() {
        "xml" => Ok(vec![parse_tbg(&text(&read()?))?]),
        "json" => parse_appgroup(&text(&read()?)),
        "agz" | "zip" => parse_appgroup(&text(&agz_json(&read()?)?)),
        _ => Err("Choisissez un fichier ObjectData.xml (Taskbar Groups), appgroups.json ou .agz (AppGroup), ou leur dossier.".into()),
    }
}

fn read_dir(dir: &Path) -> Result<Vec<Group>, String> {
    let json = dir.join("appgroups.json");
    if json.is_file() {
        return read_source(&json);
    }
    // Taskbar Groups : le dossier « config » (un sous-dossier par groupe), son parent, ou
    // directement le dossier d'un groupe.
    let mut groups = Vec::new();
    for base in [dir.to_path_buf(), dir.join("config")] {
        if base.join("ObjectData.xml").is_file() {
            groups.extend(
                read_source(&base.join("ObjectData.xml"))
                    .into_iter()
                    .flatten(),
            );
        }
        if let Ok(entries) = std::fs::read_dir(&base) {
            let mut subs: Vec<_> = entries
                .flatten()
                .map(|e| e.path().join("ObjectData.xml"))
                .filter(|p| p.is_file())
                .collect();
            subs.sort();
            for xml in subs {
                groups.extend(read_source(&xml).into_iter().flatten());
            }
        }
    }
    if groups.is_empty() {
        Err("Aucun groupe Taskbar Groups ou AppGroup dans ce dossier.".into())
    } else {
        Ok(groups)
    }
}

fn text(bytes: &[u8]) -> String {
    // XmlSerializer écrit de l'UTF-8 avec BOM ; on tolère aussi l'UTF-16.
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    String::from_utf8_lossy(bytes)
        .trim_start_matches('\u{feff}')
        .to_string()
}

fn agz_json(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes))
        .map_err(|e| format!("Sauvegarde AppGroup illisible : {e}"))?;
    let mut file = zip
        .by_name("appgroups.json")
        .map_err(|_| "Cette archive ne contient pas appgroups.json.".to_string())?;
    let mut out = Vec::new();
    file.read_to_end(&mut out).map_err(|e| e.to_string())?;
    Ok(out)
}

fn entry(name: &str, target: Target, args: &str, work_dir: &str) -> AppEntry {
    let name = name.trim();
    AppEntry {
        id: new_id(),
        name: if name.is_empty() {
            fallback_name(&target)
        } else {
            name.to_string()
        },
        target,
        args: args.trim().to_string(),
        admin: false,
        work_dir: work_dir.trim().to_string(),
        launches: 0,
    }
}

/// Cible d'un chemin venu d'ailleurs : `shell:AppsFolder\…` devient une app du menu Démarrer.
fn target_of(path: &str, is_store_app: bool) -> Target {
    let path = path.trim();
    let lower = path.to_ascii_lowercase();
    for prefix in [
        "shell:appsfolder\\",
        "shell:::{4234d49b-0245-4df3-b780-3893943456e1}\\",
    ] {
        if lower.starts_with(prefix) {
            return Target::AppsFolder {
                app_id: path[prefix.len()..].to_string(),
            };
        }
    }
    if is_store_app {
        Target::AppsFolder {
            app_id: path.to_string(),
        }
    } else {
        Target::Path {
            path: path.to_string(),
        }
    }
}

// ---------- Taskbar Groups ----------

pub fn parse_tbg(xml: &str) -> Result<Group, String> {
    let name = tag_text(xml, "Name")
        .filter(|n| !n.trim().is_empty())
        .ok_or("Fichier Taskbar Groups illisible (pas de <Name>).")?;
    let mut group = Group::new(name.trim());
    if let Some(w) = tag_text(xml, "Width").and_then(|w| w.trim().parse::<u8>().ok()) {
        group.columns = w.clamp(crate::model::MIN_COLUMNS, crate::model::MAX_COLUMNS);
    }
    let list = tag_blocks(xml, "ShortcutList")
        .into_iter()
        .next()
        .unwrap_or_default();
    for sc in tag_blocks(list, "ProgramShortcut") {
        let Some(path) = tag_text(sc, "FilePath").filter(|p| !p.trim().is_empty()) else {
            continue;
        };
        let store_app =
            tag_text(sc, "isWindowsApp").is_some_and(|v| v.trim().eq_ignore_ascii_case("true"));
        // Par défaut, Taskbar Groups inscrit son propre exécutable comme dossier de travail.
        let dir = tag_text(sc, "WorkingDirectory").unwrap_or_default();
        let dir = if dir.to_ascii_lowercase().ends_with(".exe") || store_app {
            String::new()
        } else {
            dir
        };
        let target = target_of(&path, store_app);
        group.apps.push(entry(
            &tag_text(sc, "name").unwrap_or_default(),
            target,
            &tag_text(sc, "Arguments").unwrap_or_default(),
            &dir,
        ));
    }
    Ok(group)
}

/// Contenus de tous les `<tag>…</tag>` (un `<tag />` compte comme vide).
fn tag_blocks<'a>(xml: &'a str, tag: &str) -> Vec<&'a str> {
    let (open, close) = (format!("<{tag}"), format!("</{tag}>"));
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        // `<Name>` mais pas `<NameX>`.
        if !after.starts_with(['>', ' ', '/', '\t', '\r', '\n']) {
            rest = after;
            continue;
        }
        let Some(gt) = after.find('>') else { break };
        if after[..gt].trim_end().ends_with('/') {
            out.push("");
            rest = &after[gt + 1..];
            continue;
        }
        let body = &after[gt + 1..];
        let Some(end) = body.find(&close) else { break };
        out.push(&body[..end]);
        rest = &body[end + close.len()..];
    }
    out
}

fn tag_text(xml: &str, tag: &str) -> Option<String> {
    tag_blocks(xml, tag).first().map(|t| unescape(t))
}

fn unescape(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

// ---------- AppGroup ----------

pub fn parse_appgroup(json: &str) -> Result<Vec<Group>, String> {
    let root: serde_json::Value =
        serde_json::from_str(json).map_err(|e| format!("Fichier AppGroup illisible : {e}"))?;
    let obj = root.as_object().ok_or("Fichier AppGroup illisible.")?;
    // Clés « 1 », « 2 »… : ordre numérique.
    let mut keyed: Vec<(&String, &serde_json::Value)> = obj.iter().collect();
    keyed.sort_by_key(|(k, _)| k.parse::<u64>().unwrap_or(u64::MAX));
    let mut groups = Vec::new();
    for (_, g) in keyed {
        let Some(name) = g
            .get("groupName")
            .and_then(|v| v.as_str())
            .filter(|n| !n.trim().is_empty())
        else {
            continue;
        };
        let mut group = Group::new(name.trim());
        if let Some(c) = g.get("groupCol").and_then(|v| v.as_u64()) {
            group.columns =
                (c.min(255) as u8).clamp(crate::model::MIN_COLUMNS, crate::model::MAX_COLUMNS);
        }
        if let Some(l) = g.get("showLabels").and_then(|v| v.as_bool()) {
            group.labels = l;
        }
        let header_shown = g
            .get("groupHeader")
            .and_then(|v| v.as_bool())
            .unwrap_or(true);
        let header_pos = g
            .get("headerPosition")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        group.header = if !header_shown {
            HeaderPosition::Hidden
        } else if header_pos.eq_ignore_ascii_case("bottom") {
            HeaderPosition::Bottom
        } else {
            HeaderPosition::Top
        };
        if let Some(paths) = g.get("path").and_then(|v| v.as_object()) {
            for (path, info) in paths {
                let s = |k: &str| {
                    info.get(k)
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string()
                };
                group
                    .apps
                    .push(entry(&s("tooltip"), target_of(path, false), &s("args"), ""));
            }
        }
        groups.push(group);
    }
    if groups.is_empty() {
        Err("Aucun groupe dans ce fichier AppGroup.".into())
    } else {
        Ok(groups)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TBG: &str = "\u{feff}<?xml version=\"1.0\" encoding=\"utf-8\"?>
<Category xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xmlns:xsd=\"http://www.w3.org/2001/XMLSchema\">
  <Name>Jeux &amp; co</Name>
  <ColorString>#1F1F1F</ColorString>
  <allowOpenAll>false</allowOpenAll>
  <ShortcutList>
    <ProgramShortcut>
      <FilePath>C:\\Games\\FiveM\\FiveM.exe</FilePath>
      <isWindowsApp>false</isWindowsApp>
      <name>FiveM</name>
      <Arguments />
      <WorkingDirectory>C:\\Tools\\TaskbarGroups\\Taskbar Groups.exe</WorkingDirectory>
    </ProgramShortcut>
    <ProgramShortcut>
      <FilePath>Microsoft.GamingApp_8wekyb3d8bbwe!Microsoft.Xbox.App</FilePath>
      <isWindowsApp>true</isWindowsApp>
      <name></name>
      <Arguments>-x</Arguments>
      <WorkingDirectory>C:\\Games</WorkingDirectory>
    </ProgramShortcut>
  </ShortcutList>
  <Width>3</Width>
  <Opacity>10</Opacity>
</Category>";

    #[test]
    fn reads_taskbar_groups() {
        let g = parse_tbg(TBG).unwrap();
        assert_eq!(g.name, "Jeux & co");
        assert_eq!(g.columns, 3);
        assert_eq!(g.apps.len(), 2);
        assert_eq!(g.apps[0].name, "FiveM");
        assert_eq!(
            g.apps[0].target,
            Target::Path {
                path: r"C:\Games\FiveM\FiveM.exe".into()
            }
        );
        assert_eq!(
            g.apps[0].work_dir, "",
            "le dossier de travail par défaut (l'exe de TBG) est écarté"
        );
        assert_eq!(
            g.apps[1].target,
            Target::AppsFolder {
                app_id: "Microsoft.GamingApp_8wekyb3d8bbwe!Microsoft.Xbox.App".into()
            }
        );
        assert_eq!(g.apps[1].args, "-x");
        assert!(!g.apps[1].name.is_empty());
        assert!(parse_tbg("<Category></Category>").is_err());
    }

    #[test]
    fn tag_parsing_edge_cases() {
        assert_eq!(tag_blocks("<A /><A>x</A><AB>y</AB>", "A"), vec!["", "x"]);
        assert_eq!(
            tag_text("<Name>a &lt;b&gt;</Name>", "Name").unwrap(),
            "a <b>"
        );
    }

    const APPGROUP: &str = r#"{
      "2": { "groupName": "Deux", "groupHeader": false, "groupCol": 2, "showLabels": false,
             "path": { "shell:AppsFolder\\Microsoft.WindowsCalculator_8wekyb3d8bbwe!App": { "tooltip": "Calc", "args": "", "icon": "" } } },
      "1": { "groupName": "Travail", "groupHeader": true, "headerPosition": "Bottom", "groupCol": 12, "showLabels": true,
             "path": {
               "C:\\Program Files\\Notepad++\\notepad++.exe": { "tooltip": "", "args": "-multiInst", "icon": "x" },
               "C:\\Users\\a\\Desktop\\Roblox Player.lnk": { "tooltip": "Roblox", "args": "", "icon": "" }
             } },
      "3": { "groupName": "  " }
    }"#;

    #[test]
    fn reads_appgroup_in_numeric_order() {
        let groups = parse_appgroup(APPGROUP).unwrap();
        let names: Vec<_> = groups.iter().map(|g| g.name.as_str()).collect();
        assert_eq!(names, ["Travail", "Deux"]);
        let work = &groups[0];
        assert_eq!(work.columns, crate::model::MAX_COLUMNS);
        assert_eq!(work.header, HeaderPosition::Bottom);
        assert_eq!(work.apps[0].name, "notepad++");
        assert_eq!(work.apps[0].args, "-multiInst");
        assert_eq!(
            work.apps[1].name, "Roblox",
            "l'ordre du fichier est conservé"
        );
        let two = &groups[1];
        assert_eq!(two.header, HeaderPosition::Hidden);
        assert!(!two.labels);
        assert_eq!(
            two.apps[0].target,
            Target::AppsFolder {
                app_id: "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App".into()
            }
        );
        assert!(parse_appgroup("{}").is_err());
        assert!(parse_appgroup("pas du json").is_err());
    }

    #[test]
    fn reads_agz_and_folders() {
        use std::io::Write;
        let dir = tempfile::tempdir().unwrap();
        let agz = dir.path().join("AppGroup_Backup.agz");
        {
            let mut zip = zip::ZipWriter::new(std::fs::File::create(&agz).unwrap());
            zip.start_file("appgroups.json", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(APPGROUP.as_bytes()).unwrap();
            zip.finish().unwrap();
        }
        assert_eq!(read_source(&agz).unwrap().len(), 2);

        let config = dir.path().join("tbg").join("config");
        for name in ["B", "A"] {
            std::fs::create_dir_all(config.join(name)).unwrap();
            std::fs::write(
                config.join(name).join("ObjectData.xml"),
                TBG.replace("Jeux &amp; co", name),
            )
            .unwrap();
        }
        // Le dossier de Taskbar Groups (parent de config) comme le dossier config lui-même.
        for d in [dir.path().join("tbg"), config.clone()] {
            let names: Vec<_> = read_source(&d)
                .unwrap()
                .into_iter()
                .map(|g| g.name)
                .collect();
            assert_eq!(names, ["A", "B"]);
        }
        assert!(read_source(dir.path()).is_err());
    }
}
