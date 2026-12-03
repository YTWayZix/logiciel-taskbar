//! Taille et position de la popup. Pur : aucun appel système.
//!
//! ⚠️ Les dimensions des cellules doivent rester égales aux variables CSS de
//! `src/popup/popup.css` (`--cell-w`, `--cell-h`, `--cell-h-compact`, `--gap`, `--pad`,
//! `--header-h`). Sinon la grille déborde ou flotte dans une fenêtre trop grande.

use crate::model::{Group, HeaderPosition, Layout};

pub const CELL_W: f64 = 84.0;
pub const CELL_H: f64 = 84.0;
pub const CELL_H_COMPACT: f64 = 60.0;
/// Disposition « liste » : une ligne par app, icône à gauche, nom à droite.
pub const ROW_W: f64 = 220.0;
pub const ROW_H: f64 = 44.0;
pub const GAP: f64 = 4.0;
pub const PAD: f64 = 12.0;
pub const HEADER_H: f64 = 36.0;
pub const EMPTY_W: f64 = 260.0;
pub const EMPTY_H: f64 = 120.0;
pub const MIN_W_WITH_HEADER: f64 = 180.0;
/// Marge entre la popup et la barre des tâches, en pixels logiques.
pub const MARGIN: f64 = 10.0;
/// En deçà de cette distance du bord de la barre, on considère que le clic vient d'elle.
const TASKBAR_ZONE: f64 = 64.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Size {
    pub w: f64,
    pub h: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Rect {
    fn right(&self) -> f64 {
        self.x + self.w
    }
    fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Bottom,
    Top,
    Left,
    Right,
}

/// Taille logique de la popup d'un groupe.
pub fn popup_size(group: &Group) -> Size {
    let n = group.apps.len();
    let header = if group.header == HeaderPosition::Hidden {
        0.0
    } else {
        HEADER_H
    };
    if n == 0 {
        return Size {
            w: EMPTY_W,
            h: EMPTY_H + header,
        };
    }
    let cols = (group.columns.max(1) as usize).min(n);
    let rows = n.div_ceil(cols);
    let (cell_w, cell_h) = match group.layout {
        Layout::List => (ROW_W, ROW_H),
        Layout::Grid if group.labels => (CELL_W, CELL_H),
        Layout::Grid => (CELL_W, CELL_H_COMPACT),
    };
    let w = PAD * 2.0 + cols as f64 * cell_w + (cols - 1) as f64 * GAP;
    let h = PAD * 2.0 + rows as f64 * cell_h + (rows - 1) as f64 * GAP + header;
    // Une seule app sous un titre : assez de largeur pour lire le nom du groupe.
    let min_w = if header > 0.0 { MIN_W_WITH_HEADER } else { 0.0 };
    Size { w: w.max(min_w), h }
}

/// Bord où se trouve la barre des tâches, déduit de l'écart entre l'écran et sa zone de
/// travail. Barre masquée automatiquement (aucun écart) : le bord le plus proche du curseur.
pub fn taskbar_edge(monitor: Rect, work: Rect, cursor: Point) -> Edge {
    if work.bottom() < monitor.bottom() {
        Edge::Bottom
    } else if work.y > monitor.y {
        Edge::Top
    } else if work.x > monitor.x {
        Edge::Left
    } else if work.right() < monitor.right() {
        Edge::Right
    } else {
        let d = [
            (monitor.bottom() - cursor.y, Edge::Bottom),
            (cursor.y - monitor.y, Edge::Top),
            (cursor.x - monitor.x, Edge::Left),
            (monitor.right() - cursor.x, Edge::Right),
        ];
        d.iter()
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|p| p.1)
            .unwrap_or(Edge::Bottom)
    }
}

/// Position (coin haut-gauche) de la popup, en pixels PHYSIQUES.
/// `size` est en pixels physiques aussi (taille logique × facteur d'échelle).
///
/// Clic depuis la barre : la popup s'accole à la barre, centrée sur le curseur.
/// Clic ailleurs (raccourci sur le bureau) : centrée sur le curseur.
/// Dans les deux cas elle reste entièrement dans la zone de travail.
pub fn popup_position(monitor: Rect, work: Rect, cursor: Point, size: Size, scale: f64) -> Point {
    let margin = MARGIN * scale;
    let zone = TASKBAR_ZONE * scale;
    let edge = taskbar_edge(monitor, work, cursor);
    let near_taskbar = match edge {
        Edge::Bottom => cursor.y >= work.bottom() - zone,
        Edge::Top => cursor.y <= work.y + zone,
        Edge::Left => cursor.x <= work.x + zone,
        Edge::Right => cursor.x >= work.right() - zone,
    };
    let (x, y) = if !near_taskbar {
        (cursor.x - size.w / 2.0, cursor.y - size.h / 2.0)
    } else {
        match edge {
            Edge::Bottom => (cursor.x - size.w / 2.0, work.bottom() - size.h - margin),
            Edge::Top => (cursor.x - size.w / 2.0, work.y + margin),
            Edge::Left => (work.x + margin, cursor.y - size.h / 2.0),
            Edge::Right => (work.right() - size.w - margin, cursor.y - size.h / 2.0),
        }
    };
    Point {
        x: clamp(x, work.x + margin, work.right() - size.w - margin),
        y: clamp(y, work.y + margin, work.bottom() - size.h - margin),
    }
}

/// Comme `f64::clamp`, mais sans paniquer quand la popup est plus grande que l'écran :
/// on aligne alors sur le bord de départ.
fn clamp(v: f64, min: f64, max: f64) -> f64 {
    if max < min { min } else { v.clamp(min, max) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{AppEntry, Group, Target, new_id};

    fn group(n: usize, columns: u8) -> Group {
        let mut g = Group::new("g");
        g.columns = columns;
        for i in 0..n {
            g.apps.push(AppEntry {
                id: new_id(),
                name: format!("a{i}"),
                target: Target::Path {
                    path: "x.exe".into(),
                },
                args: String::new(),
                admin: false,
                work_dir: String::new(),
                launches: 0,
            });
        }
        g
    }

    const MON: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1080.0,
    };
    const WORK_BOTTOM: Rect = Rect {
        x: 0.0,
        y: 0.0,
        w: 1920.0,
        h: 1032.0,
    };

    #[test]
    fn size_follows_columns_and_rows() {
        let s = popup_size(&group(6, 4));
        assert_eq!(s.w, PAD * 2.0 + 4.0 * CELL_W + 3.0 * GAP);
        assert_eq!(s.h, PAD * 2.0 + 2.0 * CELL_H + GAP + HEADER_H);
        // Moins d'apps que de colonnes : la popup se resserre.
        let s = popup_size(&group(2, 6));
        assert_eq!(s.w, PAD * 2.0 + 2.0 * CELL_W + GAP);
    }

    #[test]
    fn list_layout_uses_rows() {
        let mut g = group(5, 2);
        g.layout = Layout::List;
        let s = popup_size(&g);
        assert_eq!(s.w, PAD * 2.0 + 2.0 * ROW_W + GAP);
        assert_eq!(s.h, PAD * 2.0 + 3.0 * ROW_H + 2.0 * GAP + HEADER_H);
    }

    #[test]
    fn size_without_header_or_labels() {
        let mut g = group(3, 3);
        g.header = HeaderPosition::Hidden;
        g.labels = false;
        assert_eq!(popup_size(&g).h, PAD * 2.0 + CELL_H_COMPACT);
    }

    #[test]
    fn empty_group_has_room_for_message() {
        let s = popup_size(&group(0, 4));
        assert_eq!(
            s,
            Size {
                w: EMPTY_W,
                h: EMPTY_H + HEADER_H
            }
        );
    }

    #[test]
    fn edge_detection() {
        let c = Point {
            x: 500.0,
            y: 1050.0,
        };
        assert_eq!(taskbar_edge(MON, WORK_BOTTOM, c), Edge::Bottom);
        assert_eq!(
            taskbar_edge(
                MON,
                Rect {
                    y: 48.0,
                    ..WORK_BOTTOM
                },
                c
            ),
            Edge::Top
        );
        assert_eq!(
            taskbar_edge(
                MON,
                Rect {
                    x: 60.0,
                    y: 0.0,
                    w: 1860.0,
                    h: 1080.0
                },
                c
            ),
            Edge::Left
        );
        assert_eq!(
            taskbar_edge(
                MON,
                Rect {
                    x: 0.0,
                    y: 0.0,
                    w: 1860.0,
                    h: 1080.0
                },
                c
            ),
            Edge::Right
        );
        // Barre masquée : bord le plus proche du curseur.
        assert_eq!(
            taskbar_edge(
                MON,
                MON,
                Point {
                    x: 1900.0,
                    y: 500.0
                }
            ),
            Edge::Right
        );
    }

    #[test]
    fn sits_above_bottom_taskbar_centered_on_cursor() {
        let size = Size { w: 300.0, h: 200.0 };
        let p = popup_position(
            MON,
            WORK_BOTTOM,
            Point {
                x: 800.0,
                y: 1056.0,
            },
            size,
            1.0,
        );
        assert_eq!(
            p,
            Point {
                x: 650.0,
                y: 1032.0 - 200.0 - MARGIN
            }
        );
    }

    #[test]
    fn clamped_inside_work_area_near_screen_corner() {
        let size = Size { w: 300.0, h: 200.0 };
        let p = popup_position(MON, WORK_BOTTOM, Point { x: 20.0, y: 1056.0 }, size, 1.0);
        assert_eq!(p.x, MARGIN);
    }

    #[test]
    fn desktop_shortcut_centers_on_cursor() {
        let size = Size { w: 300.0, h: 200.0 };
        let p = popup_position(MON, WORK_BOTTOM, Point { x: 960.0, y: 500.0 }, size, 1.0);
        assert_eq!(p, Point { x: 810.0, y: 400.0 });
    }

    #[test]
    fn scale_factor_applies_to_margin() {
        let mon = Rect {
            x: 0.0,
            y: 0.0,
            w: 3840.0,
            h: 2160.0,
        };
        let work = Rect {
            x: 0.0,
            y: 0.0,
            w: 3840.0,
            h: 2064.0,
        };
        let size = Size { w: 600.0, h: 400.0 };
        let p = popup_position(
            mon,
            work,
            Point {
                x: 1000.0,
                y: 2100.0,
            },
            size,
            2.0,
        );
        assert_eq!(p.y, 2064.0 - 400.0 - MARGIN * 2.0);
    }

    #[test]
    fn oversized_popup_does_not_panic() {
        let size = Size {
            w: 5000.0,
            h: 5000.0,
        };
        let p = popup_position(
            MON,
            WORK_BOTTOM,
            Point {
                x: 500.0,
                y: 1056.0,
            },
            size,
            1.0,
        );
        assert_eq!(
            p,
            Point {
                x: MARGIN,
                y: MARGIN
            }
        );
    }

    #[test]
    fn second_monitor_with_offset() {
        let mon = Rect {
            x: 1920.0,
            y: 0.0,
            w: 1920.0,
            h: 1080.0,
        };
        let work = Rect {
            x: 1920.0,
            y: 0.0,
            w: 1920.0,
            h: 1032.0,
        };
        let size = Size { w: 300.0, h: 200.0 };
        let p = popup_position(
            mon,
            work,
            Point {
                x: 1930.0,
                y: 1050.0,
            },
            size,
            1.0,
        );
        assert_eq!(p.x, 1920.0 + MARGIN);
    }
}
