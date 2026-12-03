import { useRef, type KeyboardEvent } from "react";
import { Pencil, Play } from "../components/icons";
import { AppIcon } from "../components/ui";
import { gridMove } from "../lib/group";
import type { Group } from "../lib/types";
import "./popup.css";

/** Contenu de la popup : utilisé par la vraie fenêtre ET par l'aperçu de l'éditeur. */
export function PopupView({
  group,
  icons,
  variant,
  vibrancy = false,
  onLaunch,
  onLaunchAll,
  onEdit,
}: {
  group: Group;
  icons: Record<string, string>;
  variant: "window" | "preview";
  vibrancy?: boolean;
  onLaunch?: (appId: string) => void;
  onLaunchAll?: () => void;
  onEdit?: () => void;
}) {
  const gridRef = useRef<HTMLDivElement>(null);
  const cols = Math.max(1, Math.min(group.columns, group.apps.length || 1));
  const iconSize = group.labels ? 32 : 36;

  const onKey = (e: KeyboardEvent<HTMLDivElement>) => {
    const cells = Array.from(gridRef.current?.querySelectorAll<HTMLButtonElement>(".popup-cell") ?? []);
    const index = cells.indexOf(document.activeElement as HTMLButtonElement);
    if (index < 0) return;
    const next = gridMove(index, e.key, cells.length, cols);
    if (next !== index && next >= 0) {
      e.preventDefault();
      cells[next].focus();
    }
  };

  return (
    <div
      className={`popup ${variant === "window" ? "popup-window" : "popup-preview"}`}
      data-header={group.header}
      data-labels={group.labels}
      data-vibrancy={vibrancy}
    >
      {group.header !== "hidden" && (
        <div className="popup-header">
          <span className="popup-title">{group.name}</span>
          {group.apps.length > 1 && (
            <button type="button" className="btn btn-subtle btn-icon" title="Tout lancer" onClick={onLaunchAll} tabIndex={variant === "preview" ? -1 : 0}>
              <Play />
            </button>
          )}
          <button type="button" className="btn btn-subtle btn-icon" title="Modifier le groupe" onClick={onEdit} tabIndex={variant === "preview" ? -1 : 0}>
            <Pencil />
          </button>
        </div>
      )}
      {group.apps.length === 0 ? (
        <div className="popup-empty">Ce groupe est vide. Ajoutez des applications depuis Tiroir.</div>
      ) : (
        <div
          ref={gridRef}
          className="popup-grid"
          style={{ ["--cols" as string]: cols }}
          onKeyDown={onKey}
          role="grid"
          aria-label={group.name}
        >
          {group.apps.map((a) => (
            <button
              key={a.id}
              type="button"
              className="popup-cell"
              title={group.labels ? undefined : a.name}
              onClick={() => onLaunch?.(a.id)}
              tabIndex={variant === "preview" ? -1 : 0}
            >
              <AppIcon name={a.name} src={icons[a.id]} size={iconSize} />
              {group.labels && <span className="popup-label">{a.name}</span>}
            </button>
          ))}
        </div>
      )}
    </div>
  );
}
