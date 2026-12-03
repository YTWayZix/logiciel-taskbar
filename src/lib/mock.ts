// Bouchon en mémoire, utilisé hors de Tauri (navigateur, Vitest). Données d'exemple
// réalistes pour juger l'interface ; rien n'est lancé.

import type { Api } from "./api";
import { hueFor, initial, newGroup, newId } from "./group";
import type { AppEntry, AppState, Group, ResolvedApp, Settings, StartApp, Target } from "./types";

function tile(name: string): string {
  const hue = hueFor(name);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">
<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">
<stop offset="0" stop-color="hsl(${hue} 70% 58%)"/><stop offset="1" stop-color="hsl(${(hue + 30) % 360} 70% 42%)"/>
</linearGradient></defs>
<rect x="4" y="4" width="56" height="56" rx="14" fill="url(#g)"/>
<text x="32" y="42" font-family="Segoe UI, system-ui, sans-serif" font-size="26" font-weight="600" fill="#fff" text-anchor="middle">${initial(name)}</text>
</svg>`;
  return `data:image/svg+xml;utf8,${encodeURIComponent(svg)}`;
}

const app = (name: string, target: Target): AppEntry => ({ id: newId(), name, target, args: "", admin: false, workDir: "", launches: 0 });
const exe = (name: string, path: string) => app(name, { kind: "path", path });
const uwp = (name: string, appId: string) => app(name, { kind: "appsFolder", appId });

function sample(): Group[] {
  const work: Group = {
    ...newGroup("Travail"),
    apps: [
      exe("Visual Studio Code", "C:\\Program Files\\Microsoft VS Code\\Code.exe"),
      uwp("Terminal", "Microsoft.WindowsTerminal_8wekyb3d8bbwe!App"),
      exe("Figma", "C:\\Users\\vous\\AppData\\Local\\Figma\\Figma.exe"),
      uwp("Outlook", "Microsoft.OutlookForWindows_8wekyb3d8bbwe!App"),
      exe("Slack", "C:\\Users\\vous\\AppData\\Local\\slack\\slack.exe"),
      exe("Notion", "C:\\Users\\vous\\AppData\\Local\\Programs\\Notion\\Notion.exe"),
    ],
  };
  const creative: Group = {
    ...newGroup("Création"),
    columns: 3,
    apps: [
      exe("Photoshop", "C:\\Program Files\\Adobe\\Photoshop\\Photoshop.exe"),
      exe("Illustrator", "C:\\Program Files\\Adobe\\Illustrator\\Illustrator.exe"),
      exe("Blender", "C:\\Program Files\\Blender Foundation\\Blender\\blender.exe"),
    ],
  };
  const games: Group = {
    ...newGroup("Jeux"),
    header: "bottom",
    apps: [exe("Steam", "C:\\Program Files (x86)\\Steam\\steam.exe"), uwp("Xbox", "Microsoft.GamingApp_8wekyb3d8bbwe!Microsoft.Xbox.App")],
  };
  return [work, creative, games];
}

const START_APPS: StartApp[] = [
  "Calculatrice", "Paint", "Bloc-notes", "Paramètres", "Photos", "Horloge", "Microsoft Edge",
  "Explorateur de fichiers", "Outil Capture d'écran", "Spotify", "Discord", "Firefox",
].map((name) => ({ name, appId: `Demo.${name.replace(/\W/g, "")}!App` }));

export function mockApi(): Api {
  let groups = sample();
  let settings: Settings = { theme: "system", closeAfterLaunch: true, checkUpdates: true };
  let autostart = true;
  const icons: Record<string, string> = {};
  for (const g of groups) for (const a of g.apps) icons[a.id] = tile(a.name);

  const state = (warning: string | null = null): AppState => ({
    groups: structuredClone(groups),
    settings: { ...settings },
    icons: { ...icons },
    groupIcons: {},
    accent: "#0067C0",
    windows: false,
    vibrancy: false,
    version: "0.1.0",
    warning,
  });
  const delay = <T>(v: T) => new Promise<T>((r) => setTimeout(() => r(v), 60));
  const resolve = (name: string, target: Target): ResolvedApp => {
    const entry = app(name, target);
    icons[entry.id] = tile(name);
    return { entry, icon: icons[entry.id] };
  };

  return {
    getState: () => delay(state()),
    async saveGroup(group) {
      if (!group.name.trim()) throw "Le groupe doit avoir un nom.";
      const i = groups.findIndex((g) => g.id === group.id);
      if (i >= 0) groups[i] = structuredClone(group);
      else groups.push(structuredClone(group));
      return delay(state());
    },
    async deleteGroup(id) {
      groups = groups.filter((g) => g.id !== id);
      return delay(state());
    },
    async refreshIcons() {
      return delay(state());
    },
    async duplicateGroup(id) {
      const i = groups.findIndex((g) => g.id === id);
      if (i < 0) throw "Ce groupe n'existe plus.";
      const src = groups[i];
      const copy: Group = { ...structuredClone(src), id: newId(), name: `${src.name} (copie)` };
      copy.apps = copy.apps.map((a, k) => {
        const id2 = newId();
        icons[id2] = icons[src.apps[k].id];
        return { ...a, id: id2 };
      });
      groups.splice(i + 1, 0, copy);
      return delay(state());
    },
    async reorderGroups(ids) {
      groups = [...ids.map((id) => groups.find((g) => g.id === id)!).filter(Boolean), ...groups.filter((g) => !ids.includes(g.id))];
      return delay(state());
    },
    async setSettings(next) {
      settings = { ...next };
      return delay(state());
    },
    resolvePaths: (paths) =>
      delay(paths.map((p) => resolve(p.split(/[\\/]/).pop()!.replace(/\.[^.]+$/, ""), { kind: "path", path: p }))),
    resolveTarget: (name, target) =>
      delay(
        resolve(
          name ?? (target.kind === "url" ? new URL(target.url).hostname : target.kind === "group" ? (groups.find((g) => g.id === target.groupId)?.name ?? "Groupe") : "App"),
          target,
        ),
      ),
    pickFolder: async () => "C:\\Users\\vous\\Documents",
    resolveStartApps: (apps) => delay(apps.map((a) => resolve(a.name, { kind: "appsFolder", appId: a.appId }))),
    listStartApps: () => new Promise((r) => setTimeout(() => r(START_APPS), 400)),
    launchApp: async (groupId, appId) => console.info("lancement (démo)", groupId, appId),
    launchAll: async (groupId) => console.info("tout lancer (démo)", groupId),
    pinGroup: async () => {
      throw "Disponible sous Windows uniquement.";
    },
    exportGroups: async (_path, ids) => (ids ?? groups).length,
    importGroups: async () => delay(state("Import indisponible en démo.")),
    importForeign: async () => delay(state("Import indisponible en démo.")),
    // `?maj` dans l'adresse simule une nouvelle version, pour voir le bandeau.
    checkUpdate: async () =>
      delay(
        location.search.includes("maj")
          ? { version: "0.2.0", notes: "", page: "https://github.com/", setupUrl: null, sumsUrl: null, canInstall: true }
          : null,
      ),
    installUpdate: async () => {
      throw new Error("Mise à jour indisponible en démo.");
    },
    getAutostart: async () => autostart,
    setAutostart: async (enabled) => (autostart = enabled),
    popupGroup: async () => new URLSearchParams(location.search).get("group") ?? groups[0]?.id ?? null,
    popupReady: async () => {},
    hidePopup: async () => {},
    openManager: async () => {},
    pickFiles: async () => ["C:\\Program Files\\Notepad++\\notepad++.exe", "C:\\Program Files\\7-Zip\\7zFM.exe"],
    pickSavePath: async ({ defaultPath }) => defaultPath,
    on: async () => () => {},
    onFileDrop: async () => () => {},
  };
}
