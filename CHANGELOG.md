# Changelog

Toutes les modifications notables de Wintyx sont documentées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et
le projet adhère au [versionnage sémantique](https://semver.org/lang/fr/).

## [1.2.0] - 2026-12-29

### Modifié

- À partir de cette version, le code source n'est plus publié. Ce dépôt
  contient l'installeur, le guide, la licence et la liste des nouveautés. Les
  versions 1.0.0 et 1.1.0 ne sont plus proposées ici ; si vous les avez déjà, elles
  gardent leur licence MIT.
- Wintyx reste gratuit, chez vous comme au travail. La nouvelle licence s'affiche
  pendant l'installation et reste ensuite dans le dossier de l'application, avec la
  liste des composants d'autres auteurs.
- Page Durcissement : les textes de NetBIOS et de SMBv1 disent exactement ce que le
  réglage coupe. NetBIOS n'est pas désactivé, seule sa recherche de noms par diffusion
  l'est, et SMBv1 est coupé pour les dossiers que ce PC partage. Les réglages posés
  sont les mêmes qu'avant.
- L'éditeur affiché par Windows est maintenant WOLDENM. Si vous aviez choisi un
  dossier d'installation à vous, vérifiez-le : l'installeur peut proposer de nouveau
  celui par défaut. Et quand il signale que la 1.0.0 ou la 1.1.0 est déjà installée,
  choisissez « Ne pas désinstaller » : l'autre choix s'arrête sur une erreur, sans
  rien effacer.
- Le guide d'utilisation est réécrit page par page et dit ce qui revient en arrière,
  et ce qui n'y revient pas. L'ancien parlait de protections que Wintyx n'a pas :
  les macros Office, le blocage de ports et les règles du pare-feu.
- Attention si vous suiviez l'ancien guide pour repartir de zéro : ne supprimez pas
  tout le dossier `%LOCALAPPDATA%\Wintyx`, l'application y est installée. Le nouveau
  guide liste ce que vous pouvez effacer.

### Corrigé

- Page « Comparer snapshots », « Vs état actuel » : elle annonçait des changements
  alors que rien n'avait bougé. Les valeurs binaires, les listes et les textes à
  variables se comparent maintenant pour de vrai, et se remettent.
- Ce que Wintyx ajoute dans une branche du registre encore vide s'affiche et se
  retire. Si la branche n'existait pas du tout, il faut un snapshot fait avec cette
  version : les anciens ne le notaient pas.
- « Vs autre snapshot » : avec un snapshot pris sans droits administrateur, des
  branches entières passaient pour ajoutées, et la page proposait de les vider.
  Seules les branches présentes dans les deux copies sont comparées. Dans les deux
  modes, la page dit combien manquent.
- La page ne propose plus rien hors des branches que Wintyx sauvegarde lui-même,
  même si un autre programme dépose un fichier dans le dossier des sauvegardes.
- Un export du registre interrompu ne passe plus pour une sauvegarde complète, et
  « Restaurer » dit quand une sauvegarde ne contenait rien à remettre.
- Une valeur que Wintyx ne sait pas remettre s'affiche avec une case grisée.

## [1.1.0] - 2026-12-22

### Ajouté

- Page « Plan de machine » : l'état lu de chaque réglage, l'application de la
  sélection après point de restauration et instantané, la relecture de chaque
  opération et le retour à l'état d'avant. Une garde hebdomadaire remet ce qui
  a été validé et signale une appli revenue, sans la retirer.
- La garde hebdomadaire dit ce qu'elle a remis, avec la valeur qu'elle avait
  trouvée. Sur chaque ligne, « Laisser comme ça » garde la nouvelle valeur et
  « Remettre ma valeur » rend l'ancienne ; dans les deux cas, la garde n'y touche
  plus. Une lecture qui échoue est refaite une fois avant de compter une erreur.
- Un interrupteur « Suivi par la garde » sur chaque réglage d'un plan de machine.
- `wintyx-cli plan garde-laisser`, `garde-suivre` et `garde-laisses` font la même
  chose en ligne de commande, sans droits administrateur. La liste se modifie
  aussi à la main, dans `%APPDATA%\Wintyx\reglages.json` ; un fichier illisible
  est mis de côté, jamais remplacé en silence.
- La garde tourne depuis une copie protégée, `Program Files\Wintyx\garde`, qu'un
  programme du compte ne peut pas remplacer. Après une mise à jour de Wintyx, la
  réactiver recopie la nouvelle version.
- Six types d'opération : valeur du registre, démarrage d'un service, tâche
  planifiée, programme lancé au démarrage, démarrage d'une appli du Store, appli
  du Store à désinstaller.
- `wintyx-cli.exe` : les mêmes actions en ligne de commande, sans écran, avec un
  aperçu à blanc et une sortie JSON.
- Un fichier d'état, sans donnée identifiante, pour les outils de supervision ;
  une case le coupe.
- `wintyx.exe --page <id>` ouvre une page directement, et Wintyx ne tourne plus
  qu'en une seule instance.

### Modifié

- Page Démarrage : une entrée coupée par le Gestionnaire des tâches ou par un
  plan s'affiche inactive, et « Réactiver » la remet.

### Corrigé

- « Relancer en admin » garde bien une instance élevée, et l'invite de contrôle
  de compte n'expire plus quand elle reste ouverte.
- La garde ne signale plus chaque semaine une appli retirée exprès du plan.
- Lancé depuis PowerShell 7, Wintyx retrouve les modules de Windows PowerShell
  dont il a besoin.

### Sécurité

- Dépendances mises à jour : serde_json (RUSTSEC-2026-0649, RUSTSEC-2026-0650),
  cookie 0.18.3, url 2.5.9, et minimatch en partie.

## [1.0.0] - 2026-11-11

Première version publique. Wintyx analyse, nettoie, optimise et durcit Windows 10 et 11, en local, sans compte ni télémétrie.

### Ajouté

- Un tableau de bord qui donne le score global, cinq domaines, la tendance sur 7 et 30 jours et l'état de Windows Defender.
- Profils de réglages, nettoyage, performance, programmes au démarrage et applications préinstallées pour alléger le système.
- Durcissement, services, protection des données et scanner de menaces avec un score de risque.
- Monitoring en temps réel, santé, réseau, disques, mémoire, et pilotes en double, fantômes, obsolètes ou non signés.
- Mises à jour, tâches planifiées, sauvegarde du registre, comparaison d'instantanés, journaux et benchmark avant et après.
- Sauf le nettoyage, chaque action en lot montre ce qu'elle va changer, prend un instantané du registre et, en mode administrateur, demande un point de restauration.
- Interface en français, palette de commandes au clavier, thèmes sombre et clair, navigation complète sans souris.
