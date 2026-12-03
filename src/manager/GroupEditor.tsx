import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from "@dnd-kit/core";
import { SortableContext, rectSortingStrategy, sortableKeyboardCoordinates, useSortable } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { AppWindow, Copy, Folder, FolderOpen, Globe, SubGroup, LayoutGrid, Pin, Play, Refresh, ShieldCheck, Terminal, Trash, Close } from "../components/icons";
import { useEffect, useRef, useState, type KeyboardEvent, type ReactNode } from "react";
import { AppIcon, Segmented, Toggle } from "../components/ui";
import { hotkeyFromEvent, moveItem, popupSize } from "../lib/group";
import { MAX_COLUMNS, MIN_COLUMNS, type AppEntry, type Group, type GroupIcon, type Arrange, type HeaderPosition, type Layout, type SortOrder } from "../lib/types";
import { PopupView } from "../popup/PopupView";

export type SaveState = "idle" | "pending" | "saving" | "saved" | "error";

const SAVE_LABEL: Record<SaveState, string> = {
  idle: "",
  pending: "Modifié",
  saving: "Enregistrement…",
  saved: "Enregistré",
  error: "Non enregistré",
};

export function GroupEditor({
  group,
  icons,
  saveState,
  autoFocusName,
  windows,
  onChange,
  onAddFiles,
  onAddFolder,
  onAddUrl,
  onAddGroup,
  onAddStart,
  onEditApp,
  onPickIcon,
  onPin,
  onLaunchAll,
  onDuplicate,
  onRefreshIcons,
  onDelete,
}: {
  group: Group;
  icons: Record<string, string>;
  saveState: SaveState;
  autoFocusName: boolean;
  windows: boolean;
  onChange: (update: (g: Group) => Group) => void;
  onAddFiles: () => void;
  onAddFolder: () => void;
  onAddUrl: () => void;
  onAddGroup: () => void;
  onAddStart: () => void;
  onEditApp: (app: AppEntry) => void;
  onPickIcon: () => void;
  onPin: () => void;
  onLaunchAll: () => void;
  onDuplicate: () => void;
  onRefreshIcons: () => void;
  onDelete: () => void;
}) {
  const nameRef = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (autoFocusName) {
      nameRef.current?.focus();
      nameRef.current?.select();
    }
  }, [autoFocusName, group.id]);

  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    onChange((g) => {
      const from = g.apps.findIndex((a) => a.id === active.id);
      const to = g.apps.findIndex((a) => a.id === over.id);
      return { ...g, apps: moveItem(g.apps, from, to) };
    });
  };
  const removeApp = (id: string) => onChange((g) => ({ ...g, apps: g.apps.filter((a) => a.id !== id) }));
  const setIconKind = (kind: GroupIcon["kind"]) => {
    if (kind === "custom") onPickIcon();
    else onChange((g) => ({ ...g, icon: { kind } }));
  };

  return (
    <div className="editor">
      <header className="editor-head">
        <label className="sr-only" htmlFor="group-name">
          Nom du groupe
        </label>
        <input
          id="group-name"
          data-tour="group-name"
          ref={nameRef}
          className="name-input"
          value={group.name}
          maxLength={60}
          placeholder="Nom du groupe"
          spellCheck={false}
          onChange={(e) => onChange((g) => ({ ...g, name: e.target.value }))}
        />
        <span className="save-status" data-state={saveState} aria-live="polite">
          {saveState === "error" && !group.name.trim() ? "Nom requis" : SAVE_LABEL[saveState]}
        </span>
        <div className="editor-actions">
          <button type="button" className="btn btn-accent" data-tour="pin" onClick={onPin} disabled={!windows} title={windows ? undefined : "Disponible sous Windows"}>
            <Pin /> Épingler
          </button>
          <button type="button" className="btn" onClick={onLaunchAll} disabled={group.apps.length === 0}>
            <Play /> Tout lancer
          </button>
          <button type="button" className="btn btn-subtle btn-icon" onClick={onDuplicate} title="Dupliquer" aria-label="Dupliquer le groupe">
            <Copy />
          </button>
          <button type="button" className="btn btn-subtle btn-icon btn-danger" onClick={onDelete} title="Supprimer" aria-label="Supprimer le groupe">
            <Trash />
          </button>
        </div>
      </header>

      <div className="editor-body">
        <section className="card apps-card" data-tour="add-apps" aria-labelledby="apps-title">
          <div className="card-head">
            <h2 className="card-title" id="apps-title">
              Applications <span className="card-count">{group.apps.length || ""}</span>
            </h2>
            <button type="button" className="btn" onClick={onAddFiles} title="Ajouter des fichiers" aria-label="Ajouter des fichiers">
              <FolderOpen /> <span className="btn-label">Fichiers…</span>
            </button>
            <button type="button" className="btn btn-icon" onClick={onAddFolder} title="Ajouter un dossier" aria-label="Ajouter un dossier">
              <Folder />
            </button>
            <button type="button" className="btn btn-icon" onClick={onAddUrl} title="Ajouter un site web" aria-label="Ajouter un site web">
              <Globe />
            </button>
            <button type="button" className="btn btn-icon" onClick={onAddGroup} title="Ajouter un sous-groupe" aria-label="Ajouter un sous-groupe">
              <SubGroup />
            </button>
            <button type="button" className="btn" onClick={onAddStart} title="Ajouter depuis le menu Démarrer" aria-label="Ajouter depuis le menu Démarrer">
              <AppWindow /> <span className="btn-label">Menu Démarrer…</span>
            </button>
            <button
              type="button"
              className="btn btn-subtle btn-icon"
              onClick={onRefreshIcons}
              disabled={group.apps.length === 0}
              title="Actualiser les icônes"
              aria-label="Actualiser les icônes"
            >
              <Refresh />
            </button>
          </div>
          {group.apps.length === 0 ? (
            <div className="dropzone">
              <LayoutGrid />
              <div>
                Glissez ici des programmes, des raccourcis ou des documents,
                <br />
                ou choisissez-les avec les boutons ci-dessus.
              </div>
            </div>
          ) : (
            <>
              <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
                <SortableContext items={group.apps.map((a) => a.id)} strategy={rectSortingStrategy}>
                  <div className="app-grid">
                    {group.apps.map((a) => (
                      <SortableApp key={a.id} app={a} icon={icons[a.id]} onEdit={() => onEditApp(a)} onRemove={() => removeApp(a.id)} />
                    ))}
                  </div>
                </SortableContext>
              </DndContext>
              <p className="drop-hint">Glissez pour réordonner. Cliquez sur une application pour ses options.</p>
            </>
          )}
        </section>

        <div className="side-stack">
          <section className="card" data-tour="preview" aria-labelledby="preview-title">
            <div className="card-head">
              <h2 className="card-title" id="preview-title">
                Aperçu
              </h2>
            </div>
            <PreviewFit group={group}>
              <PopupView group={group} icons={icons} variant="preview" />
            </PreviewFit>
          </section>

          <section className="card" data-tour="appearance" aria-labelledby="look-title">
            <div className="card-head">
              <h2 className="card-title" id="look-title">
                Apparence
              </h2>
            </div>
            <div className="settings-grid">
              <div className="settings-row">
                <div className="settings-row-head">
                  <label htmlFor="cols">Colonnes</label>
                  <output htmlFor="cols">{group.columns}</output>
                </div>
                <input
                  id="cols"
                  className="range"
                  type="range"
                  min={MIN_COLUMNS}
                  max={MAX_COLUMNS}
                  value={group.columns}
                  onChange={(e) => onChange((g) => ({ ...g, columns: Number(e.target.value) }))}
                />
              </div>
              <div className="settings-row">
                <span className="settings-row-head">Titre</span>
                <Segmented<HeaderPosition>
                  label="Position du titre"
                  value={group.header}
                  onChange={(header) => onChange((g) => ({ ...g, header }))}
                  options={[
                    { value: "top", label: "En haut" },
                    { value: "bottom", label: "En bas" },
                    { value: "hidden", label: "Masqué" },
                  ]}
                />
              </div>
              <div className="settings-row">
                <span className="settings-row-head">Disposition</span>
                <Segmented<Layout>
                  label="Disposition"
                  value={group.layout}
                  onChange={(layout) => onChange((g) => ({ ...g, layout, columns: layout === "list" ? Math.min(g.columns, 2) : g.columns }))}
                  options={[
                    { value: "grid", label: "Grille" },
                    { value: "list", label: "Liste" },
                  ]}
                />
              </div>
              <div className="settings-row">
                <span className="settings-row-head">Ordre</span>
                <Segmented<SortOrder>
                  label="Ordre des applications"
                  value={group.sort}
                  onChange={(sort) => onChange((g) => ({ ...g, sort }))}
                  options={[
                    { value: "manual", label: "Le mien" },
                    { value: "usage", label: "Plus utilisées" },
                  ]}
                />
              </div>
              {group.layout === "grid" && (
                <Toggle label="Noms sous les icônes" checked={group.labels} onChange={(labels) => onChange((g) => ({ ...g, labels }))} />
              )}
              <div className="settings-row">
                <span className="settings-row-head">Icône dans la barre des tâches</span>
                <Segmented<GroupIcon["kind"]>
                  label="Icône du groupe"
                  value={group.icon.kind}
                  onChange={setIconKind}
                  options={[
                    { value: "grid", label: "Grille" },
                    { value: "first", label: "1re app" },
                    { value: "custom", label: "Image…" },
                  ]}
                />
                {group.icon.kind === "custom" && (
                  <span className="custom-icon-path" title={group.icon.path}>
                    {group.icon.path}
                  </span>
                )}
              </div>
              <Toggle
                label="Icône en noir et blanc"
                hint="Plus discrète dans la barre des tâches."
                checked={group.grayscale}
                onChange={(grayscale) => onChange((g) => ({ ...g, grayscale }))}
              />
              <HotkeyField value={group.hotkey} onChange={(hotkey) => onChange((g) => ({ ...g, hotkey }))} />
              <div className="settings-row">
                <span className="settings-row-head">Après « Tout lancer », disposer les fenêtres</span>
                <Segmented<Arrange>
                  label="Disposition des fenêtres après « Tout lancer »"
                  value={group.arrange}
                  onChange={(arrange) => onChange((g) => ({ ...g, arrange }))}
                  options={[
                    { value: "off", label: "Rien" },
                    { value: "columns", label: "Côte à côte" },
                    { value: "grid", label: "En grille" },
                  ]}
                />
              </div>
            </div>
          </section>
        </div>
      </div>
    </div>
  );
}

/**
 * Saisie d'un raccourci : on presse la combinaison, elle s'écrit. Retour arrière, Suppr ou
 * Échap l'effacent. Tant que la combinaison est incomplète (modificateur seul), le champ
 * montre ce qui est tenu, sans rien enregistrer.
 */
function HotkeyField({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  const [held, setHeld] = useState("");
  const onKeyDown = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === "Tab") return;
    e.preventDefault();
    if (!e.ctrlKey && !e.altKey && !e.metaKey && ["Backspace", "Delete", "Escape"].includes(e.key)) {
      setHeld("");
      onChange("");
      return;
    }
    const hotkey = hotkeyFromEvent(e);
    if (hotkey) {
      setHeld("");
      onChange(hotkey);
    } else {
      setHeld([e.ctrlKey && "Ctrl", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Win"].filter(Boolean).join("+"));
    }
  };
  return (
    <div className="field">
      <label className="field-label" htmlFor="hotkey">
        Raccourci clavier
      </label>
      <div className="input-row">
        <input
          id="hotkey"
          className="input hotkey-input"
          readOnly
          value={held ? `${held}+…` : value}
          placeholder="Cliquez, puis pressez par ex. Ctrl+Alt+1"
          onKeyDown={onKeyDown}
          onKeyUp={() => setHeld("")}
          onBlur={() => setHeld("")}
        />
        {value && (
          <button type="button" className="btn btn-icon" title="Retirer le raccourci" aria-label="Retirer le raccourci" onClick={() => onChange("")}>
            <Close />
          </button>
        )}
      </div>
    </div>
  );
}

/** Réduit l'aperçu pour qu'il tienne dans sa carte, à la taille exacte de la vraie popup. */
function PreviewFit({ group, children }: { group: Group; children: ReactNode }) {
  const ref = useRef<HTMLDivElement>(null);
  const [available, setAvailable] = useState(0);
  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    const ro = new ResizeObserver(() => setAvailable(el.clientWidth - 24));
    ro.observe(el);
    return () => ro.disconnect();
  }, []);
  const size = popupSize(group);
  const scale = available > 0 ? Math.min(1, available / size.w) : 1;
  return (
    <div ref={ref} className="preview-stage">
      <div style={{ width: size.w, height: size.h, zoom: scale }}>{children}</div>
    </div>
  );
}

function SortableApp({ app, icon, onEdit, onRemove }: { app: AppEntry; icon?: string; onEdit: () => void; onRemove: () => void }) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: app.id });
  return (
    <div
      ref={setNodeRef}
      className="app-tile"
      data-dragging={isDragging}
      style={{ transform: CSS.Transform.toString(transform), transition }}
      {...attributes}
      {...listeners}
      onClick={onEdit}
      onKeyDown={(e) => {
        listeners?.onKeyDown?.(e);
        if (e.key === "Enter") onEdit();
        if (e.key === "Delete") onRemove();
      }}
      aria-label={`${app.name}, options`}
    >
      {(app.admin || app.args) && (
        <span className="app-tile-badges">
          {app.admin && <ShieldCheck aria-label="Administrateur" />}
          {app.args && <Terminal aria-label="Arguments" />}
        </span>
      )}
      <button
        type="button"
        className="btn btn-subtle btn-icon app-tile-remove"
        aria-label={`Retirer ${app.name}`}
        title="Retirer"
        onPointerDown={(e) => e.stopPropagation()}
        onClick={(e) => {
          e.stopPropagation();
          onRemove();
        }}
      >
        <Close />
      </button>
      <AppIcon name={app.name} src={icon} size={36} />
      <span className="app-tile-name">{app.name}</span>
    </div>
  );
}
