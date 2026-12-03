import { useCallback, useEffect, useLayoutEffect, useState } from "react";
import { api, errorText } from "../lib/api";
import type { AppState } from "../lib/types";
import { applyAppearance } from "../lib/theme";
import { PopupView } from "./PopupView";

/** Fenêtre popup. Rust l'a déjà taillée et placée ; on dessine puis on signale `popup_ready`. */
export function Popup() {
  const [state, setState] = useState<AppState | null>(null);
  const [groupId, setGroupId] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [shown, setShown] = useState(0);

  const load = useCallback(async (id: string | null) => {
    try {
      const s = await api.getState();
      applyAppearance(s);
      setState(s);
      setGroupId(id);
      setError(null);
    } catch (e) {
      setError(errorText(e));
    }
    setShown((n) => n + 1);
  }, []);

  useEffect(() => {
    document.documentElement.classList.add("popup-root");
    void api.popupGroup().then(load);
    const off = api.on("popup:show", (id) => void load(id));
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key === "Escape") void api.hidePopup();
    };
    window.addEventListener("keydown", onKey);
    return () => {
      void off.then((f) => f());
      window.removeEventListener("keydown", onKey);
    };
  }, [load]);

  // Après le rendu du groupe demandé : on montre la fenêtre et on place le focus.
  useLayoutEffect(() => {
    if (shown === 0) return;
    requestAnimationFrame(() => {
      void api.popupReady();
      document.querySelector<HTMLButtonElement>(".popup-cell")?.focus();
    });
  }, [shown]);

  const group = state?.groups.find((g) => g.id === groupId);
  if (error) return <div className="popup popup-window popup-empty">{error}</div>;
  if (!state) return null;
  if (!group) return <div className="popup popup-window popup-empty">Ce groupe n'existe plus.</div>;

  const launch = (appId: string) =>
    api.launchApp(group.id, appId, true).catch((e) => setError(errorText(e)));

  return (
    <PopupView
      key={shown}
      group={group}
      icons={state.icons}
      variant="window"
      vibrancy={state.vibrancy}
      onLaunch={launch}
      onLaunchAll={() => api.launchAll(group.id).catch((e) => setError(errorText(e)))}
      onEdit={() => api.openManager(group.id)}
    />
  );
}
