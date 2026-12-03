import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useToast } from "../components/ui";
import { Logo } from "../components/Logo";
import { Close, Refresh } from "../components/icons";
import { api, errorText, isTauri } from "../lib/api";
import { addApps, moveItem, newGroup, targetKey } from "../lib/group";
import { applyAppearance } from "../lib/theme";
import type { AppEntry, AppState, Group, ResolvedApp, Settings, UpdateInfo } from "../lib/types";
import { AppDialog, ConfirmDialog, PinDialog, SettingsDialog, StartAppsDialog, UrlDialog, GroupPickDialog } from "./dialogs";
import { GroupEditor, type SaveState } from "./GroupEditor";
import { Sidebar } from "./Sidebar";
import { Tour } from "./Tour";
import "./manager.css";

const SAVE_DELAY = 450;
const ICON_FILTERS = [{ name: "Images et programmes", extensions: ["ico", "png", "jpg", "jpeg", "exe", "dll"] }];

export function Manager() {
  const toast = useToast();
  const [state, setState] = useState<AppState | null>(null);
  const [draft, setDraft] = useState<Group | null>(null);
  const [saveState, setSaveState] = useState<SaveState>("idle");
  const [justCreated, setJustCreated] = useState<string | null>(null);
  /** Icônes d'apps ajoutées mais pas encore enregistrées. */
  const [freshIcons, setFreshIcons] = useState<Record<string, string>>({});

  const [startOpen, setStartOpen] = useState(false);
  const [urlOpen, setUrlOpen] = useState(false);
  const [subOpen, setSubOpen] = useState(false);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [editingApp, setEditingApp] = useState<AppEntry | null>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [pin, setPin] = useState<{ name: string; path: string } | null>(null);
  const [update, setUpdate] = useState<UpdateInfo | null>(null);
  const [installing, setInstalling] = useState(false);
  // « Plus tard » masque le bandeau seulement : la mise à jour reste dans les Réglages.
  const [bannerHidden, setBannerHidden] = useState(false);
  const [tourOpen, setTourOpen] = useState(false);

  // Enregistrement automatique : chaque modification incrémente `version` ; une réponse
  // n'efface l'état « modifié » que si rien n'a bougé pendant l'aller-retour.
  const version = useRef(0);
  const timer = useRef<number | undefined>(undefined);
  const draftRef = useRef<Group | null>(null);
  draftRef.current = draft;

  const report = useCallback(
    (s: AppState) => {
      setState(s);
      applyAppearance(s);
      if (s.warning) toast("info", s.warning);
    },
    [toast],
  );

  useEffect(() => {
    api.getState().then((s) => {
      report(s);
      setDraft(s.groups[0] ? structuredClone(s.groups[0]) : null);
      // Vérification discrète : sans réseau, on n'ennuie personne avec une erreur.
      if (s.settings.checkUpdates) api.checkUpdate().then(setUpdate, () => {});
      if (!s.settings.tourDone) setTourOpen(true);
    }, (e) => toast("error", errorText(e)));
  }, [report, toast]);

  const persist = useCallback(
    async (group: Group) => {
      window.clearTimeout(timer.current);
      timer.current = undefined;
      if (!group.name.trim()) {
        setSaveState("error");
        return;
      }
      const v = version.current;
      setSaveState("saving");
      try {
        report(await api.saveGroup(group));
        if (version.current === v) setSaveState("saved");
      } catch (e) {
        setSaveState("error");
        toast("error", errorText(e));
      }
    },
    [report, toast],
  );

  /** Enregistre tout de suite ce qui attend (changement de groupe, action système). */
  const flush = useCallback(async () => {
    if (timer.current !== undefined && draftRef.current) await persist(draftRef.current);
  }, [persist]);

  const edit = useCallback(
    (update: (g: Group) => Group) => {
      setDraft((d) => {
        if (!d) return d;
        const next = update(d);
        version.current += 1;
        window.clearTimeout(timer.current);
        timer.current = window.setTimeout(() => void persist(next), SAVE_DELAY);
        return next;
      });
      setSaveState("pending");
    },
    [persist],
  );

  const select = useCallback(
    async (id: string, s?: AppState) => {
      await flush();
      const source = s ?? state;
      const g = source?.groups.find((x) => x.id === id);
      setDraft(g ? structuredClone(g) : null);
      setSaveState("idle");
    },
    [flush, state],
  );

  // « Modifier » depuis la popup
  useEffect(() => {
    const off = api.on("manager:select", (id) => {
      void api.getState().then((s) => {
        report(s);
        void select(id, s);
      });
    });
    return () => void off.then((f) => f());
  }, [report, select]);

  const icons = useMemo(() => ({ ...(state?.icons ?? {}), ...freshIcons }), [state, freshIcons]);
  // La colonne de gauche montre le brouillon en direct (nom, apps).
  const groups = useMemo(
    () => (state?.groups ?? []).map((g) => (draft && g.id === draft.id ? draft : g)),
    [state, draft],
  );

  const addResolved = useCallback(
    (resolved: ResolvedApp[]) => {
      setFreshIcons((m) => {
        const n = { ...m };
        for (const r of resolved) if (r.icon) n[r.entry.id] = r.icon;
        return n;
      });
      let skipped = 0;
      edit((g) => {
        const res = addApps(g, resolved.map((r) => r.entry));
        skipped = res.skipped;
        return res.group;
      });
      if (skipped > 0) toast("info", skipped === 1 ? "Une application était déjà dans le groupe." : `${skipped} applications étaient déjà dans le groupe.`);
    },
    [edit, toast],
  );

  const create = useCallback(
    async (apps: AppEntry[] = []) => {
      await flush();
      const g = { ...newGroup(), apps };
      try {
        const s = await api.saveGroup(g);
        report(s);
        setDraft(structuredClone(s.groups.find((x) => x.id === g.id) ?? g));
        setJustCreated(g.id);
        setSaveState("idle");
      } catch (e) {
        toast("error", errorText(e));
      }
    },
    [flush, report, toast],
  );

  // Fichiers glissés depuis l'Explorateur
  useEffect(() => {
    const off = api.onFileDrop(async (paths) => {
      try {
        const resolved = await api.resolvePaths(paths);
        if (draftRef.current) addResolved(resolved);
        else {
          setFreshIcons((m) => ({ ...m, ...Object.fromEntries(resolved.filter((r) => r.icon).map((r) => [r.entry.id, r.icon!])) }));
          await create(resolved.map((r) => r.entry));
        }
      } catch (e) {
        toast("error", errorText(e));
      }
    });
    return () => void off.then((f) => f());
  }, [addResolved, create, toast]);

  if (!state) return null;

  const run = async <T,>(p: Promise<T>): Promise<T | undefined> => {
    try {
      return await p;
    } catch (e) {
      toast("error", errorText(e));
      return undefined;
    }
  };

  const onAddFiles = async () => {
    const paths = await run(api.pickFiles({ title: "Ajouter des applications", multiple: true }));
    if (!paths?.length) return;
    const resolved = await run(api.resolvePaths(paths));
    if (resolved) addResolved(resolved);
  };

  const onAddFolder = async () => {
    const dir = await run(api.pickFolder("Ajouter un dossier"));
    if (!dir) return;
    const resolved = await run(api.resolvePaths([dir]));
    if (resolved) addResolved(resolved);
  };

  const onAddUrl = async (url: string, name: string) => {
    setUrlOpen(false);
    const resolved = await run(api.resolveTarget(name || null, { kind: "url", url }));
    if (resolved) addResolved([resolved]);
  };

  const onAddGroup = async (groupId: string, name: string) => {
    setSubOpen(false);
    const resolved = await run(api.resolveTarget(name, { kind: "group", groupId }));
    if (resolved) addResolved([resolved]);
  };

  const onPickIcon = async () => {
    const [path] = (await run(api.pickFiles({ title: "Choisir l'icône du groupe", filters: ICON_FILTERS, multiple: false }))) ?? [];
    if (path) edit((g) => ({ ...g, icon: { kind: "custom", path } }));
  };

  const onReorder = (from: number, to: number) => {
    const ordered = moveItem(state.groups, from, to);
    setState({ ...state, groups: ordered });
    void run(api.reorderGroups(ordered.map((g) => g.id))).then((s) => s && report(s));
  };

  const onDelete = async () => {
    if (!draft) return;
    setConfirmDelete(false);
    window.clearTimeout(timer.current);
    timer.current = undefined;
    const index = state.groups.findIndex((g) => g.id === draft.id);
    const s = await run(api.deleteGroup(draft.id));
    if (!s) return;
    report(s);
    const next = s.groups[Math.min(index, s.groups.length - 1)];
    setDraft(next ? structuredClone(next) : null);
    setSaveState("idle");
  };

  const onDuplicate = async () => {
    if (!draft) return;
    await flush();
    const before = new Set(state.groups.map((g) => g.id));
    const s = await run(api.duplicateGroup(draft.id));
    if (!s) return;
    report(s);
    const copy = s.groups.find((g) => !before.has(g.id));
    if (copy) void select(copy.id, s);
  };

  const onRefreshIcons = async () => {
    if (!draft) return;
    await flush();
    const s = await run(api.refreshIcons(draft.id));
    if (!s) return;
    setFreshIcons({});
    report(s);
    if (!s.warning) toast("info", "Icônes actualisées.");
  };

  const onPin = async () => {
    if (!draft) return;
    await flush();
    const path = await run(api.pinGroup(draft.id));
    if (path !== undefined) setPin({ name: draft.name, path });
  };

  const onSettings = async (settings: Settings) => {
    const s = await run(api.setSettings(settings));
    if (s) report(s);
  };

  const endTour = async () => {
    setTourOpen(false);
    if (!state.settings.tourDone) await onSettings({ ...state.settings, tourDone: true });
  };

  const onExport = async () => {
    const path = await run(api.pickSavePath({ title: "Exporter les groupes", defaultPath: "groupes.tiroir.json" }));
    if (!path) return;
    const n = await run(api.exportGroups(path));
    if (n !== undefined) toast("info", n === 1 ? "1 groupe exporté." : `${n} groupes exportés.`);
  };

  const onImport = async () => {
    const [path] = (await run(api.pickFiles({ title: "Importer des groupes", filters: [{ name: "Export Tiroir", extensions: ["json"] }], multiple: false }))) ?? [];
    if (!path) return;
    await flush();
    const before = state.groups.length;
    const s = await run(api.importGroups(path));
    if (!s) return;
    report(s);
    const added = s.groups.length - before;
    if (added > 0) toast("info", added === 1 ? "1 groupe importé." : `${added} groupes importés.`);
  };

  const onImportForeign = async (folder: boolean) => {
    const title = "Importer depuis Taskbar Groups ou AppGroup";
    const path = folder
      ? await run(api.pickFolder(title))
      : ((await run(api.pickFiles({ title, filters: [{ name: "Taskbar Groups, AppGroup", extensions: ["xml", "json", "agz", "zip"] }], multiple: false }))) ?? [])[0];
    if (!path) return;
    await flush();
    const before = state.groups.length;
    const s = await run(api.importForeign(path));
    if (!s) return;
    report(s);
    const added = s.groups.length - before;
    if (added > 0) toast("info", added === 1 ? "1 groupe importé." : `${added} groupes importés.`);
  };

  const onCheckUpdate = async () => {
    const found = await run(api.checkUpdate());
    if (found === undefined) return;
    setUpdate(found);
    if (!found) toast("info", `Tiroir est à jour (version ${state.version}).`);
  };

  const onInstallUpdate = async () => {
    setInstalling(true);
    await flush();
    await run(api.installUpdate());
    setInstalling(false);
  };

  const existing = new Set(draft?.apps.map((a) => targetKey(a.target)) ?? []);

  return (
    <div className="manager">
      <Sidebar
        groups={groups}
        icons={icons}
        groupIcons={state.groupIcons}
        selectedId={draft?.id ?? null}
        demo={!isTauri()}
        onSelect={(id) => void select(id)}
        onCreate={() => void create()}
        onReorder={onReorder}
        onSettings={() => setSettingsOpen(true)}
        updateAvailable={update !== null}
      />
      <main className="main">
        {update && !bannerHidden && (
          <div className="update-bar" role="status">
            <Refresh />
            <span>
              Tiroir {update.version} est disponible <span className="update-bar-current">(vous avez la {state.version})</span>
            </span>
            <button type="button" className="btn btn-accent" disabled={installing} onClick={() => void onInstallUpdate()}>
              {installing ? "Téléchargement…" : update.canInstall ? "Installer" : "Télécharger"}
            </button>
            <button type="button" className="btn btn-subtle btn-icon" title="Plus tard" aria-label="Plus tard" onClick={() => setBannerHidden(true)}>
              <Close />
            </button>
          </div>
        )}
        {draft ? (
          <GroupEditor
            group={draft}
            icons={icons}
            saveState={saveState}
            autoFocusName={justCreated === draft.id}
            windows={state.windows}
            onChange={edit}
            onAddFiles={() => void onAddFiles()}
            onAddFolder={() => void onAddFolder()}
            onAddUrl={() => setUrlOpen(true)}
            onAddGroup={() => setSubOpen(true)}
            onAddStart={() => setStartOpen(true)}
            onEditApp={setEditingApp}
            onPickIcon={() => void onPickIcon()}
            onPin={() => void onPin()}
            onLaunchAll={() => void flush().then(() => run(api.launchAll(draft.id)))}
            onDuplicate={() => void onDuplicate()}
            onRefreshIcons={() => void onRefreshIcons()}
            onDelete={() => setConfirmDelete(true)}
          />
        ) : (
          <Welcome onCreate={() => void create()} />
        )}
      </main>

      <StartAppsDialog
        open={startOpen}
        existing={existing}
        onClose={() => setStartOpen(false)}
        onAdd={async (apps) => {
          setStartOpen(false);
          const resolved = await run(api.resolveStartApps(apps));
          if (resolved) addResolved(resolved);
        }}
      />
      <GroupPickDialog
        open={subOpen}
        groups={state.groups.filter((g) => g.id !== draft?.id).map((g) => ({ id: g.id, name: g.name, icon: state.groupIcons[g.id] }))}
        onClose={() => setSubOpen(false)}
        onPick={(id, name) => void onAddGroup(id, name)}
      />
      <UrlDialog open={urlOpen} onClose={() => setUrlOpen(false)} onAdd={(url, name) => void onAddUrl(url, name)} />
      <AppDialog
        app={editingApp}
        onPickFolder={() => api.pickFolder("Dossier de travail")}
        icon={editingApp ? icons[editingApp.id] : undefined}
        onClose={() => setEditingApp(null)}
        onSave={(app) => {
          setEditingApp(null);
          edit((g) => ({ ...g, apps: g.apps.map((a) => (a.id === app.id ? app : a)) }));
        }}
        onRemove={(id) => {
          setEditingApp(null);
          edit((g) => ({ ...g, apps: g.apps.filter((a) => a.id !== id) }));
        }}
      />
      <SettingsDialog
        open={settingsOpen}
        settings={state.settings}
        windows={state.windows}
        onClose={() => setSettingsOpen(false)}
        onChange={(s) => void onSettings(s)}
        onExport={() => void onExport()}
        onImport={() => void onImport()}
        onImportForeign={(folder) => void onImportForeign(folder)}
        version={state.version}
        update={update}
        installing={installing}
        onCheckUpdate={() => void onCheckUpdate()}
        onInstallUpdate={() => void onInstallUpdate()}
        onStartTour={() => {
          setSettingsOpen(false);
          setTourOpen(true);
        }}
      />
      {tourOpen && <Tour hasGroup={draft !== null} onCreateGroup={() => void create()} onClose={() => void endTour()} />}
      <ConfirmDialog
        open={confirmDelete}
        title={`Supprimer « ${draft?.name ?? ""} » ?`}
        text="Le groupe et son raccourci seront effacés. Les applications elles-mêmes ne sont pas touchées. Si le groupe est épinglé, retirez-le aussi de la barre des tâches."
        confirm="Supprimer"
        onClose={() => setConfirmDelete(false)}
        onConfirm={() => void onDelete()}
      />
      <PinDialog name={pin?.name ?? null} path={pin?.path ?? ""} onClose={() => setPin(null)} />
    </div>
  );
}

function Welcome({ onCreate }: { onCreate: () => void }) {
  return (
    <div className="welcome">
      <div className="welcome-inner">
        <Logo className="welcome-art" size={120} />
        <h1>Rangez vos applications par tiroirs</h1>
        <p>Un groupe, c'est une icône sur la barre des tâches. Un clic, et toutes ses applications sont là.</p>
        <ol className="steps">
          <li>
            <span className="step-num">1</span>Créez un groupe et donnez-lui un nom.
          </li>
          <li>
            <span className="step-num">2</span>Ajoutez des applications, ou glissez-les sur la fenêtre.
          </li>
          <li>
            <span className="step-num">3</span>Épinglez-le sur la barre des tâches.
          </li>
        </ol>
        <button type="button" className="btn btn-accent" onClick={onCreate}>
          Créer un groupe
        </button>
      </div>
    </div>
  );
}
