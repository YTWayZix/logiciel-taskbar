// Miroir des types Rust (src-tauri/src/model.rs, state.rs). Toute modification d'un côté
// doit être reportée de l'autre.

export type Theme = "system" | "light" | "dark";
export type HeaderPosition = "top" | "bottom" | "hidden";

export type Target =
  | { kind: "path"; path: string }
  | { kind: "appsFolder"; appId: string };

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
}

export interface Group {
  id: string;
  name: string;
  apps: AppEntry[];
  columns: number;
  header: HeaderPosition;
  labels: boolean;
  icon: GroupIcon;
}

export interface Settings {
  theme: Theme;
  closeAfterLaunch: boolean;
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
