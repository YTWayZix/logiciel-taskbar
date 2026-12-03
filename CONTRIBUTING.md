# Contribuer à Tiroir

Merci de votre intérêt. Signalements, idées et corrections sont bienvenus.

## Signaler un problème ou proposer une idée
Ouvrez un [ticket](https://github.com/YTWayZix/logiciel-taskbar/issues/new/choose) avec le
modèle qui convient. Pour un problème, la version de Tiroir et le fichier `tiroir.log`
font gagner beaucoup de temps.

Une faille de sécurité se signale en privé : voir [`SECURITY.md`](SECURITY.md).

## Proposer une modification
1. Pour un changement important, ouvrez d'abord un ticket : on s'accorde sur l'approche
   avant que vous y passiez du temps.
2. Créez une branche depuis `main`.
3. Vérifiez avant d'envoyer :
   ```bash
   npm run check
   cargo test --manifest-path src-tauri/Cargo.toml
   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets
   ```
4. Ouvrez une pull request en remplissant le modèle. La CI compile et teste sous Windows.

## Repères
- **Architecture** : [`docs/specs/2026-12-03-tiroir-design.md`](docs/specs/2026-12-03-tiroir-design.md).
- **Couche système** : tout ce qui touche à Windows vit dans `src-tauri/src/platform/windows.rs`,
  avec des bouchons dans `other.rs` pour que le reste compile et se teste partout.
- **Interface** : `npm run dev` ouvre l'interface dans le navigateur avec des données de
  démonstration (`src/lib/mock.ts`), sans rien lancer.
- **Textes** : en français, phrases courtes et concrètes. Les commentaires du code aussi.
- **Logique pure** : ce qui se calcule sans système (placement, raccourcis, import) va dans
  des fonctions testées.

En contribuant, vous acceptez que votre code soit publié sous la [licence MIT](LICENSE) du projet.
