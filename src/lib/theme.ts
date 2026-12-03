import type { AppState } from "./types";

/** Thème et couleur d'accent du système sur `<html>`. */
export function applyAppearance(state: Pick<AppState, "settings" | "accent">) {
  const root = document.documentElement;
  if (state.settings.theme === "system") delete root.dataset.theme;
  else root.dataset.theme = state.settings.theme;
  if (state.accent) root.style.setProperty("--accent", state.accent);
}
