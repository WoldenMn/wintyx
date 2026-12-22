# Changelog

Toutes les modifications notables de Wintyx sont documentées ici.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et
le projet adhère au [versionnage sémantique](https://semver.org/lang/fr/).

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
- Chaque action en lot montre ce qu'elle va changer, prend un instantané du registre et, en mode administrateur, un point de restauration.
- Interface en français, palette de commandes au clavier, thèmes sombre et clair, navigation complète sans souris.
