import { DndContext, KeyboardSensor, PointerSensor, closestCenter, useSensor, useSensors, type DragEndEvent } from "@dnd-kit/core";
import { SortableContext, sortableKeyboardCoordinates, useSortable, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { Plus, Settings } from "../components/icons";
import { GroupGlyph } from "../components/ui";
import { Logo } from "../components/Logo";
import { groupSummary } from "../lib/group";
import type { Group } from "../lib/types";

export function Sidebar({
  groups,
  icons,
  groupIcons,
  selectedId,
  demo,
  onSelect,
  onCreate,
  onReorder,
  onSettings,
  updateAvailable,
}: {
  groups: Group[];
  icons: Record<string, string>;
  groupIcons: Record<string, string>;
  selectedId: string | null;
  demo: boolean;
  onSelect: (id: string) => void;
  onCreate: () => void;
  onReorder: (from: number, to: number) => void;
  onSettings: () => void;
  updateAvailable: boolean;
}) {
  const sensors = useSensors(
    useSensor(PointerSensor, { activationConstraint: { distance: 5 } }),
    useSensor(KeyboardSensor, { coordinateGetter: sortableKeyboardCoordinates }),
  );
  const onDragEnd = ({ active, over }: DragEndEvent) => {
    if (!over || active.id === over.id) return;
    const from = groups.findIndex((g) => g.id === active.id);
    const to = groups.findIndex((g) => g.id === over.id);
    if (from >= 0 && to >= 0) onReorder(from, to);
  };

  return (
    <nav className="sidebar" aria-label="Groupes">
      <div className="brand">
        <Logo className="brand-mark" />
        <span className="brand-name">Tiroir</span>
      </div>
      <button type="button" className="btn btn-subtle btn-new" data-tour="new-group" onClick={onCreate}>
        <Plus /> Nouveau groupe
      </button>
      <DndContext sensors={sensors} collisionDetection={closestCenter} onDragEnd={onDragEnd}>
        <SortableContext items={groups.map((g) => g.id)} strategy={verticalListSortingStrategy}>
          <ul className="group-list">
            {groups.map((g) => (
              <SortableGroup
                key={g.id}
                group={g}
                icons={icons}
                customIcon={g.icon.kind === "custom" ? groupIcons[g.id] : undefined}
                current={g.id === selectedId}
                onSelect={() => onSelect(g.id)}
              />
            ))}
          </ul>
        </SortableContext>
      </DndContext>
      <div className="sidebar-footer">
        <span className="demo-chip">{demo ? "Démo navigateur : rien n'est lancé" : ""}</span>
        <button
          type="button"
          className="btn btn-subtle btn-icon settings-btn"
          data-tour="settings"
          title={updateAvailable ? "Réglages · mise à jour disponible" : "Réglages"}
          aria-label={updateAvailable ? "Réglages, mise à jour disponible" : "Réglages"}
          onClick={onSettings}
        >
          <Settings />
          {updateAvailable && <span className="update-dot" aria-hidden />}
        </button>
      </div>
    </nav>
  );
}

function SortableGroup({
  group,
  icons,
  customIcon,
  current,
  onSelect,
}: {
  group: Group;
  icons: Record<string, string>;
  customIcon?: string;
  current: boolean;
  onSelect: () => void;
}) {
  const { attributes, listeners, setNodeRef, transform, transition, isDragging } = useSortable({ id: group.id });
  const apps = group.icon.kind === "first" ? group.apps.slice(0, 1) : group.apps;
  return (
    <li ref={setNodeRef} style={{ transform: CSS.Transform.toString(transform), transition }}>
      <button
        type="button"
        className="group-item"
        aria-current={current}
        data-dragging={isDragging}
        onClick={onSelect}
        {...attributes}
        {...listeners}
      >
        {customIcon ? (
          <span className="app-icon" style={{ width: 32, height: 32 }}>
            <img src={customIcon} alt="" />
          </span>
        ) : (
          <GroupGlyph names={apps.map((a) => a.name)} icons={apps.map((a) => icons[a.id])} />
        )}
        <span className="group-item-text">
          <span className="group-item-name">{group.name || "Sans nom"}</span>
          <span className="group-item-meta">{groupSummary(group)}</span>
        </span>
      </button>
    </li>
  );
}
