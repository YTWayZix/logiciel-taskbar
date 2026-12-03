// Guide pas à pas de la fenêtre de gestion. Les étapes visent des éléments marqués
// `data-tour="…"` ; une étape dont la cible est absente (aucun groupe sélectionné, par
// exemple) est sautée plutôt que de pointer dans le vide.

export interface TourStep {
  /** Valeur de `data-tour` de l'élément mis en lumière ; `null` = bulle centrée. */
  target: string | null;
  title: string;
  text: string;
}

export const TOUR_STEPS: TourStep[] = [
  {
    target: null,
    title: "Bienvenue dans Tiroir",
    text: "Tiroir range tes applications en groupes. Chaque groupe s'épingle dans la barre des tâches et s'ouvre en petite fenêtre au clic. Voici comment faire, en six étapes.",
  },
  {
    target: "new-group",
    title: "1. Crée un groupe",
    text: "Un groupe par usage : Jeux, Travail, Création… Ils s'affichent ici, glisse-les pour changer leur ordre.",
  },
  {
    target: "group-name",
    title: "2. Donne-lui un nom",
    text: "Clique sur le titre pour le renommer. Tout s'enregistre tout seul.",
  },
  {
    target: "add-apps",
    title: "3. Ajoute des applications",
    text: "Des fichiers (.exe, raccourcis), un dossier, un site web, un autre groupe, ou une app du menu Démarrer. Tu peux aussi glisser des fichiers directement dans la carte.",
  },
  {
    target: "appearance",
    title: "4. Règle l'apparence",
    text: "Colonnes, grille ou liste, icône du groupe, raccourci clavier pour l'ouvrir de n'importe où, et disposition des fenêtres après « Tout lancer ».",
  },
  {
    target: "preview",
    title: "5. Vérifie l'aperçu",
    text: "C'est exactement la fenêtre qui s'ouvrira depuis la barre des tâches.",
  },
  {
    target: "pin",
    title: "6. Épingle le groupe",
    text: "Tiroir crée un raccourci et t'indique comment l'épingler dans la barre des tâches. Un clic dessus ouvre le groupe ; clic droit : « Tout lancer ».",
  },
  {
    target: "settings",
    title: "Réglages",
    text: "Thème, démarrage avec Windows, sauvegarde, import depuis Taskbar Groups ou AppGroup, et mises à jour. Tu peux relancer ce guide d'ici.",
  },
];

export interface Rect {
  top: number;
  left: number;
  width: number;
  height: number;
}

export type Side = "below" | "above" | "right" | "left" | "center";

/** Espace entre la cible et la bulle, et marge minimale avec le bord de la fenêtre. */
export const TOUR_GAP = 12;

/**
 * Position de la bulle : sous la cible si elle y tient, sinon au-dessus, sinon à droite,
 * sinon à gauche ; toujours ramenée dans la fenêtre. Sans cible : centrée.
 */
export function placeBubble(
  target: Rect | null,
  bubble: { width: number; height: number },
  view: { width: number; height: number },
): { top: number; left: number; side: Side } {
  const clamp = (v: number, min: number, max: number) => Math.max(min, Math.min(v, Math.max(min, max)));
  const maxLeft = view.width - bubble.width - TOUR_GAP;
  const maxTop = view.height - bubble.height - TOUR_GAP;
  if (!target) {
    return {
      top: clamp((view.height - bubble.height) / 2, TOUR_GAP, maxTop),
      left: clamp((view.width - bubble.width) / 2, TOUR_GAP, maxLeft),
      side: "center",
    };
  }
  const centerX = target.left + target.width / 2 - bubble.width / 2;
  const centerY = target.top + target.height / 2 - bubble.height / 2;
  const below = target.top + target.height + TOUR_GAP;
  if (below + bubble.height <= view.height - TOUR_GAP) {
    return { top: below, left: clamp(centerX, TOUR_GAP, maxLeft), side: "below" };
  }
  const above = target.top - TOUR_GAP - bubble.height;
  if (above >= TOUR_GAP) {
    return { top: above, left: clamp(centerX, TOUR_GAP, maxLeft), side: "above" };
  }
  const right = target.left + target.width + TOUR_GAP;
  if (right + bubble.width <= view.width - TOUR_GAP) {
    return { top: clamp(centerY, TOUR_GAP, maxTop), left: right, side: "right" };
  }
  const left = target.left - TOUR_GAP - bubble.width;
  if (left >= TOUR_GAP) {
    return { top: clamp(centerY, TOUR_GAP, maxTop), left, side: "left" };
  }
  // Cible plus grande que l'écran : la bulle se pose en bas, par-dessus.
  return { top: maxTop, left: clamp(centerX, TOUR_GAP, maxLeft), side: "center" };
}
