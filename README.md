# Tiroir

Rangez vos applications Windows par groupes. Chaque groupe devient une icône sur la barre
des tâches : un clic, et une petite fenêtre s'ouvre avec toutes ses applications.

Tiroir ne modifie pas la barre des tâches. Il crée un raccourci par groupe ; vous
l'épinglez, Windows le gère comme n'importe quel autre.

Une application CenterCloud. Concept inspiré d'[AppGroup](https://github.com/iandiv/AppGroup)
(MIT) : l'idée est reprise, le code et l'identité sont originaux.

## Ce que fait Tiroir
- Groupes : créer, renommer, dupliquer, supprimer, réordonner.
- Contenu d'un groupe : `.exe`, raccourcis `.lnk`, liens `.url` (Steam…), documents,
  dossiers, sites web, d'autres groupes (sous-groupes), et toutes les applications du menu
  Démarrer, UWP comprises. Ajout par boîte de dialogue, par liste du menu Démarrer ou en
  glissant des fichiers.
- Par application : nom affiché, arguments, dossier de travail, exécution en administrateur.
- Popup : grille (1 à 8 colonnes) ou liste, titre en haut, en bas ou masqué, ordre manuel
  ou « les plus utilisées », thème clair/sombre comme Windows, couleur d'accent, Mica
  (Windows 11) ou acrylique (Windows 10).
- Clavier dans la popup : `1` à `9` lancent la n-ième app, `Ctrl+Entrée` lance tout, taper
  des lettres filtre la liste, flèches + `Entrée`, `Échap` vide la recherche puis ferme.
- Raccourci clavier global par groupe (ex. `Ctrl+Alt+1`) : ouvre la popup de n'importe où.
- Clic droit sur le bouton épinglé : « Tout lancer », « Modifier le groupe ».
- Icône du groupe : grille des quatre premières applications, icône de la première, ou une
  image au choix ; en couleur ou en noir et blanc. Icônes des apps extraites par plusieurs
  méthodes ; les échecs sont notés dans `tiroir.log`, le bouton ⟳ les réessaie.
- « Tout lancer », zone de notification, démarrage avec Windows, export / import en JSON.
- Import depuis Taskbar Groups (dossier `config` ou `ObjectData.xml`) et AppGroup
  (`appgroups.json` ou sauvegarde `.agz`), dans Réglages.
- Mode session : « Tout lancer » peut ensuite disposer les fenêtres côte à côte ou en
  grille sur l'écran du pointeur.
- Mises à jour : Tiroir signale une nouvelle version publiée ; « Installer » télécharge
  l'installateur, vérifie sa signature (module officiel de Tauri) et l'installe. La
  version portable ouvre la page de téléchargement.
- Guide pas à pas au premier lancement : il met en lumière chaque zone (créer un groupe,
  le nommer, ajouter des apps, apparence, aperçu, épingler, réglages). « Revoir le guide »
  dans les Réglages le relance.

## Installer
Télécharger depuis l'onglet **Actions** (artefact `tiroir-windows`) ou **Releases** :
- `Tiroir_<version>_x64-setup.exe` : installateur, sans droits administrateur ;
- `Tiroir-portable.exe` : un seul fichier, rien à installer (WebView2 requis, présent sur
  Windows 10 à jour et Windows 11).

⚠️ L'exécutable n'est pas signé : au premier lancement, Windows SmartScreen affiche
« Windows a protégé votre ordinateur ». Cliquer sur « Informations complémentaires » puis
« Exécuter quand même ». Supprimer cet avertissement demande un certificat de signature
de code.

## Épingler un groupe
Bouton **Épingler** : l'Explorateur s'ouvre sur le raccourci du groupe. Faites-le glisser
sur la barre des tâches (ou clic droit, « Afficher d'autres options », « Épingler à la barre
des tâches »). Windows interdit aux applications de s'épingler elles-mêmes.

Après un changement d'icône, la barre des tâches peut garder l'ancienne image jusqu'au
prochain redémarrage de l'Explorateur : c'est le cache d'icônes de Windows.

## Développer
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

## Publier une mise à jour
1. `npm run set-version -- 0.2.0` (change la version dans les trois fichiers) ;
2. commit, puis `git tag v0.2.0` et `git push origin v0.2.0` ;
3. la CI crée un **brouillon** de version : installateur signé, sa signature `.sig` et
   `latest.json` ;
4. relire le brouillon sur GitHub, écrire les nouveautés, **publier** : c'est à ce moment
   que les Tiroir installés la proposent.

La signature utilise la clé privée gardée par CenterCloud, rangée dans les secrets du dépôt
(`TAURI_SIGNING_PRIVATE_KEY`, `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`). **Perdre cette clé
empêche toute mise à jour des Tiroir déjà installés** : en garder une copie de secours.

## Où sont les données
`%LOCALAPPDATA%\pro.centercloud.tiroir\` : `groups.json`, cache d'icônes, icônes des
groupes et dossier `Raccourcis`.
