// Accès au cœur Rust. Hors de Tauri (navigateur, tests), bascule sur un bouchon en mémoire :
// l'interface se développe et se vérifie sans Windows.

import type { AppState, Group, ResolvedApp, Settings, StartApp, Target, UpdateInfo } from "./types";
import { mockApi } from "./mock";

export interface Api {
  getState(): Promise<AppState>;
  saveGroup(group: Group): Promise<AppState>;
  deleteGroup(id: string): Promise<AppState>;
  duplicateGroup(id: string): Promise<AppState>;
  refreshIcons(id: string): Promise<AppState>;
  reorderGroups(ids: string[]): Promise<AppState>;
  setSettings(settings: Settings): Promise<AppState>;
  resolvePaths(paths: string[]): Promise<ResolvedApp[]>;
  resolveStartApps(apps: StartApp[]): Promise<ResolvedApp[]>;
  resolveTarget(name: string | null, target: Target): Promise<ResolvedApp>;
  pickFolder(title: string): Promise<string | null>;
  listStartApps(): Promise<StartApp[]>;
  launchApp(groupId: string, appId: string, fromPopup: boolean): Promise<void>;
  launchAll(groupId: string): Promise<void>;
  pinGroup(groupId: string): Promise<string>;
  exportGroups(path: string, ids?: string[]): Promise<number>;
  importGroups(path: string): Promise<AppState>;
  importForeign(path: string): Promise<AppState>;
  checkUpdate(): Promise<UpdateInfo | null>;
  installUpdate(): Promise<void>;
  getAutostart(): Promise<boolean>;
  setAutostart(enabled: boolean): Promise<boolean>;
  popupGroup(): Promise<string | null>;
  popupReady(): Promise<void>;
  hidePopup(): Promise<void>;
  openManager(groupId?: string): Promise<void>;
  /** Boîtes de dialogue de fichiers. `null` : annulé. */
  pickFiles(opts: { title: string; filters?: { name: string; extensions: string[] }[]; multiple?: boolean }): Promise<string[] | null>;
  pickSavePath(opts: { title: string; defaultPath: string }): Promise<string | null>;
  /** Événements poussés par Rust. Rend la fonction de désabonnement. */
  on(event: "popup:show" | "manager:select", handler: (groupId: string) => void): Promise<() => void>;
  /** Fichiers glissés depuis l'Explorateur sur la fenêtre. */
  onFileDrop(handler: (paths: string[]) => void): Promise<() => void>;
}

export const isTauri = (): boolean => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

function tauriApi(): Api {
  // Imports dynamiques : le bundle navigateur n'en dépend pas.
  const core = () => import("@tauri-apps/api/core");
  const call = async <T>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
    (await core()).invoke<T>(cmd, args);

  return {
    getState: () => call("get_state"),
    saveGroup: (group) => call("save_group", { group }),
    deleteGroup: (id) => call("delete_group", { id }),
    duplicateGroup: (id) => call("duplicate_group", { id }),
    refreshIcons: (id) => call("refresh_icons", { id }),
    reorderGroups: (ids) => call("reorder_groups", { ids }),
    setSettings: (settings) => call("set_settings", { settings }),
    resolvePaths: (paths) => call("resolve_paths", { paths }),
    resolveStartApps: (apps) => call("resolve_start_apps", { apps }),
    resolveTarget: (name, target) => call("resolve_target", { name, target }),
    async pickFolder(title) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const picked = await open({ title, directory: true, multiple: false });
      return typeof picked === "string" ? picked : null;
    },
    listStartApps: () => call("list_start_apps"),
    launchApp: (groupId, appId, fromPopup) => call("launch_app", { groupId, appId, fromPopup }),
    launchAll: (groupId) => call("launch_all", { groupId }),
    pinGroup: (groupId) => call("pin_group", { groupId }),
    exportGroups: (path, ids) => call("export_groups", { path, ids: ids ?? null }),
    importGroups: (path) => call("import_groups", { path }),
    importForeign: (path) => call("import_foreign", { path }),
    checkUpdate: () => call("check_update"),
    installUpdate: () => call("install_update"),
    getAutostart: () => call("get_autostart"),
    setAutostart: (enabled) => call("set_autostart", { enabled }),
    popupGroup: () => call("popup_group"),
    popupReady: () => call("popup_ready"),
    hidePopup: () => call("hide_popup"),
    openManager: (groupId) => call("open_manager", { groupId: groupId ?? null }),
    async pickFiles({ title, filters, multiple = true }) {
      const { open } = await import("@tauri-apps/plugin-dialog");
      const picked = await open({ title, filters, multiple, directory: false });
      if (picked === null) return null;
      return Array.isArray(picked) ? picked : [picked];
    },
    async pickSavePath({ title, defaultPath }) {
      const { save } = await import("@tauri-apps/plugin-dialog");
      return save({ title, defaultPath, filters: [{ name: "Export Tiroir", extensions: ["json"] }] });
    },
    async on(event, handler) {
      const { getCurrentWebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      return getCurrentWebviewWindow().listen<string>(event, (e) => handler(e.payload));
    },
    async onFileDrop(handler) {
      const { getCurrentWebview } = await import("@tauri-apps/api/webview");
      return getCurrentWebview().onDragDropEvent((e) => {
        if (e.payload.type === "drop" && e.payload.paths.length > 0) handler(e.payload.paths);
      });
    },
  };
}

export const api: Api = isTauri() ? tauriApi() : mockApi();

/** Message lisible d'une erreur renvoyée par Rust (chaîne) ou levée en JS. */
export function errorText(e: unknown): string {
  if (typeof e === "string") return e;
  if (e instanceof Error) return e.message;
  return "Une erreur inattendue s'est produite.";
}
