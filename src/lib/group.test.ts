import { describe, expect, it } from "vitest";
import { addApps, gridMove, initial, moveItem, newGroup, popupSize, targetKey } from "./group";
import type { AppEntry } from "./types";

const entry = (path: string): AppEntry => ({
  id: path,
  name: path,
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
    expect(popupSize({ apps: apps(6), columns: 4, header: "top", labels: true })).toEqual({ w: 24 + 4 * 84 + 12, h: 24 + 2 * 84 + 4 + 36 });
    expect(popupSize({ apps: apps(2), columns: 6, header: "top", labels: true }).w).toBe(24 + 2 * 84 + 4);
    expect(popupSize({ apps: apps(3), columns: 3, header: "hidden", labels: false }).h).toBe(24 + 60);
    expect(popupSize({ apps: [], columns: 4, header: "top", labels: true })).toEqual({ w: 260, h: 156 });
    expect(popupSize({ apps: apps(1), columns: 4, header: "top", labels: true }).w).toBe(180);
  });
});
