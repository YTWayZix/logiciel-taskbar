import type { AppEntry, Group, Target } from "./types";

export function newId(): string {
  return crypto.randomUUID().replaceAll("-", "");
}

export function newGroup(name = "Nouveau groupe"): Group {
  return { id: newId(), name, apps: [], columns: 4, header: "top", labels: true, icon: { kind: "grid" } };
}

export function moveItem<T>(list: readonly T[], from: number, to: number): T[] {
  const next = list.slice();
  if (from < 0 || from >= next.length || to < 0 || to >= next.length) return next;
  const [item] = next.splice(from, 1);
  next.splice(to, 0, item);
  return next;
}

/** Ajoute des entrées en écartant celles dont la cible est déjà dans le groupe. */
export function addApps(group: Group, entries: AppEntry[]): { group: Group; skipped: number } {
  const seen = new Set(group.apps.map((a) => targetKey(a.target)));
  const fresh: AppEntry[] = [];
  for (const e of entries) {
    const key = targetKey(e.target);
    if (seen.has(key)) continue;
    seen.add(key);
    fresh.push(e);
  }
  return { group: { ...group, apps: [...group.apps, ...fresh] }, skipped: entries.length - fresh.length };
}

export function targetKey(t: Target): string {
  return t.kind === "path" ? `p:${t.path.toLowerCase()}` : `a:${t.appId.toLowerCase()}`;
}

export function targetLabel(t: Target): string {
  return t.kind === "path" ? t.path : `Application du menu Démarrer · ${t.appId}`;
}

/** Initiale affichée quand une app n'a pas d'icône. */
export function initial(name: string): string {
  const ch = name.trim().match(/[\p{L}\p{N}]/u)?.[0] ?? "?";
  return ch.toUpperCase();
}

/** Teinte stable tirée d'un nom, pour le fond des initiales. */
export function hueFor(name: string): number {
  let h = 0;
  for (const ch of name) h = (h * 31 + ch.codePointAt(0)!) % 360;
  return h;
}

/** Déplacement au clavier dans une grille de `columns` colonnes. */
export function gridMove(index: number, key: string, count: number, columns: number): number {
  if (count === 0) return -1;
  const cols = Math.max(1, Math.min(columns, count));
  switch (key) {
    case "ArrowRight":
      return Math.min(count - 1, index + 1);
    case "ArrowLeft":
      return Math.max(0, index - 1);
    case "ArrowDown":
      return index + cols < count ? index + cols : index;
    case "ArrowUp":
      return index - cols >= 0 ? index - cols : index;
    case "Home":
      return 0;
    case "End":
      return count - 1;
    default:
      return index;
  }
}

export function groupSummary(g: Group): string {
  const n = g.apps.length;
  return n === 0 ? "Vide" : n === 1 ? "1 application" : `${n} applications`;
}

// Miroir de src-tauri/src/layout.rs::popup_size (pixels logiques). Sert à mettre l'aperçu
// à l'échelle ; la vraie fenêtre est taillée par Rust.
export const POPUP = { cellW: 84, cellH: 84, cellHCompact: 60, gap: 4, pad: 12, header: 36, emptyW: 260, emptyH: 120, minWWithHeader: 180 };

export function popupSize(g: Pick<Group, "apps" | "columns" | "header" | "labels">): { w: number; h: number } {
  const n = g.apps.length;
  const header = g.header === "hidden" ? 0 : POPUP.header;
  if (n === 0) return { w: POPUP.emptyW, h: POPUP.emptyH + header };
  const cols = Math.min(Math.max(1, g.columns), n);
  const rows = Math.ceil(n / cols);
  const cellH = g.labels ? POPUP.cellH : POPUP.cellHCompact;
  const w = POPUP.pad * 2 + cols * POPUP.cellW + (cols - 1) * POPUP.gap;
  const h = POPUP.pad * 2 + rows * cellH + (rows - 1) * POPUP.gap + header;
  return { w: Math.max(w, header ? POPUP.minWWithHeader : 0), h };
}
