<div align="center">

<img src="src-tauri/icons/128x128.png" width="96" alt="" />

# Tiroir

**Rangez vos applications Windows par groupes, à un clic depuis la barre des tâches.**

[![Build Windows](https://github.com/YTWayZix/logiciel-taskbar/actions/workflows/build.yml/badge.svg)](https://github.com/YTWayZix/logiciel-taskbar/actions/workflows/build.yml)
[![Dernière version](https://img.shields.io/github/v/release/YTWayZix/logiciel-taskbar?label=version)](https://github.com/YTWayZix/logiciel-taskbar/releases/latest)
[![Téléchargements](https://img.shields.io/github/downloads/YTWayZix/logiciel-taskbar/total?label=t%C3%A9l%C3%A9chargements)](https://github.com/YTWayZix/logiciel-taskbar/releases)
![Windows 10 et 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0067c0)
[![Licence MIT](https://img.shields.io/github/license/YTWayZix/logiciel-taskbar?label=licence)](LICENSE)

[**Télécharger**](https://github.com/YTWayZix/logiciel-taskbar/releases/latest) ·
[Site](https://ytwayzix.github.io/logiciel-taskbar/) ·
[Fonctionnalités](#fonctionnalités) ·
[Installer](#installer) ·
[Questions](#questions-fréquentes) ·
[Développer](#développer)

<img src="docs/screenshots/apercu.png" alt="Fenêtre de gestion de Tiroir et popup d'un groupe ouverte au-dessus de la barre des tâches" />

</div>

Chaque groupe devient une icône sur la barre des tâches. Un clic, et une petite fenêtre
s'ouvre avec toutes ses applications : vos jeux d'un côté, vos outils de travail de
l'autre, sans encombrer la barre.

Tiroir ne modifie pas la barre des tâches. Il crée un raccourci par groupe ; vous
l'épinglez, Windows le gère comme n'importe quel autre.

## Fonctionnalités

### Des groupes, une popup
<img src="docs/screenshots/popup.png" width="372" align="right" alt="Popup du groupe Travail : six applications en grille" />

- `.exe`, raccourcis `.lnk`, liens `.url` (Steam…), documents, dossiers, sites web, et
  toutes les applications du menu Démarrer, UWP comprises.
- **Sous-groupes** : un groupe peut en contenir un autre.
- Grille de 1 à 8 colonnes ou liste, titre en haut, en bas ou masqué, ordre manuel ou
  « les plus utilisées ».
- Thème clair ou sombre comme Windows, couleur d'accent, Mica (Windows 11) ou acrylique
  (Windows 10).
- Clic droit sur l'icône épinglée : « Tout lancer », « Modifier le groupe ».

<br clear="right" />

### Une fenêtre de gestion simple
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/gestion-sombre.png" />
  <img src="docs/screenshots/gestion.png" alt="Fenêtre de gestion : liste des groupes, applications du groupe, aperçu et apparence" />
</picture>

- Ajout par boîte de dialogue, par la liste du menu Démarrer ou en glissant des fichiers.
- Par application : nom affiché, arguments, dossier de travail, exécution en administrateur.
- Icône du groupe : les quatre premières applications, la première seule, ou une image au
  choix ; en couleur ou en noir et blanc.
- Aperçu en direct de la popup, enregistrement automatique.
- La fenêtre s'adapte à sa taille, du demi-écran au plein écran.

### Lancer plus vite
- **Raccourci clavier global** par groupe (ex. `Ctrl+Alt+1`) : la popup s'ouvre de
  n'importe où.
- **Mode session** : « Tout lancer » ouvre toutes les applications du groupe, puis dispose
  leurs fenêtres côte à côte ou en grille sur l'écran du pointeur.
- Clavier dans la popup : voir [les raccourcis](#raccourcis-clavier).

### Prise en main et réglages
<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/guide.png" alt="Guide pas à pas : la carte Applications est mise en lumière" /></td>
    <td width="50%"><img src="docs/screenshots/reglages.png" alt="Réglages : thème, démarrage, sauvegarde, import, mises à jour" /></td>
  </tr>
  <tr>
    <td><b>Guide pas à pas</b> au premier lancement, relançable depuis les Réglages.</td>
    <td><b>Réglages</b> : thème, démarrage avec Windows, export / import, mises à jour.</td>
  </tr>
</table>

- **Import** depuis Taskbar Groups (dossier `config` ou `ObjectData.xml`) et AppGroup
  (`appgroups.json` ou sauvegarde `.agz`).
- **Mises à jour signées** : Tiroir signale une nouvelle version, la télécharge, vérifie sa
  signature et l'installe. La version portable ouvre la page de téléchargement.
- Zone de notification, démarrage avec Windows, sauvegarde en JSON.

## Installer
Sur la page [**Releases**](https://github.com/YTWayZix/logiciel-taskbar/releases/latest) :

| Fichier | Pour qui |
|---|---|
| `Tiroir_<version>_x64-setup.exe` | Installateur, sans droits administrateur. Reçoit les mises à jour automatiques. |
| `Tiroir-portable.exe` | Un seul fichier, rien à installer. Mises à jour à télécharger soi-même. |

Windows 10 ou 11, 64 bits. WebView2 est requis ; il est déjà présent sur Windows 11 et sur
Windows 10 à jour.

> [!WARNING]
> L'exécutable n'est pas signé par un certificat de signature de code. Au premier
> lancement, Windows SmartScreen affiche « Windows a protégé votre ordinateur » : cliquer
> sur « Informations complémentaires » puis « Exécuter quand même ».

### Épingler un groupe
Bouton **Épingler** : l'Explorateur s'ouvre sur le raccourci du groupe. Faites-le glisser
sur la barre des tâches (ou clic droit, « Afficher d'autres options », « Épingler à la barre
des tâches »). Windows interdit aux applications de s'épingler elles-mêmes.

## Raccourcis clavier
Dans la popup :

| Touche | Action |
|---|---|
| `1` à `9` | Lance la n-ième application |
| Lettres | Filtre la liste |
| Flèches puis `Entrée` | Choisit et lance une application |
| `Ctrl+Entrée` | Lance tout le groupe |
| `Échap` | Vide la recherche, puis ferme |

Partout dans Windows : le raccourci global choisi pour chaque groupe.

## Questions fréquentes
**L'icône épinglée garde l'ancienne image.**
C'est le cache d'icônes de Windows : il se rafraîchit au prochain redémarrage de
l'Explorateur ou de la session.

**Une application s'affiche sans icône.**
Le bouton ⟳ de la carte Applications réessaie l'extraction. Les échecs sont notés dans
`tiroir.log`, à joindre à un [signalement](https://github.com/YTWayZix/logiciel-taskbar/issues/new/choose).

**Où sont mes données ?**
Dans `%LOCALAPPDATA%\pro.centercloud.tiroir\` : `groups.json`, cache d'icônes, icônes des
groupes, dossier `Raccourcis` et `tiroir.log`. Rien n'est envoyé sur Internet, à part la
recherche de mises à jour auprès de GitHub (désactivable dans les Réglages).

**Comment désinstaller ?**
Paramètres Windows, Applications, Tiroir. Retirez aussi les groupes épinglés de la barre
des tâches.

## Développer
Tauri 2 (Rust) pour la couche système, React + TypeScript pour l'interface.

Prérequis : Node 22, Rust stable. Sous Windows, rien d'autre. Sous Linux, les paquets
WebKitGTK de Tauri (`libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libsoup-3.0-dev`…).

```bash
npm install
npm run dev          # interface seule dans le navigateur, données de démonstration
npm run tauri dev    # application complète
npm run check        # TypeScript + Vitest
cargo test --manifest-path src-tauri/Cargo.toml
```

Hors Windows, l'application compile et s'ouvre, mais ne lance ni n'épingle rien : la
couche système (`src-tauri/src/platform/windows.rs`) est remplacée par des bouchons.
La CI GitHub (`windows-latest`) joue les tests Windows réels puis produit l'installateur.

Architecture et décisions : [`docs/specs/2026-12-03-tiroir-design.md`](docs/specs/2026-12-03-tiroir-design.md).
Contribuer : [`CONTRIBUTING.md`](CONTRIBUTING.md).

Le site vitrine vit dans `site/` (HTML, CSS et JS sans outil de construction) et se publie
sur GitHub Pages à chaque push qui le modifie. Pour le voir en local :
`python -m http.server --directory site`.

### Publier une mise à jour
1. `npm run set-version -- 0.7.0` (met la version à jour partout), commit, push sur `main` ;
2. sur GitHub, [créer une version](https://github.com/YTWayZix/logiciel-taskbar/releases/new) :
   tag `v0.7.0` (« Create new tag on publish »), cible `main`, titre `Tiroir 0.7.0`,
   puis **Publier** ;
3. la CI compile, signe et joint l'installateur, sa signature `.sig`, la version portable et
   `latest.json`. Les Tiroir installés proposent alors la mise à jour.

La CI refuse un tag qui ne correspond pas à la version du code. Noter les changements dans
[`CHANGELOG.md`](CHANGELOG.md).

La signature utilise la clé privée gardée par CenterCloud, rangée dans les secrets du dépôt
(`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). **Perdre cette clé
empêche toute mise à jour des Tiroir déjà installés** : en garder une copie de secours.

## Licence et crédits
Code sous [licence MIT](LICENSE), © CenterCloud.

- Concept inspiré d'[AppGroup](https://github.com/iandiv/AppGroup) (MIT) : l'idée est
  reprise, le code et l'identité sont originaux.
- Icônes d'interface : [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons) (MIT).
- Construit avec [Tauri](https://tauri.app).

Les noms d'applications visibles sur les captures sont des exemples de démonstration.
