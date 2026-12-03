import { Check, Download, FolderOpen, Refresh, Search, Upload } from "../components/icons";
import { useEffect, useMemo, useState } from "react";
import { AppIcon, Dialog, Segmented, Toggle } from "../components/ui";
import { api, errorText } from "../lib/api";
import { normalizeUrl, targetKey, targetLabel } from "../lib/group";
import type { AppEntry, Settings, StartApp, Theme, UpdateInfo } from "../lib/types";

// ---------- Menu Démarrer ----------
export function StartAppsDialog({
  open,
  existing,
  onClose,
  onAdd,
}: {
  open: boolean;
  existing: Set<string>;
  onClose: () => void;
  onAdd: (apps: StartApp[]) => void;
}) {
  const [apps, setApps] = useState<StartApp[] | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [query, setQuery] = useState("");
  const [picked, setPicked] = useState<Set<string>>(new Set());

  useEffect(() => {
    if (!open) return;
    setQuery("");
    setPicked(new Set());
    if (apps) return;
    api.listStartApps().then(setApps, (e) => setError(errorText(e)));
  }, [open, apps]);

  const visible = useMemo(() => {
    const q = query.trim().toLocaleLowerCase("fr");
    return (apps ?? []).filter(
      (a) => !existing.has(targetKey({ kind: "appsFolder", appId: a.appId })) && (!q || a.name.toLocaleLowerCase("fr").includes(q)),
    );
  }, [apps, query, existing]);

  const toggle = (id: string) =>
    setPicked((p) => {
      const n = new Set(p);
      if (n.has(id)) n.delete(id);
      else n.add(id);
      return n;
    });

  return (
    <Dialog open={open} onClose={onClose} width={520} labelledBy="start-title">
      <div className="dialog-body">
        <h2 className="dialog-title" id="start-title">
          Applications du menu Démarrer
        </h2>
        <div className="search">
          <Search />
          <input className="input" placeholder="Rechercher" value={query} onChange={(e) => setQuery(e.target.value)} autoFocus />
        </div>
        {error ? (
          <p className="dialog-text">{error}</p>
        ) : apps === null ? (
          <p className="muted">Lecture du menu Démarrer…</p>
        ) : visible.length === 0 ? (
          <p className="muted">{query ? "Aucune application ne correspond." : "Toutes les applications sont déjà dans le groupe."}</p>
        ) : (
          <div className="start-list" role="listbox" aria-multiselectable>
            {visible.map((a) => (
              <button
                key={a.appId}
                type="button"
                role="option"
                className="start-item"
                aria-checked={picked.has(a.appId)}
                aria-selected={picked.has(a.appId)}
                onClick={() => toggle(a.appId)}
              >
                <span className="start-item-check">{picked.has(a.appId) && <Check />}</span>
                <span className="start-item-name">{a.name}</span>
              </button>
            ))}
          </div>
        )}
      </div>
      <div className="dialog-footer">
        <button type="button" className="btn" onClick={onClose}>
          Annuler
        </button>
        <button
          type="button"
          className="btn btn-accent"
          disabled={picked.size === 0}
          onClick={() => onAdd((apps ?? []).filter((a) => picked.has(a.appId)))}
        >
          {picked.size > 1 ? `Ajouter (${picked.size})` : "Ajouter"}
        </button>
      </div>
    </Dialog>
  );
}

// ---------- Options d'une application ----------
export function AppDialog({
  app,
  icon,
  onClose,
  onSave,
  onRemove,
  onPickFolder,
}: {
  app: AppEntry | null;
  icon?: string;
  onClose: () => void;
  onSave: (app: AppEntry) => void;
  onRemove: (id: string) => void;
  onPickFolder?: () => Promise<string | null>;
}) {
  const [draft, setDraft] = useState<AppEntry | null>(app);
  useEffect(() => setDraft(app), [app]);
  const d = draft;

  return (
    <Dialog open={app !== null} onClose={onClose} width={460} labelledBy="app-title">
      {d && (
        <>
          <div className="dialog-body">
            <div style={{ display: "flex", gap: 14, alignItems: "center" }}>
              <AppIcon name={d.name} src={icon} size={40} />
              <h2 className="dialog-title" id="app-title">
                {d.name || "Application"}
              </h2>
            </div>
            <div className="field">
              <label className="field-label" htmlFor="app-name">
                Nom affiché
              </label>
              <input id="app-name" className="input" value={d.name} maxLength={60} onChange={(e) => setDraft({ ...d, name: e.target.value })} />
            </div>
            <div className="field">
              <label className="field-label" htmlFor="app-args">
                Arguments de lancement
              </label>
              <input
                id="app-args"
                className="input"
                value={d.args}
                placeholder="Facultatif, par exemple --new-window"
                spellCheck={false}
                onChange={(e) => setDraft({ ...d, args: e.target.value })}
              />
            </div>
            {d.target.kind === "path" && (
              <div className="field">
                <label className="field-label" htmlFor="app-dir">
                  Dossier de travail
                </label>
                <div className="input-row">
                  <input
                    id="app-dir"
                    className="input"
                    value={d.workDir}
                    placeholder="Celui du programme"
                    spellCheck={false}
                    onChange={(e) => setDraft({ ...d, workDir: e.target.value })}
                  />
                  {onPickFolder && (
                    <button
                      type="button"
                      className="btn btn-icon"
                      title="Choisir un dossier"
                      aria-label="Choisir un dossier"
                      onClick={() => void onPickFolder().then((dir) => dir && setDraft((cur) => cur && { ...cur, workDir: dir }))}
                    >
                      <FolderOpen />
                    </button>
                  )}
                </div>
              </div>
            )}
            <Toggle
              label="Lancer en administrateur"
              hint="Windows demandera une confirmation à chaque lancement."
              checked={d.admin}
              onChange={(admin) => setDraft({ ...d, admin })}
            />
            <div className="field">
              <span className="field-label">Cible</span>
              <span className="path-line">{targetLabel(d.target)}</span>
            </div>
          </div>
          <div className="dialog-footer">
            <button type="button" className="btn btn-subtle btn-danger" style={{ marginRight: "auto", minWidth: 0 }} onClick={() => onRemove(d.id)}>
              Retirer du groupe
            </button>
            <button type="button" className="btn" onClick={onClose}>
              Annuler
            </button>
            <button type="button" className="btn btn-accent" onClick={() => onSave(d)}>
              Valider
            </button>
          </div>
        </>
      )}
    </Dialog>
  );
}

// ---------- Sous-groupe ----------
export function GroupPickDialog({
  open,
  groups,
  onClose,
  onPick,
}: {
  open: boolean;
  groups: { id: string; name: string; icon?: string }[];
  onClose: () => void;
  onPick: (id: string, name: string) => void;
}) {
  return (
    <Dialog open={open} onClose={onClose} width={420} labelledBy="sub-title">
      <div className="dialog-body">
        <h2 className="dialog-title" id="sub-title">
          Ajouter un sous-groupe
        </h2>
        <p className="muted">Dans la fenêtre du groupe, un clic sur le sous-groupe ouvre sa propre fenêtre.</p>
        {groups.length === 0 ? (
          <p className="muted">Créez d'abord un autre groupe.</p>
        ) : (
          <div className="start-list">
            {groups.map((g) => (
              <button key={g.id} type="button" className="start-item" onClick={() => onPick(g.id, g.name)}>
                <AppIcon name={g.name} src={g.icon} size={24} />
                <span className="start-item-name">{g.name}</span>
              </button>
            ))}
          </div>
        )}
      </div>
      <div className="dialog-footer">
        <button type="button" className="btn" onClick={onClose}>
          Annuler
        </button>
      </div>
    </Dialog>
  );
}

// ---------- Site web ----------
export function UrlDialog({ open, onClose, onAdd }: { open: boolean; onClose: () => void; onAdd: (url: string, name: string) => void }) {
  const [url, setUrl] = useState("");
  const [name, setName] = useState("");
  useEffect(() => {
    if (open) {
      setUrl("");
      setName("");
    }
  }, [open]);
  const normalized = normalizeUrl(url);
  const submit = () => normalized && onAdd(normalized, name.trim());
  return (
    <Dialog open={open} onClose={onClose} width={440} labelledBy="url-title">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          submit();
        }}
      >
        <div className="dialog-body">
          <h2 className="dialog-title" id="url-title">
            Ajouter un site web
          </h2>
          <div className="field">
            <label className="field-label" htmlFor="url-input">
              Adresse
            </label>
            <input
              id="url-input"
              className="input"
              value={url}
              placeholder="youtube.com"
              spellCheck={false}
              autoFocus
              onChange={(e) => setUrl(e.target.value)}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="url-name">
              Nom affiché
            </label>
            <input id="url-name" className="input" value={name} maxLength={60} placeholder="Facultatif" onChange={(e) => setName(e.target.value)} />
          </div>
          <p className="muted">Le site s'ouvre dans votre navigateur par défaut.</p>
        </div>
        <div className="dialog-footer">
          <button type="button" className="btn" onClick={onClose}>
            Annuler
          </button>
          <button type="submit" className="btn btn-accent" disabled={!normalized}>
            Ajouter
          </button>
        </div>
      </form>
    </Dialog>
  );
}

// ---------- Réglages ----------
export function SettingsDialog({
  open,
  settings,
  windows,
  onClose,
  onChange,
  onExport,
  onImport,
  onImportForeign,
  version,
  update,
  installing,
  onCheckUpdate,
  onInstallUpdate,
  onStartTour,
}: {
  open: boolean;
  settings: Settings;
  windows: boolean;
  onClose: () => void;
  onChange: (s: Settings) => void;
  onExport: () => void;
  onImport: () => void;
  onImportForeign: (folder: boolean) => void;
  version: string;
  update: UpdateInfo | null;
  installing: boolean;
  onCheckUpdate: () => void;
  onInstallUpdate: () => void;
  onStartTour: () => void;
}) {
  const [autostart, setAutostart] = useState<boolean | null>(null);
  useEffect(() => {
    if (open) api.getAutostart().then(setAutostart, () => setAutostart(null));
  }, [open]);

  return (
    <Dialog open={open} onClose={onClose} width={480} labelledBy="settings-title">
      <div className="dialog-body">
        <h2 className="dialog-title" id="settings-title">
          Réglages
        </h2>
        <div className="settings-row">
          <span className="settings-row-head">Thème</span>
          <Segmented<Theme>
            label="Thème"
            value={settings.theme}
            onChange={(theme) => onChange({ ...settings, theme })}
            options={[
              { value: "system", label: "Comme Windows" },
              { value: "light", label: "Clair" },
              { value: "dark", label: "Sombre" },
            ]}
          />
        </div>
        {autostart !== null && (
          <Toggle
            label="Démarrer avec Windows"
            hint="Les groupes s'ouvrent alors instantanément."
            checked={autostart}
            onChange={(v) => api.setAutostart(v).then(setAutostart, () => {})}
          />
        )}
        <Toggle
          label="Fermer la popup après un lancement"
          checked={settings.closeAfterLaunch}
          onChange={(closeAfterLaunch) => onChange({ ...settings, closeAfterLaunch })}
        />
        <h3 className="settings-section-title">Sauvegarde</h3>
        <div style={{ display: "flex", gap: 8 }}>
          <button type="button" className="btn" onClick={onExport}>
            <Upload /> Exporter les groupes
          </button>
          <button type="button" className="btn" onClick={onImport}>
            <Download /> Importer
          </button>
        </div>
        <h3 className="settings-section-title">Venir d'un autre outil</h3>
        <p className="settings-hint">
          Taskbar Groups : le dossier <code>config</code>, ou un <code>ObjectData.xml</code>.
          AppGroup : <code>appgroups.json</code> ou une sauvegarde <code>.agz</code>.
        </p>
        <div style={{ display: "flex", gap: 8 }}>
          <button type="button" className="btn" onClick={() => onImportForeign(false)}>
            <Download /> Fichier…
          </button>
          <button type="button" className="btn" onClick={() => onImportForeign(true)}>
            <FolderOpen /> Dossier…
          </button>
        </div>
        <h3 className="settings-section-title">Mises à jour</h3>
        <Toggle
          label="Chercher les mises à jour"
          hint="À l'ouverture de cette fenêtre, auprès de GitHub."
          checked={settings.checkUpdates}
          onChange={(checkUpdates) => onChange({ ...settings, checkUpdates })}
        />
        {update ? (
          <div className="settings-update">
            <span>
              <strong>Tiroir {update.version}</strong> est disponible.
            </span>
            <button type="button" className="btn btn-accent" disabled={installing} onClick={onInstallUpdate}>
              {installing ? "Téléchargement…" : update.canInstall ? "Installer" : "Télécharger"}
            </button>
          </div>
        ) : (
          <div>
            <button type="button" className="btn" onClick={onCheckUpdate}>
              <Refresh /> Chercher maintenant
            </button>
          </div>
        )}
        <div>
          <button type="button" className="btn" onClick={onStartTour}>
            Revoir le guide
          </button>
        </div>
        <p className="about">
          Tiroir {version} · CenterCloud{windows ? "" : " · démo navigateur"}
        </p>
      </div>
      <div className="dialog-footer">
        <button type="button" className="btn btn-accent" onClick={onClose}>
          Fermer
        </button>
      </div>
    </Dialog>
  );
}

// ---------- Épingler ----------
export function PinDialog({ name, path, onClose }: { name: string | null; path: string; onClose: () => void }) {
  return (
    <Dialog open={name !== null} onClose={onClose} width={480} labelledBy="pin-title">
      <div className="dialog-body">
        <h2 className="dialog-title" id="pin-title">
          Épingler « {name} »
        </h2>
        <p className="dialog-text">
          L'Explorateur vient de s'ouvrir sur le raccourci du groupe. Windows ne laisse aucune application s'épingler toute seule : il reste un geste à faire.
        </p>
        <ol className="pin-steps">
          <li>
            <strong>Faites glisser le raccourci</strong> sur la barre des tâches.
          </li>
          <li>
            Ou <strong>clic droit</strong> sur le raccourci, puis <strong>Afficher d'autres options</strong> et <strong>Épingler à la barre des tâches</strong>.
          </li>
          <li>Pour le bureau : copiez le raccourci, puis collez-le sur le bureau.</li>
        </ol>
        {path && <span className="path-line">{path}</span>}
      </div>
      <div className="dialog-footer">
        <button type="button" className="btn btn-accent" onClick={onClose}>
          C'est fait
        </button>
      </div>
    </Dialog>
  );
}

// ---------- Confirmation ----------
export function ConfirmDialog({
  open,
  title,
  text,
  confirm,
  onClose,
  onConfirm,
}: {
  open: boolean;
  title: string;
  text: string;
  confirm: string;
  onClose: () => void;
  onConfirm: () => void;
}) {
  return (
    <Dialog open={open} onClose={onClose} width={420} labelledBy="confirm-title">
      <div className="dialog-body">
        <h2 className="dialog-title" id="confirm-title">
          {title}
        </h2>
        <p className="dialog-text">{text}</p>
      </div>
      <div className="dialog-footer">
        <button type="button" className="btn" onClick={onClose} autoFocus>
          Annuler
        </button>
        <button type="button" className="btn btn-accent" onClick={onConfirm}>
          {confirm}
        </button>
      </div>
    </Dialog>
  );
}
