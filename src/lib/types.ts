// Miroir des types Rust (src-tauri/src/model.rs, state.rs). Toute modification d'un côté
// doit être reportée de l'autre.

export type Theme = "system" | "light" | "dark";
export type HeaderPosition = "top" | "bottom" | "hidden";
export type Arrange = "off" | "columns" | "grid";
export type Layout = "grid" | "list";
export type SortOrder = "manual" | "usage";

export type Target =
  | { kind: "path"; path: string }
  | { kind: "appsFolder"; appId: string }
  | { kind: "url"; url: string }
  | { kind: "group"; groupId: string };

export type GroupIcon =
  | { kind: "grid" }
  | { kind: "first" }
  | { kind: "custom"; path: string };

export interface AppEntry {
  id: string;
  name: string;
  target: Target;
  args: string;
  admin: boolean;
  /** Dossier de travail ; vide = celui de l'exécutable. */
  workDir: string;
  /** Lancements depuis Tiroir (tenu par Rust). */
  launches: number;
}

export interface Group {
  id: string;
  name: string;
  apps: AppEntry[];
  columns: number;
  header: HeaderPosition;
  labels: boolean;
  icon: GroupIcon;
  layout: Layout;
  sort: SortOrder;
  grayscale: boolean;
  /** Raccourci global qui ouvre la popup (« Ctrl+Alt+1 »), vide si aucun. */
  hotkey: string;
  /** Après « Tout lancer », disposition des fenêtres apparues (mode session). */
  arrange: Arrange;
}

export interface Settings {
  theme: Theme;
  closeAfterLaunch: boolean;
  checkUpdates: boolean;
  /** Guide pas à pas déjà vu (terminé ou passé). */
  tourDone: boolean;
}

export interface AppState {
  groups: Group[];
  settings: Settings;
  /** id d'entrée → data URL PNG */
  icons: Record<string, string>;
  /** id de groupe → data URL PNG de l'icône composée */
  groupIcons: Record<string, string>;
  accent: string | null;
  windows: boolean;
  vibrancy: boolean;
  /** Version de Tiroir qui tourne. */
  version: string;
  warning: string | null;
}

export interface StartApp {
  name: string;
  appId: string;
}

export interface ResolvedApp {
  entry: AppEntry;
  icon: string | null;
}

export const MIN_COLUMNS = 1;
export const MAX_COLUMNS = 8;

export interface UpdateInfo {
  version: string;
  notes: string;
  page: string;
  /** Version installée : l'installateur peut être lancé. Portable : on ouvre la page. */
  canInstall: boolean;
}
