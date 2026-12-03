import { describe, expect, it } from "vitest";
import { addApps, gridMove, initial, moveItem, newGroup, popupSize, targetKey } from "./group";
import { displayOrder, filterApps, hotkeyFromEvent, normalizeUrl } from "./group";
import { placeBubble } from "./tour";
import type { AppEntry } from "./types";

const entry = (path: string): AppEntry => ({
  id: path,
  name: path,
  workDir: "",
  launches: 0,
  target: { kind: "path", path },
  args: "",
  admin: false,
});

describe("group helpers", () => {
  it("moves items and ignores out-of-range indexes", () => {
    expect(moveItem([1, 2, 3], 0, 2)).toEqual([2, 3, 1]);
    expect(moveItem([1, 2, 3], 5, 0)).toEqual([1, 2, 3]);
  });

  it("adds apps without duplicating a target (case-insensitive path)", () => {
    const g = { ...newGroup(), apps: [entry("C:\\A.exe")] };
    const { group, skipped } = addApps(g, [entry("c:\\a.exe"), entry("C:\\B.exe"), entry("C:\\B.exe")]);
    expect(group.apps.map((a) => a.target)).toHaveLength(2);
    expect(skipped).toBe(2);
  });

  it("distinguishes path and apps-folder targets", () => {
    expect(targetKey({ kind: "path", path: "X" })).not.toBe(targetKey({ kind: "appsFolder", appId: "X" }));
  });

  it("initial skips punctuation and handles accents", () => {
    expect(initial("  (école)")).toBe("É");
    expect(initial("7-Zip")).toBe("7");
    expect(initial("—")).toBe("?");
  });

  it("navigates a grid with the keyboard", () => {
    // 7 éléments sur 3 colonnes : 0 1 2 / 3 4 5 / 6
    expect(gridMove(1, "ArrowDown", 7, 3)).toBe(4);
    expect(gridMove(4, "ArrowDown", 7, 3)).toBe(4); // pas de case 7
    expect(gridMove(5, "ArrowRight", 7, 3)).toBe(6);
    expect(gridMove(6, "ArrowUp", 7, 3)).toBe(3);
    expect(gridMove(0, "ArrowLeft", 7, 3)).toBe(0);
    expect(gridMove(3, "End", 7, 3)).toBe(6);
    expect(gridMove(0, "ArrowDown", 0, 3)).toBe(-1);
  });
});

describe("popupSize (miroir de layout.rs)", () => {
  const apps = (n: number) => Array.from({ length: n }, (_, i) => entry(`a${i}.exe`));
  it("matches the Rust formula", () => {
    // Mêmes cas que layout::tests::size_follows_columns_and_rows
    expect(popupSize({ apps: apps(6), columns: 4, header: "top", labels: true, layout: "grid" })).toEqual({ w: 24 + 4 * 84 + 12, h: 24 + 2 * 84 + 4 + 36 });
    expect(popupSize({ apps: apps(2), columns: 6, header: "top", labels: true, layout: "grid" }).w).toBe(24 + 2 * 84 + 4);
    expect(popupSize({ apps: apps(3), columns: 3, header: "hidden", labels: false, layout: "grid" }).h).toBe(24 + 60);
    expect(popupSize({ apps: [], columns: 4, header: "top", labels: true, layout: "grid" })).toEqual({ w: 260, h: 156 });
    expect(popupSize({ apps: apps(1), columns: 4, header: "top", labels: true, layout: "grid" }).w).toBe(180);
    // layout::tests::list_layout_uses_rows
    expect(popupSize({ apps: apps(5), columns: 2, header: "top", labels: true, layout: "list" })).toEqual({ w: 24 + 2 * 220 + 4, h: 24 + 3 * 44 + 8 + 36 });
  });
});

describe("nouveautés du lot 1", () => {
  const entry = (name: string, launches = 0) => ({
    id: name,
    name,
    target: { kind: "path" as const, path: `${name}.exe` },
    args: "",
    admin: false,
    workDir: "",
    launches,
  });

  it("normalise les adresses web", () => {
    expect(normalizeUrl("youtube.com")).toBe("https://youtube.com/");
    expect(normalizeUrl("http://a.fr/x")).toBe("http://a.fr/x");
    expect(normalizeUrl("pas une url")).toBeNull();
    expect(normalizeUrl("localhost")).toBeNull();
    expect(normalizeUrl("")).toBeNull();
  });

  it("trie par usage sans casser l'ordre manuel à égalité", () => {
    const apps = [entry("a", 1), entry("b", 5), entry("c", 1), entry("d", 9)];
    expect(displayOrder({ apps, sort: "manual" }).map((a) => a.name)).toEqual(["a", "b", "c", "d"]);
    expect(displayOrder({ apps, sort: "usage" }).map((a) => a.name)).toEqual(["d", "b", "a", "c"]);
  });

  it("filtre sans accents ni casse, débuts de mots d'abord", () => {
    const apps = [entry("Visual Studio Code"), entry("Écran"), entry("Discord"), entry("Code")];
    expect(filterApps(apps, "ecr").map((a) => a.name)).toEqual(["Écran"]);
    expect(filterApps(apps, "co").map((a) => a.name)).toEqual(["Code", "Visual Studio Code", "Discord"]);
    expect(filterApps(apps, "zz")).toEqual([]);
    expect(filterApps(apps, " ")).toHaveLength(4);
  });
});

describe("hotkeyFromEvent", () => {
  const ev = (code: string, mods: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>> = {}) => ({
    code,
    ctrlKey: false,
    altKey: false,
    shiftKey: false,
    metaKey: false,
    ...mods,
  });
  it("écrit les modificateurs dans un ordre fixe", () => {
    expect(hotkeyFromEvent(ev("Digit1", { altKey: true, ctrlKey: true }))).toBe("Ctrl+Alt+1");
    expect(hotkeyFromEvent(ev("KeyK", { metaKey: true, shiftKey: true }))).toBe("Shift+Win+K");
  });
  it("refuse une touche ordinaire sans Ctrl, Alt ni Win", () => {
    expect(hotkeyFromEvent(ev("KeyA"))).toBeNull();
    expect(hotkeyFromEvent(ev("KeyA", { shiftKey: true }))).toBeNull();
    expect(hotkeyFromEvent(ev("F9"))).toBe("F9");
  });
  it("ignore les modificateurs seuls et les touches inconnues", () => {
    expect(hotkeyFromEvent(ev("ControlLeft", { ctrlKey: true }))).toBeNull();
    expect(hotkeyFromEvent(ev("Semicolon", { ctrlKey: true }))).toBeNull();
  });
});

describe("placeBubble (guide)", () => {
  const view = { width: 1000, height: 700 };
  const bubble = { width: 300, height: 150 };
  it("centre la bulle sans cible", () => {
    expect(placeBubble(null, bubble, view)).toEqual({ top: 275, left: 350, side: "center" });
  });
  it("se pose sous la cible, ramenée dans la fenêtre", () => {
    const p = placeBubble({ top: 20, left: 900, width: 80, height: 30 }, bubble, view);
    expect(p.side).toBe("below");
    expect(p.top).toBe(62);
    expect(p.left).toBe(1000 - 300 - 12);
  });
  it("passe au-dessus quand le bas manque de place", () => {
    const p = placeBubble({ top: 600, left: 100, width: 100, height: 40 }, bubble, view);
    expect(p.side).toBe("above");
    expect(p.top).toBe(600 - 12 - 150);
  });
  it("passe à droite d'une cible haute comme l'écran", () => {
    const p = placeBubble({ top: 0, left: 0, width: 220, height: 700 }, bubble, view);
    expect(p.side).toBe("right");
    expect(p.left).toBe(232);
  });
  it("tombe en bas, par-dessus, pour une cible plus grande que la fenêtre", () => {
    const p = placeBubble({ top: 0, left: 0, width: 1000, height: 700 }, bubble, view);
    expect(p).toEqual({ top: 700 - 150 - 12, left: 350, side: "center" });
  });
});
