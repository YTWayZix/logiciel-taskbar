import { useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { placeBubble, TOUR_STEPS, type Rect } from "../lib/tour";

/** Marge autour de l'élément mis en lumière. */
const PAD = 6;
/** Images à attendre qu'une cible apparaisse (groupe tout juste créé, ~1,5 s) avant de sauter l'étape. */
const WAIT_FRAMES = 90;

function find(target: string | null): HTMLElement | null {
  return target ? document.querySelector<HTMLElement>(`[data-tour="${target}"]`) : null;
}

/**
 * Guide pas à pas : assombrit la fenêtre, découpe un trou autour de l'élément de l'étape
 * et pose une bulle à côté. Les clics hors de la bulle sont bloqués pour que le guide ne
 * se ferme pas par accident ; Échap le quitte.
 */
export function Tour({
  hasGroup,
  onCreateGroup,
  onClose,
}: {
  hasGroup: boolean;
  onCreateGroup: () => void;
  onClose: () => void;
}) {
  const [index, setIndex] = useState(0);
  const [dir, setDir] = useState<1 | -1>(1);
  const [hole, setHole] = useState<Rect | null>(null);
  const [pos, setPos] = useState<{ top: number; left: number } | null>(null);
  const [ready, setReady] = useState(false);
  const bubbleRef = useRef<HTMLDivElement>(null);
  const step = TOUR_STEPS[index];
  const last = index === TOUR_STEPS.length - 1;
  // Sans groupe, l'étape « Nouveau groupe » en crée un : la suite du guide a besoin de l'éditeur.
  const creates = step.target === "new-group" && !hasGroup;

  const go = useCallback(
    (d: 1 | -1) => {
      const next = index + d;
      if (next >= TOUR_STEPS.length) return onClose();
      if (next < 0) return;
      setDir(d);
      setReady(false);
      setIndex(next);
    },
    [index, onClose],
  );

  const measure = useCallback(() => {
    const el = find(step.target);
    const r = el?.getBoundingClientRect();
    const view = { width: window.innerWidth, height: window.innerHeight };
    const target = r
      ? {
          top: Math.max(r.top - PAD, 0),
          left: Math.max(r.left - PAD, 0),
          width: Math.min(r.width + PAD * 2, view.width),
          height: Math.min(r.height + PAD * 2, view.height),
        }
      : null;
    setHole(target);
    const b = bubbleRef.current;
    if (b) setPos(placeBubble(target, { width: b.offsetWidth, height: b.offsetHeight }, view));
  }, [step.target]);

  // Résolution de la cible : on l'attend quelques images, puis on saute l'étape dans le
  // sens du déplacement si elle n'existe pas (aucun groupe, par exemple).
  useEffect(() => {
    if (!step.target) {
      setReady(true);
      return;
    }
    let frames = 0;
    let raf = 0;
    const tick = () => {
      const el = find(step.target);
      if (el) {
        el.scrollIntoView({ block: "nearest", inline: "nearest" });
        setReady(true);
      } else if (frames++ < WAIT_FRAMES) {
        raf = requestAnimationFrame(tick);
      } else if (index + dir < 0) {
        setDir(1);
        setIndex(index + 1);
      } else if (index + dir >= TOUR_STEPS.length) {
        onClose();
      } else {
        setIndex(index + dir);
      }
    };
    tick();
    return () => cancelAnimationFrame(raf);
  }, [index, dir, step.target, onClose]);

  useLayoutEffect(() => {
    if (ready) measure();
  }, [ready, measure, creates]);

  useEffect(() => {
    if (!ready) return;
    bubbleRef.current?.focus();
    const el = find(step.target);
    const ro = new ResizeObserver(measure);
    if (el) ro.observe(el);
    if (bubbleRef.current) ro.observe(bubbleRef.current);
    window.addEventListener("resize", measure);
    window.addEventListener("scroll", measure, true);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", measure);
      window.removeEventListener("scroll", measure, true);
    };
  }, [ready, step.target, measure]);

  const primary = () => {
    if (creates) {
      onCreateGroup();
      go(1);
    } else go(1);
  };

  // Écouté sur la fenêtre : le focus peut encore être ailleurs quand le guide s'ouvre.
  const keys = useRef<(e: KeyboardEvent) => void>(() => {});
  keys.current = (e) => {
    if (e.key === "Escape") {
      e.preventDefault();
      onClose();
    } else if (e.key === "ArrowRight" || (e.key === "Enter" && e.target === bubbleRef.current)) {
      e.preventDefault();
      primary();
    } else if (e.key === "ArrowLeft") {
      e.preventDefault();
      go(-1);
    }
  };
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => keys.current(e);
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, []);

  return (
    <div className="tour">
      <div className="tour-blocker" onMouseDown={(e) => e.preventDefault()} />
      <div
        className={hole ? "tour-hole" : "tour-hole tour-hole-none"}
        style={hole ? { top: hole.top, left: hole.left, width: hole.width, height: hole.height } : undefined}
        aria-hidden
      />
      <div
        ref={bubbleRef}
        className="tour-bubble"
        role="dialog"
        aria-modal="true"
        aria-labelledby="tour-title"
        aria-describedby="tour-text"
        tabIndex={-1}
        style={{
          top: pos?.top ?? 0,
          left: pos?.left ?? 0,
          visibility: ready && pos ? "visible" : "hidden",
        }}
      >
        <p className="tour-count">
          {index + 1} / {TOUR_STEPS.length}
        </p>
        <h2 className="tour-title" id="tour-title">
          {step.title}
        </h2>
        <p className="tour-text" id="tour-text">
          {creates ? "Tu n'as encore aucun groupe. Crée le premier : le guide continue dans l'éditeur." : step.text}
        </p>
        <div className="tour-progress" aria-hidden>
          {TOUR_STEPS.map((s, i) => (
            <span key={s.title} data-on={i <= index || undefined} />
          ))}
        </div>
        <div className="tour-actions">
          {!last && (
            <button type="button" className="btn btn-subtle tour-skip" onClick={onClose}>
              Passer le guide
            </button>
          )}
          {index > 0 && (
            <button type="button" className="btn" onClick={() => go(-1)}>
              Précédent
            </button>
          )}
          <button type="button" className="btn btn-accent" onClick={primary}>
            {creates ? "Créer un groupe" : last ? "Terminer" : index === 0 ? "C'est parti" : "Suivant"}
          </button>
        </div>
      </div>
    </div>
  );
}
