# Sécurité

## Signaler une faille
Ne publiez pas de ticket public. Utilisez le
[signalement privé de GitHub](https://github.com/YTWayZix/logiciel-taskbar/security/advisories/new).
Décrivez la faille, comment la reproduire, et la version concernée. Vous recevrez une
réponse, puis un correctif publié dans une nouvelle version.

## Versions suivies
Seule la dernière version publiée reçoit des correctifs. Les installations à jour la
reçoivent automatiquement.

## Ce que fait Tiroir
- Les mises à jour sont **signées** : l'application refuse un installateur dont la
  signature ne correspond pas à la clé publique intégrée.
- Tiroir n'ouvre aucun port et n'envoie aucune donnée. Son seul accès réseau est la
  recherche de mises à jour auprès de GitHub, désactivable dans les Réglages.
- Les données restent dans `%LOCALAPPDATA%\pro.centercloud.tiroir\`.
