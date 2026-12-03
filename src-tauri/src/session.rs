//! Mode session : après « Tout lancer », les fenêtres qui viennent d'apparaître sont
//! disposées côte à côte ou en grille sur l'écran où se trouve le pointeur.
//!
//! On ne peut pas relier une fenêtre à l'application qui l'a lancée : un lanceur (Steam,
//! Battle.net, FiveM) ouvre la vraie fenêtre depuis un autre processus, et une application
//! UWP n'a pas de processus à nous rendre. On compare donc les fenêtres visibles avant et
//! après le lancement. Une application déjà ouverte ne crée pas de nouvelle fenêtre : elle
//! n'est pas déplacée.

use std::collections::HashSet;
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use crate::model::Arrange;
use crate::platform::{self, Rect};
use crate::state::append_log;

/// Espace entre deux fenêtres et avec le bord de l'écran.
pub const GAP: i32 = 8;
/// Au-delà, on dispose ce qui est arrivé, même si toutes les apps ne sont pas là.
const WAIT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(250);
/// Temps sans nouvelle fenêtre avant de disposer : laisse passer les écrans de démarrage.
const SETTLE: Duration = Duration::from_millis(2000);

/// Découpe la zone de travail en `n` cases. Pur.
/// Grille : autant de colonnes que la racine carrée l'exige ; la dernière rangée, si elle
/// est incomplète, s'étire sur toute la largeur plutôt que de laisser un trou.
pub fn tile(area: Rect, n: usize, mode: Arrange) -> Vec<Rect> {
    if n == 0 || mode == Arrange::Off {
        return Vec::new();
    }
    let cols = match mode {
        Arrange::Columns => n,
        _ => (n as f64).sqrt().ceil() as usize,
    };
    let rows = n.div_ceil(cols);
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let row = i / cols;
        let in_row = if row == rows - 1 {
            n - row * cols
        } else {
            cols
        };
        let col = i % cols;
        let (x, w) = split(area.x, area.w, in_row, col);
        let (y, h) = split(area.y, area.h, rows, row);
        out.push(Rect { x, y, w, h });
    }
    out
}

/// Position et taille de la case `index` sur `count`, la dernière absorbant les arrondis.
fn split(start: i32, len: i32, count: usize, index: usize) -> (i32, i32) {
    let count = count as i32;
    let index = index as i32;
    let cell = ((len - GAP * (count + 1)) / count).max(1);
    let pos = start + GAP + index * (cell + GAP);
    let size = if index == count - 1 {
        start + len - GAP - pos
    } else {
        cell
    };
    (pos, size.max(1))
}

/// Fenêtres présentes avant le lancement, et écran visé.
pub struct Before {
    windows: HashSet<isize>,
    area: Option<Rect>,
}

pub fn snapshot() -> Before {
    Before {
        windows: platform::top_level_windows().into_iter().collect(),
        area: platform::work_area_at_cursor(),
    }
}

/// Attend les nouvelles fenêtres puis les dispose, dans un fil à part : « Tout lancer »
/// rend la main tout de suite.
pub fn arrange_later(before: Before, expected: usize, mode: Arrange, log: PathBuf) {
    if expected == 0 || mode == Arrange::Off {
        return;
    }
    thread::spawn(move || {
        if let Err(e) = arrange(before, expected, mode) {
            append_log(&log, &format!("Disposition des fenêtres : {e}"));
        }
    });
}

fn arrange(before: Before, expected: usize, mode: Arrange) -> Result<(), String> {
    let area = before.area.ok_or("écran introuvable")?;
    let start = Instant::now();
    let mut last_change = start;
    let mut found: Vec<isize> = Vec::new();
    loop {
        thread::sleep(POLL);
        let now: Vec<isize> = platform::top_level_windows();
        // Un écran de démarrage qui se ferme sort de la liste.
        let len = found.len();
        found.retain(|w| now.contains(w));
        for w in now {
            if !before.windows.contains(&w) && !found.contains(&w) {
                found.push(w);
            }
        }
        if found.len() != len {
            last_change = Instant::now();
        }
        let settled = last_change.elapsed() >= SETTLE;
        if (found.len() >= expected && settled) || start.elapsed() >= WAIT {
            break;
        }
    }
    if found.is_empty() {
        return Err("aucune nouvelle fenêtre (applications déjà ouvertes ?)".into());
    }
    let errors: Vec<String> = found
        .iter()
        .zip(tile(area, found.len(), mode))
        .filter_map(|(w, r)| platform::place_window(*w, r).err())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join(" ; "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0,
        y: 0,
        w: 1920,
        h: 1040,
    };

    fn inside(r: &Rect) -> bool {
        r.x >= SCREEN.x && r.y >= SCREEN.y && r.x + r.w <= SCREEN.w && r.y + r.h <= SCREEN.h
    }

    #[test]
    fn columns_split_width_and_keep_height() {
        let t = tile(SCREEN, 3, Arrange::Columns);
        assert_eq!(t.len(), 3);
        assert!(t.iter().all(|r| r.y == GAP && r.h == SCREEN.h - 2 * GAP));
        assert_eq!(t[0].x, GAP);
        assert_eq!(
            t[2].x + t[2].w,
            SCREEN.w - GAP,
            "la dernière touche le bord"
        );
        assert_eq!(t[1].x, t[0].x + t[0].w + GAP);
        assert!(t.iter().all(inside));
    }

    #[test]
    fn grid_stretches_incomplete_last_row() {
        let t = tile(SCREEN, 3, Arrange::Grid);
        // 2 colonnes, 2 rangées : la 3e fenêtre prend toute la largeur en bas.
        assert_eq!(t[0].y, t[1].y);
        assert_eq!(t[2].x, GAP);
        assert_eq!(t[2].w, SCREEN.w - 2 * GAP);
        assert!(t[2].y > t[0].y);
        assert!(t.iter().all(inside));
        let t = tile(SCREEN, 4, Arrange::Grid);
        assert_eq!(t[0].w, t[1].w);
        assert_eq!(t[3].x + t[3].w, SCREEN.w - GAP);
        assert_eq!(t[3].y + t[3].h, SCREEN.h - GAP);
    }

    #[test]
    fn nothing_to_place() {
        assert!(tile(SCREEN, 0, Arrange::Grid).is_empty());
        assert!(tile(SCREEN, 3, Arrange::Off).is_empty());
        let one = tile(SCREEN, 1, Arrange::Grid);
        assert_eq!(
            one,
            vec![Rect {
                x: GAP,
                y: GAP,
                w: SCREEN.w - 2 * GAP,
                h: SCREEN.h - 2 * GAP
            }]
        );
    }

    #[test]
    fn offset_screen() {
        // Second écran à gauche du principal : coordonnées négatives.
        let area = Rect {
            x: -1280,
            y: 0,
            w: 1280,
            h: 984,
        };
        let t = tile(area, 2, Arrange::Columns);
        assert_eq!(t[0].x, -1280 + GAP);
        assert_eq!(t[1].x + t[1].w, -GAP);
    }
}
