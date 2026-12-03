import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from "react";
import { Pencil, Play, Search, SubGroup } from "../components/icons";
import { AppIcon } from "../components/ui";
import { displayOrder, filterApps, gridMove } from "../lib/group";
import type { Group } from "../lib/types";
import "./popup.css";

/** Contenu de la popup : utilisé par la vraie fenêtre ET par l'aperçu de l'éditeur.
 *
 * Clavier (fenêtre seulement) : flèches pour se déplacer, Entrée pour lancer ; 1 à 9
 * lancent la n-ième app ; Ctrl+Entrée lance tout ; taper des lettres filtre la liste
 * (Retour arrière efface, Échap vide la recherche puis ferme). */
export function PopupView({
  group,
  icons,
  variant,
  vibrancy = false,
  onLaunch,
  onLaunchAll,
  onEdit,
  onClose,
}: {
  group: Group;
  icons: Record<string, string>;
  variant: "window" | "preview";
  vibrancy?: boolean;
  onLaunch?: (appId: string) => void;
  onLaunchAll?: () => void;
  onEdit?: () => void;
  onClose?: () => void;
}) {
  const gridRef = useRef<HTMLDivElement>(null);
  const [query, setQuery] = useState("");
  const ordered = useMemo(() => displayOrder(group), [group]);
  const apps = useMemo(() => filterApps(ordered, query), [ordered, query]);
  const cols = Math.max(1, Math.min(group.columns, group.apps.length || 1));
  const list = group.layout === "list";
  const iconSize = list ? 24 : group.labels ? 32 : 36;
  const interactive = variant === "window";

  // Après chaque frappe de recherche, le premier résultat prend le focus : Entrée le lance.
  useEffect(() => {
    if (interactive && query) gridRef.current?.querySelector<HTMLButtonElement>(".popup-cell")?.focus();
  }, [interactive, query, apps.length]);

  useEffect(() => {
    if (!interactive) return;
    const onKey = (e: globalThis.KeyboardEvent) => {
      if (e.key === "Escape") {
        e.preventDefault();
        if (query) setQuery("");
        else onClose?.();
        return;
      }
      if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        onLaunchAll?.();
        return;
      }
      if (e.ctrlKey || e.altKey || e.metaKey) return;
      if (e.key === "Backspace") {
        if (query) {
          e.preventDefault();
          setQuery((q) => q.slice(0, -1));
        }
        return;
      }
      // Chiffres : lancement direct, sauf pendant une recherche (où ils font partie du nom).
      if (!query && /^[1-9]$/.test(e.key)) {
        const target = apps[Number(e.key) - 1];
        if (target) {
          e.preventDefault();
          onLaunch?.(target.id);
        }
        return;
      }
      if (e.key.length === 1 && (query || e.key !== " ")) {
        e.preventDefault();
        setQuery((q) => q + e.key);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [interactive, query, apps, onLaunch, onLaunchAll, onClose]);

  const onArrows = (e: KeyboardEvent<HTMLDivElement>) => {
    const cells = Array.from(gridRef.current?.querySelectorAll<HTMLButtonElement>(".popup-cell") ?? []);
    const index = cells.indexOf(document.activeElement as HTMLButtonElement);
    if (index < 0) return;
    const next = gridMove(index, e.key, cells.length, cols);
    if (next !== index && next >= 0) {
      e.preventDefault();
      cells[next].focus();
    }
  };

  const tab = interactive ? 0 : -1;
  const searchPill = query && (
    <span className="popup-query" aria-live="polite">
      <Search />
      {query}
    </span>
  );

  return (
    <div
      className={`popup ${interactive ? "popup-window" : "popup-preview"}`}
      data-header={group.header}
      data-labels={group.labels}
      data-layout={group.layout}
      data-vibrancy={vibrancy}
    >
      {group.header !== "hidden" && (
        <div className="popup-header">
          {searchPill || <span className="popup-title">{group.name}</span>}
          {group.apps.length > 1 && (
            <button type="button" className="btn btn-subtle btn-icon" title="Tout lancer (Ctrl+Entrée)" onClick={onLaunchAll} tabIndex={tab}>
              <Play />
            </button>
          )}
          <button type="button" className="btn btn-subtle btn-icon" title="Modifier le groupe" onClick={onEdit} tabIndex={tab}>
            <Pencil />
          </button>
        </div>
      )}
      {group.header === "hidden" && searchPill && <div className="popup-query-float">{searchPill}</div>}
      {group.apps.length === 0 ? (
        <div className="popup-empty">Ce groupe est vide. Ajoutez des applications depuis Tiroir.</div>
      ) : apps.length === 0 ? (
        <div className="popup-empty">Aucune application ne correspond à « {query} ».</div>
      ) : (
        <div
          ref={gridRef}
          className="popup-grid"
          style={{ ["--cols" as string]: cols }}
          onKeyDown={onArrows}
          role="grid"
          aria-label={group.name}
        >
          {apps.map((a, i) => (
            <button
              key={a.id}
              type="button"
              className="popup-cell"
              title={!query && i < 9 ? `${a.name} (${i + 1})` : a.name}
              onClick={() => onLaunch?.(a.id)}
              tabIndex={tab}
            >
              <span className="popup-icon">
                <AppIcon name={a.name} src={icons[a.id]} size={iconSize} />
                {a.target.kind === "group" && <SubGroup className="popup-sub-badge" aria-label="Sous-groupe" />}
              </span>
              {(group.labels || list) && <span className="popup-label">{a.name}</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
