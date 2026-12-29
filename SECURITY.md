# Sécurité de Wintyx

Wintyx change des réglages de Windows. Cette page dit ce qu'il touche, comment il se protège, ce qu'il ne couvre pas, et comment signaler une faille.

## Signaler une faille

N'ouvrez pas d'issue publique. Passez par le signalement privé de GitHub : onglet **Security** du dépôt, puis **Report a vulnerability** (<https://github.com/WoldenMn/wintyx/security/advisories/new>).

Donnez la version de Wintyx, celle de Windows, les étapes pour reproduire et l'effet obtenu. Une première réponse est visée sous 7 jours. Le correctif sort dans une nouvelle version et figure dans le [CHANGELOG](CHANGELOG.md).

Chercher une faille dans Wintyx est permis, la [licence](LICENSE) le dit.

## Versions prises en charge

Seule la dernière version publiée reçoit des correctifs de sécurité. Wintyx ne se met pas à jour tout seul : passez de temps en temps sur la page des [versions](https://github.com/WoldenMn/wintyx/releases).

## Vérifier par vous-même

À partir de la version 1.2.0, le code source n'est plus publié. Les versions 1.0.0 et 1.1.0 ne sont plus proposées ici ; si vous les avez déjà, elles gardent leur licence MIT. Voici ce que vous pouvez contrôler sans le code :

- **Le fichier** : son empreinte SHA-256, comparée à celle qu'affiche la page de la version (commande dans le [README](README.md#vérifier-le-fichier-avant-de-louvrir)).
- **Avant une action en lot** : la confirmation montre ce qui va changer, quand l'action sait le calculer. Au-delà de huit éléments, elle compte les autres. **Appliquer tout**, sur la page Durcissement, les cite tous.
- **Après** : la page « Comparer snapshots » montre ce qui a changé dans les branches du registre que Wintyx sauvegarde, et remet les valeurs que vous cochez.
- **À tout moment** : ces fichiers s'ouvrent dans le Bloc-notes, dans `%LOCALAPPDATA%\Wintyx`. `Logs` garde le journal, `Backups` les exports du registre, `RegistryBackups` l'ancienne valeur de chaque réglage du registre remplacé, quand c'était un texte ou un nombre.
- **Le réseau** : Wintyx lance deux choses, quand vous le demandez. Un `ping`, pour le test de connexion et le benchmark, que TCPView n'affiche pas mais qu'un pare-feu voit passer. Et PowerShell, pour lire votre IP publique auprès d'`api.ipify.org`. Vous verrez peut-être aussi `msedgewebview2.exe` : c'est WebView2, le composant de Windows qui affiche la fenêtre, et Microsoft peut en recevoir des données de diagnostic.

## Ce que Wintyx touche

- Le registre, les services, les tâches planifiées, les programmes au démarrage, les pilotes et les applications préinstallées, sur votre demande.
- Les écritures dans `HKLM`, les services, les tâches et les points de restauration demandent les droits administrateur, obtenus par la demande UAC de Windows.
- Si vous activez la garde des [plans de machine](docs/MACHINE_PLANS.md), une tâche planifiée (`wintyx-garde`) tourne chaque lundi avec des droits élevés. Elle remet seulement ce que vous avez appliqué, et le bouton « Couper la garde » l'arrête. Coupez-la avant de désinstaller Wintyx : elle ne part pas avec lui.
- Pas de service en écoute, ni compte, ni télémétrie.

## Ce qui est visé, ce qui ne l'est pas

Wintyx cherche à ne jamais servir de marchepied à un programme malveillant déjà présent sur le PC, ni à un fichier piégé qu'on lui ferait ouvrir. Il ne protège pas d'un attaquant qui a déjà les droits administrateur ou un accès physique à la machine.

## Protections en place

**Commandes lancées**

- Les outils de Windows (PowerShell, `sc`, `reg`, `pnputil`, `schtasks`…) sont lancés par leur chemin complet dans le dossier de Windows. Un faux `powershell.exe` posé à côté de Wintyx ne sera pas exécuté.
- Tout nom venu du système ou de vous (service, tâche, pilote, périphérique, hôte) est contrôlé avant d'entrer dans une commande.
- Retirer un pilote se fait sans forcer : Windows refuse si un périphérique branché s'en sert encore.

**Restauration du registre**

- Un fichier `.reg` est lu avant d'être importé : il est refusé s'il supprime une clé ou touche autre chose que les clés que Wintyx exporte lui-même, et il reste verrouillé pendant l'import.
- Une valeur à restaurer est relue dans vos instantanés. Si elle n'y est pas, la restauration est refusée. Une clé que Wintyx n'exporte pas lui-même y est ignorée. 50 changements au plus par lot.

**Écritures**

- Les écritures système passent une par une, donc un instantané ne tombe pas au milieu d'un changement.
- Avant un lot qui change des réglages, un instantané est pris. S'il échoue en entier, Wintyx le dit et demande si vous continuez quand même.
- Les fichiers posés dans le dossier temporaire de Windows ont un nom aléatoire. Les fichiers de données sont écrits à côté de leur cible, puis renommés.
- Un fichier de données illisible est mis de côté, pas écrasé.

**Garde du lundi**

- Elle tourne depuis une copie rangée dans `Program Files\Wintyx\garde`, que seuls les administrateurs peuvent modifier. Wintyx refuse de l'activer si ce dossier ou ce fichier est modifiable par un autre compte.

**Interface**

- La fenêtre n'affiche que du contenu embarqué dans Wintyx, sans page ni script venus d'internet. Ses permissions se limitent au socle de Tauri (fenêtre, menus, événements), sans accès libre aux fichiers, au réseau ni au lancement de programmes.

## Limites connues

- Les installeurs ne sont pas signés, d'où l'avertissement de SmartScreen.
- Le journal contient des chemins et des noms propres à votre PC. Relisez-le avant de le partager.
- Le rapport HTML, posé sur le Bureau, contient le nom de la machine, l'utilisateur et les adresses réseau. Même conseil.
- Un instantané couvre sept branches sensibles du registre, pas le registre entier, et une seule des sept sans droits administrateur. Pour un réglage pris ailleurs, l'ancienne valeur est dans `RegistryBackups` si c'était un texte ou un nombre, et se remet à la main. Une valeur qui n'existait pas avant ne laisse pas de trace, pas plus que le plan d'alimentation, le verrouillage de compte et le compte Invité.
- La page « Comparer snapshots », face à l'état actuel, ne montre pas une sous-clé créée après l'instantané.
- Le nettoyage supprime des fichiers temporaires et ne prend pas d'instantané : ce qui est nettoyé ne revient pas.
- Windows n'accepte qu'un point de restauration par 24 heures. Avant une action en lot, il annonce un point créé ou refusé par cette limite. Un autre échec est seulement noté dans le journal, et sans droits administrateur il n'en demande pas.
- Les droits administrateur sont lus une fois, au lancement.
- L'aperçu d'un profil, d'une suppression d'applications ou d'une restauration reste visible sans droits administrateur. Le regarder ne change pas votre PC.
