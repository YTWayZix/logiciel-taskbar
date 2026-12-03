# Tiroir — design (2026-12-03)

Lanceur de groupes d'applications pour la barre des tâches Windows. Concept inspiré
d'AppGroup (iandiv/AppGroup, MIT) : on reprend l'idée, pas le code ni l'identité.

## Le principe
Un groupe = une liste d'applications + un raccourci `.lnk`. On épingle le raccourci à la
barre des tâches (ou on le pose sur le bureau). Un clic ouvre une petite fenêtre au-dessus
de la barre, en grille, d'où l'on lance une application. Windows continue de gérer la
barre des tâches ; Tiroir ne la modifie pas.

## Stack
Tauri 2 (Rust) + React 19 / TypeScript / Vite. Un seul exécutable, ~10 Mo.
Windows 10 1809+ (WebView2). Le code propre à Windows est derrière `#[cfg(windows)]` ;
le reste compile et se teste partout.

## Un exécutable, trois façons de le lancer
| Commande | Effet |
|---|---|
| `tiroir.exe` | ouvre la fenêtre de gestion |
| `tiroir.exe --open <id>` | ouvre la popup du groupe près du curseur |
| `tiroir.exe --tray` | démarre en zone de notification (lancement au démarrage) |

Instance unique (`tauri-plugin-single-instance`) : un second lancement transmet ses
arguments à l'instance en cours puis se termine. L'instance reste dans la zone de
notification : fermer la fenêtre de gestion la masque, « Quitter » est dans le menu.

## Épinglage
- Raccourci par groupe dans `%LOCALAPPDATA%\pro.centercloud.tiroir\Raccourcis\<nom>.lnk`,
  cible = l'exécutable courant, arguments `--open <id>`, icône = `.ico` du groupe.
- **AppUserModelID propre à chaque raccourci** (`CenterCloud.Tiroir.<id>`). Sans lui,
  Windows range tous les groupes épinglés derrière un seul bouton.
- La popup est `skip_taskbar` : elle n'ajoute aucun bouton.
- Windows interdit l'épinglage par programme. Bouton « Épingler » = ouvre l'Explorateur
  sur le raccourci sélectionné + rappel en deux gestes (glisser, ou clic droit → Épingler).
- Le raccourci est régénéré à chaque enregistrement du groupe (nom, icône).

## Modèle (`src-tauri/src/model.rs`)
```
Store    { version, groups: [Group], settings: Settings }
Group    { id, name, apps: [AppEntry], columns (1..=8), header: top|bottom|hidden,
           labels: bool, icon: grid|first|custom(path) }
AppEntry { id, name, target: path(path) | appsFolder(appId), args, admin: bool }
Settings { theme: system|light|dark, closeAfterLaunch: bool }
```
Stockage : `groups.json` dans le dossier de données local, écriture atomique (fichier
temporaire puis renommage). Fichier illisible → sauvegardé en `groups.json.bad-<horodatage>`
et état vide, jamais d'écrasement silencieux.

## Modules Rust
| Fichier | Rôle | Testé |
|---|---|---|
| `model.rs` | types, validation, duplication, nouvel id | unitaire |
| `store.rs` | lecture/écriture atomique, import/export | unitaire (tempdir) |
| `cli.rs` | lecture des arguments | unitaire |
| `layout.rs` | taille de la popup, position selon le bord de la barre | unitaire |
| `grid_icon.rs` | composition de l'icône grille, écriture `.ico` multi-tailles | unitaire |
| `platform/windows.rs` | raccourci + AUMID, extraction d'icône, lancement, apps du menu Démarrer, couleur d'accent | `#[cfg(windows)]`, CI Windows |
| `platform/other.rs` | bouchons pour compiler et développer hors Windows | — |
| `state.rs` | état partagé, cache d'icônes, synchronisation icône + raccourci du groupe | unitaire (tempdir) |
| `popup.rs` | création, placement, affichage et masquage de la popup | — |
| `commands.rs` | commandes Tauri appelées par l'interface | — |
| `lib.rs` | cycle de vie, tray, instance unique, fenêtres | — |

## Plateforme Windows
- **Lancement** : `ShellExecuteExW`, verbe `runas` si administrateur ; une app UWP se lance
  par `shell:AppsFolder\<AppID>`.
- **Icônes** : `IShellItemImageFactory::GetImage` (64 px) sur le fichier ou l'élément
  `shell:AppsFolder`, converti en PNG, mis en cache `icons/<id entrée>.png`.
- **Apps du menu Démarrer** : `Get-StartApps` (PowerShell, sans fenêtre console). Plus
  lent qu'une énumération COM (~1 s), mais une seule ligne et aucun risque de fuite COM.
- **Accent** : `UISettings::GetColorValue(Accent)`, repli sur le bleu Windows.
- **Fond** : Mica (Windows 11) sinon acrylique sur la popup ; fond CSS opaque en repli.

## Interface
- Gestion : colonne de groupes (réordonnables), éditeur à droite — nom, apps (glisser
  pour réordonner, options par app : arguments, administrateur), ajout par fichiers, par
  liste du menu Démarrer, ou glisser-déposer de fichiers sur la fenêtre ; apparence
  (colonnes, titre, libellés, icône) avec aperçu de la popup ; actions : Épingler,
  Tout lancer, Dupliquer, Supprimer. Réglages : thème, démarrage avec Windows, fermer
  après lancement, export/import.
- Popup : grille, titre en haut/en bas/masqué, clavier (flèches, Entrée, Échap).
- Hors Tauri (navigateur), l'API bascule sur un bouchon en mémoire : sert au
  développement de l'interface, aux tests Vitest et aux captures.

## Erreurs
Toute commande renvoie `Result<_, String>` avec une phrase lisible en français ; l'interface
l'affiche en bandeau. Une app introuvable au lancement le dit et nomme le chemin.

## Tests et livraison
- `cargo test` (modules purs) et `npm test` (Vitest) tournent partout.
- GitHub Actions `windows-latest` : tests Rust (dont ceux `#[cfg(windows)]` qui créent un
  vrai raccourci, relisent son AUMID, extraient l'icône de `notepad.exe`), puis
  `tauri build` → installateur NSIS + exe portable en artefacts ; release sur tag `v*`.
- Exe non signé : avertissement SmartScreen au premier lancement.

## Hors v1 (YAGNI)
Sous-groupes, migration TaskbarGroups, disposition « carte », raccourcis Steam dédiés
(un `.url` s'ajoute déjà comme fichier), mise à jour automatique, signature de code.
