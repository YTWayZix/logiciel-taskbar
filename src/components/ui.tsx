import { createContext, useCallback, useContext, useEffect, useRef, useState, type ReactNode } from "react";
import { CircleAlert, Info } from "lucide-react";
import { hueFor, initial } from "../lib/group";

export function AppIcon({ name, src, size = 32 }: { name: string; src?: string | null; size?: number }) {
  if (src) {
    return (
      <span className="app-icon" style={{ width: size, height: size }}>
        <img src={src} alt="" draggable={false} />
      </span>
    );
  }
  const hue = hueFor(name);
  return (
    <span
      className="app-icon app-icon-initial"
      aria-hidden
      style={{
        width: size,
        height: size,
        fontSize: Math.round(size * 0.45),
        background: `linear-gradient(135deg, hsl(${hue} 60% 55%), hsl(${(hue + 30) % 360} 60% 40%))`,
      }}
    >
      {initial(name)}
    </span>
  );
}

/** Aperçu de l'icône d'un groupe : la grille des quatre premières apps, comme le .ico. */
export function GroupGlyph({ icons, names, size = 32 }: { icons: (string | null | undefined)[]; names: string[]; size?: number }) {
  if (names.length === 0) {
    return (
      <span
        className="group-glyph group-glyph-empty"
        style={{ width: size, height: size }}
        aria-hidden
      />
    );
  }
  if (names.length === 1) return <AppIcon name={names[0]} src={icons[0]} size={size} />;
  const cell = Math.floor((size - 2) / 2);
  return (
    <span className="group-glyph" style={{ width: size, height: size, gridTemplateColumns: `${cell}px ${cell}px` }} aria-hidden>
      {names.slice(0, 4).map((n, i) => (
        <AppIcon key={i} name={n} src={icons[i]} size={cell} />
      ))}
    </span>
  );
}

export function Toggle({
  label,
  hint,
  checked,
  onChange,
}: {
  label: string;
  hint?: string;
  checked: boolean;
  onChange: (v: boolean) => void;
}) {
  return (
    <label className="toggle">
      <span className="toggle-text">
        <span>{label}</span>
        {hint && <span className="toggle-hint">{hint}</span>}
      </span>
      <button type="button" role="switch" aria-checked={checked} className="switch" onClick={() => onChange(!checked)} />
    </label>
  );
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
}: {
  value: T;
  options: { value: T; label: string }[];
  onChange: (v: T) => void;
  label: string;
}) {
  return (
    <div className="segmented" role="group" aria-label={label}>
      {options.map((o) => (
        <button key={o.value} type="button" aria-pressed={o.value === value} onClick={() => onChange(o.value)}>
          {o.label}
        </button>
      ))}
    </div>
  );
}

/** `<dialog>` natif, ouvert en modal tant que `open` est vrai. Échap ou clic hors cadre ferment. */
export function Dialog({
  open,
  onClose,
  children,
  width,
  labelledBy,
}: {
  open: boolean;
  onClose: () => void;
  children: ReactNode;
  width?: number;
  labelledBy?: string;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  }, [open]);
  return (
    <dialog
      ref={ref}
      className="dialog"
      aria-labelledby={labelledBy}
      style={width ? { width: `min(${width}px, calc(100vw - 48px))` } : undefined}
      onCancel={(e) => {
        e.preventDefault();
        onClose();
      }}
      onMouseDown={(e) => {
        if (e.target === ref.current) onClose();
      }}
    >
      {open && children}
    </dialog>
  );
}

// ---------- Notifications ----------
type Toast = { id: number; kind: "error" | "info"; text: string };
const ToastContext = createContext<(kind: Toast["kind"], text: string) => void>(() => {});

export function ToastProvider({ children }: { children: ReactNode }) {
  const [toasts, setToasts] = useState<Toast[]>([]);
  const push = useCallback((kind: Toast["kind"], text: string) => {
    const id = Date.now() + Math.random();
    setToasts((t) => [...t.slice(-2), { id, kind, text }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), kind === "error" ? 7000 : 4000);
  }, []);
  return (
    <ToastContext.Provider value={push}>
      {children}
      <div className="toasts" role="status" aria-live="polite">
        {toasts.map((t) => (
          <div key={t.id} className={`toast toast-${t.kind}`}>
            {t.kind === "error" ? <CircleAlert /> : <Info />}
            <span>{t.text}</span>
          </div>
        ))}
      </div>
    </ToastContext.Provider>
  );
}

export const useToast = () => useContext(ToastContext);
