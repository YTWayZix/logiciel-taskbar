import type { AppEntry, Group, Target } from "./types";

export function newId(): string {
  return crypto.randomUUID().replaceAll("-", "");
}

export function newGroup(name = "Nouveau groupe"): Group {
  return {
    id: newId(),
    name,
    apps: [],
    columns: 4,
    header: "top",
    labels: true,
    icon: { kind: "grid" },
    layout: "grid",
    sort: "manual",
    grayscale: false,
    hotkey: "",
    arrange: "off",
  };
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
  switch (t.kind) {
    case "path":
      return `p:${t.path.toLowerCase()}`;
    case "appsFolder":
      return `a:${t.appId.toLowerCase()}`;
    case "url":
      return `u:${t.url.toLowerCase().replace(/\/+$/, "")}`;
    case "group":
      return `g:${t.groupId}`;
  }
}

export function targetLabel(t: Target): string {
  switch (t.kind) {
    case "path":
      return t.path;
    case "appsFolder":
      return `Application du menu Démarrer · ${t.appId}`;
    case "url":
      return t.url;
    case "group":
      return "Sous-groupe : un clic ouvre sa fenêtre";
  }
}

/** Adresse saisie → URL complète (`exemple.fr` → `https://exemple.fr`). `null` si invalide. */
export function normalizeUrl(input: string): string | null {
  const raw = input.trim();
  if (!raw || /\s/.test(raw)) return null;
  const withScheme = /^[a-z][a-z0-9+.-]*:/i.test(raw) ? raw : `https://${raw}`;
  try {
    const u = new URL(withScheme);
    if ((u.protocol === "http:" || u.protocol === "https:") && !u.hostname.includes(".")) return null;
    return u.href;
  } catch {
    return null;
  }
}

/** Ordre d'affichage de la popup. Miroir de `Group::display_order` (model.rs). */
export function displayOrder(g: Pick<Group, "apps" | "sort">): AppEntry[] {
  const apps = g.apps.slice();
  // Array.prototype.sort est stable : à égalité, l'ordre manuel est conservé.
  if (g.sort === "usage") apps.sort((a, b) => (b.launches ?? 0) - (a.launches ?? 0));
  return apps;
}

function fold(s: string): string {
  return s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/** Recherche dans la popup : sans accents ni casse, débuts de mots d'abord. */
export function filterApps(apps: AppEntry[], query: string): AppEntry[] {
  const q = fold(query.trim());
  if (!q) return apps;
  const rank = (a: AppEntry) => {
    const name = fold(a.name);
    if (name.startsWith(q)) return 0;
    if (name.split(/[\s\-_.]+/).some((w) => w.startsWith(q))) return 1;
    return name.includes(q) ? 2 : -1;
  };
  return apps
    .map((a) => ({ a, r: rank(a) }))
    .filter((x) => x.r >= 0)
    .sort((x, y) => x.r - y.r)
    .map((x) => x.a);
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
export const POPUP = { cellW: 84, cellH: 84, cellHCompact: 60, rowW: 220, rowH: 44, gap: 4, pad: 12, header: 36, emptyW: 260, emptyH: 120, minWWithHeader: 180 };

export function popupSize(g: Pick<Group, "apps" | "columns" | "header" | "labels" | "layout">): { w: number; h: number } {
  const n = g.apps.length;
  const header = g.header === "hidden" ? 0 : POPUP.header;
  if (n === 0) return { w: POPUP.emptyW, h: POPUP.emptyH + header };
  const cols = Math.min(Math.max(1, g.columns), n);
  const rows = Math.ceil(n / cols);
  const list = g.layout === "list";
  const cellW = list ? POPUP.rowW : POPUP.cellW;
  const cellH = list ? POPUP.rowH : g.labels ? POPUP.cellH : POPUP.cellHCompact;
  const w = POPUP.pad * 2 + cols * cellW + (cols - 1) * POPUP.gap;
  const h = POPUP.pad * 2 + rows * cellH + (rows - 1) * POPUP.gap + header;
  return { w: Math.max(w, header ? POPUP.minWWithHeader : 0), h };
}

export type KeyLike = {
  code: string;
  ctrlKey: boolean;
  altKey: boolean;
  shiftKey: boolean;
  metaKey: boolean;
};

/**
 * Touche pressée → raccourci au format de Tiroir (`Ctrl+Alt+1`), lu par le plugin de
 * raccourcis globaux côté Rust. `null` tant que la combinaison n'est pas utilisable :
 * modificateur seul, ou touche ordinaire sans Ctrl/Alt/Win (elle volerait la frappe
 * partout ailleurs). Les touches F1 à F24 sont admises seules.
 */
export function hotkeyFromEvent(e: KeyLike): string | null {
  const { code } = e;
  let key: string | null = null;
  if (/^Key[A-Z]$/.test(code)) key = code.slice(3);
  else if (/^Digit[0-9]$/.test(code)) key = code.slice(5);
  else if (/^Numpad[0-9]$/.test(code)) key = code;
  else if (/^F([1-9]|1[0-9]|2[0-4])$/.test(code)) key = code;
  else if (["Space", "Home", "End", "PageUp", "PageDown", "Insert"].includes(code)) key = code;
  if (!key) return null;
  const strong = e.ctrlKey || e.altKey || e.metaKey;
  if (!strong && !/^F\d+$/.test(key)) return null;
  const parts: string[] = [];
  if (e.ctrlKey) parts.push("Ctrl");
  if (e.altKey) parts.push("Alt");
  if (e.shiftKey) parts.push("Shift");
  if (e.metaKey) parts.push("Win");
  parts.push(key);
  return parts.join("+");
}
