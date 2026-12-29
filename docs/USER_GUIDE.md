# Guide d'utilisation de Wintyx

Ce guide suit l'application page par page : ce que chacune affiche, ce que font ses boutons, et ce qui ne revient pas en arrière. Les mots en gras sont ceux que vous lisez à l'écran.

- [Installer et ouvrir](#installer-et-ouvrir)
- [Droits administrateur](#droits-administrateur)
- [Se repérer dans la fenêtre](#se-repérer-dans-la-fenêtre)
- [Lire les scores](#lire-les-scores)
- [Quand Wintyx ne sait pas](#quand-wintyx-ne-sait-pas)
- [Avant et après une action](#avant-et-après-une-action)
- [Principal](#principal)
- [Optimisation](#optimisation)
- [Sécurité](#sécurité)
- [Système](#système)
- [Outils](#outils)
- [En bas du menu](#en-bas-du-menu)
- [Où sont vos données](#où-sont-vos-données)
- [Désinstaller ou repartir de zéro](#désinstaller-ou-repartir-de-zéro)
- [En cas de problème](#en-cas-de-problème)

## Installer et ouvrir

1. Téléchargez `Wintyx_<version>_x64-setup.exe` sur la page des [versions](https://github.com/WoldenMn/wintyx/releases) et lancez-le. Le [README](../README.md#vérifier-le-fichier-avant-de-louvrir) explique l'avertissement de Windows et comment vérifier le fichier avant.
2. L'installeur montre la licence, propose un dossier, puis pose Wintyx pour votre compte. Il ne demande pas de droits administrateur.
3. À l'ouverture, Wintyx lit l'état du PC. Cela prend quelques secondes, plus sur une machine lente, puis le tableau de bord s'affiche.

Lire n'écrit rien : tant que vous ne cliquez pas sur un bouton d'action, aucun réglage ne change.

## Droits administrateur

Sans ces droits, Wintyx lit presque tout. Lui échappent la liste des points de restauration, le verrouillage de compte et, au nettoyage, les dossiers que Windows réserve aux administrateurs.

Il en faut en revanche pour écrire les réglages communs à tout le PC, arrêter ou démarrer un service, corriger un durcissement, retirer un pilote, désactiver une tâche planifiée, créer un point de restauration ou remettre une sauvegarde du registre. La plupart de ces boutons portent alors un cadenas et l'info-bulle **Droits administrateur requis**. Quelques-uns restent cliquables (**Protéger**, **Optimiser**, **Désactiver** une tâche) : si les droits manquent, un message le dit et rien n'est modifié.

Pour les obtenir, cliquez sur **Relancer en admin**, en bas de la fenêtre. Windows demande votre accord, puis Wintyx se rouvre avec ces droits.

## Se repérer dans la fenêtre

Le menu de gauche mène aux 26 pages : le **Tableau de bord** en haut, quatre groupes au milieu (**Optimisation**, **Sécurité**, **Système**, **Outils**), puis **Diagnostic**, **Aide** et **À propos** en bas, sous le bouton qui bascule entre thème sombre et thème clair.

Une pastille sur une ligne du menu signale un point à regarder : le nombre de tâches suspectes, un « ! » quand le score de durcissement ou de services est faible, un « ? » quand les tâches n'ont pas pu être vérifiées.

| Touche | Effet |
|--------|-------|
| `Ctrl+K` | Ouvre la recherche de page. Les accents et les majuscules ne comptent pas |
| `Tab`, `Maj+Tab` | Passe d'un élément au suivant, ou au précédent |
| `Échap` | Ferme la fenêtre de confirmation, sans rien appliquer |
| `Entrée` | Active le bouton sélectionné. Pour une action risquée, c'est **Annuler** qui l'est au départ |

## Lire les scores

Un score mesure la part des recommandations de Wintyx déjà en place, de 0 à 100. **Ce n'est pas un niveau de danger** : un Windows neuf, jamais réglé, part bas sans être menacé.

| Domaine | Ce qui est compté |
|---------|-------------------|
| Protection des données | 20 réglages de vie privée |
| Services | 14 services Windows arrêtés ou absents ; un service à risque élevé pèse 3 points, moyen 2, faible 1 |
| Durcissement | 16 contrôles de sécurité, ceux que Wintyx n'arrive pas à lire mis à part |
| Performance | 10 réglages |
| Bloatware | 29 applications préinstallées, comptées quand elles sont absentes |

Le score global est la moyenne des cinq. Sur les cartes, il passe à l'orange sous 80 et au rouge sous 50. Viser 100 partout n'a pas de sens : si vous imprimez, gardez le service d'impression.

## Quand Wintyx ne sait pas

Une mesure ratée est signalée, à deux exceptions près : l'occupation du disque (tableau de bord) et les doublons de pilotes affichent alors 0.

| À l'écran | Page | Ce que cela veut dire |
|-----------|------|------------------------|
| **Inconnu** | Durcissement, Services | L'état n'a pas pu être lu. Pas de bouton d'action sur cette ligne, et le contrôle sort des lots. Relancer en administrateur suffit souvent |
| **Configuration manuelle** | Durcissement | Wintyx vérifie ce point mais ne sait pas le régler d'un clic. C'est le cas de Credential Guard |
| **Non installé** | Services | Ce Windows n'a pas ce service. Il compte comme un service arrêté |
| **Inaccessible sans droits administrateur** | Nettoyage | Le dossier ne se lit pas sans ces droits, sa taille est donc inconnue |
| **Non analysé** | Scanner de menaces | Une vérification a échoué. L'indice affiché ne couvre que les autres |
| **Lecture impossible** | Tableau de bord | Un domaine n'a pas pu être lu. Le score global est calculé sans lui, et la carte le dit |
| **Indisponible**, **Indéterminé** | Mises à jour, Réseau, Sauvegarde | La valeur n'a pas été lue. **Réessayer** relance la lecture quand il est proposé |

Si une page entière ne charge pas, un bloc rouge donne la cause, avec **Réessayer** et **Diagnostiquer**.

## Avant et après une action

Une action sur une seule ligne demande une confirmation, puis s'applique. Une action en lot (**Tout optimiser**, **Appliquer essentiels**, un profil…) en fait plus :

1. La confirmation montre ce qui va changer, quand l'action sait le calculer. Au-delà de huit éléments, elle écrit « ... et 12 autres » : la liste entière est sur la page.
2. Wintyx exporte sept branches sensibles du registre et demande un point de restauration à Windows. **Point de restauration créé** s'affiche quand il existe, et un autre message signale la limite d'un point par 24 heures. Un échec d'une autre cause, comme une protection du système désactivée, est seulement noté dans le journal.
3. Si l'export échoue en entier, il vous demande si vous continuez quand même.
4. Le résultat est annoncé tel quel, échecs compris.

Sans droits administrateur, une seule des sept branches s'exporte et aucun point n'est demandé. Un message dit alors que la sauvegarde est partielle, mais pas qu'aucun point n'a été demandé.

Le nettoyage est à part. Il demande confirmation, mais ne copie rien avant.

**Ce que l'on peut remettre.**

| Ce qui a changé | Comment revenir |
|-----------------|-----------------|
| Une valeur des sept branches, après une action en lot | **Comparer snapshots**, y compris pour retirer une valeur que Wintyx a ajoutée |
| Un autre réglage du registre, qui avait déjà une valeur | Si c'était un texte ou un nombre, l'ancienne est notée en clair dans `%LOCALAPPDATA%\Wintyx\RegistryBackups`, à remettre à la main |
| Un autre réglage du registre, qui n'avait pas de valeur | Aucune trace. C'est fréquent sur un Windows neuf, surtout pour les réglages de sécurité |
| Le plan d'alimentation, le verrouillage de compte, le compte Invité | Aucune trace. Relevez l'état de départ avant de cliquer |
| Une application supprimée | Le Microsoft Store |
| Un fichier nettoyé | Il ne revient pas |

Quand il n'y a pas de trace, reste la restauration du système de Windows. Créez un point depuis la page **Sauvegarde** avant de commencer.

Après l'arrêt d'un service ou la désactivation d'un programme au démarrage, le message de confirmation propose **Annuler** pendant quelques secondes.

## Principal

### Tableau de bord

Le score global, les cinq domaines (cliquez sur une carte pour le détail), l'évolution sur 7 et 30 jours, l'état de Windows Defender ou de l'antivirus qui le remplace, et un résumé du matériel.

- **Rafraîchir** relit tout.
- **Rapport** écrit une page HTML sur votre Bureau et l'ouvre. Elle contient le nom du PC, votre nom d'utilisateur et vos adresses réseau : relisez-la avant de l'envoyer à quelqu'un.
- **Protéger tout** applique les réglages de vie privée et les durcissements essentiels. Le Bureau à distance en fait partie : il ne répondra plus. La confirmation montre les huit premiers changements et compte les autres, qui sont sur les pages **Protection données** et **Durcissement**.

## Optimisation

### Profils

Un profil applique d'un coup des réglages pris dans six domaines : vie privée, durcissement, performance, services, bloatware et démarrage. Quatre sont fournis :

| Profil | Ce qu'il fait | Applications retirées |
|--------|---------------|-----------------------|
| **Bureau** | Vie privée, durcissements essentiels, peu d'optimisations. Il coupe le Bureau à distance | 5 |
| **Discrétion max** | Tout au maximum. Il coupe aussi l'impression, la biométrie et la recherche de fichiers | les 29 |
| **Gaming** | Télémétrie et identifiant publicitaire coupés, toutes les optimisations, aucun durcissement | 22, Xbox gardé |
| **Performance** | Toutes les optimisations, aucun durcissement, plus de recherche de fichiers dans le menu Démarrer | 5 |

**+ Cloner un preset** en fait une copie à votre nom, jusqu'à 20. **Éditer** change son nom, sa description et la liste de ce qu'il applique. **Supprimer** retire la copie, pas ce qu'elle a déjà appliqué.

Un élément refusé ou absent est compté dans le résultat et n'arrête pas les autres. Appliquez un profil en administrateur, sinon une bonne partie échouera.

### Plan de machine

Une fonction avancée : vos propres réglages, décrits dans un fichier, appliqués, vérifiés et surveillés. La page reste vide tant que vous n'en avez pas importé. Tout est dans [MACHINE_PLANS.md](MACHINE_PLANS.md).

### Nettoyage

La page mesure six emplacements : les fichiers temporaires de votre compte, ceux de Windows, les données Prefetch, les téléchargements de Windows Update, la corbeille et le cache des miniatures.

**Nettoyer** en vide un, **Tout nettoyer** vide tous ceux qui sont accessibles, après confirmation. **La suppression est définitive** et ne passe pas par la corbeille. Les fichiers en cours d'utilisation restent en place et sont comptés comme non supprimés.

### Performance

Dix réglages : effets visuels, animations, transparence, Mode Jeu, préchargement, limitation de puissance, deux réglages réseau, plan d'alimentation et lancement de OneDrive au démarrage. **Optimiser** en applique un, **Tout optimiser** les applique tous.

Le gain dépend beaucoup du PC. La page **Benchmark** sert à le mesurer plutôt qu'à le supposer.

### Démarrage

La liste des programmes qui se lancent avec Windows, avec leur origine et leur état **Actif** ou **Inactif**. **Désactiver** les empêche de se lancer sans les désinstaller, **Réactiver** les remet. Un programme coupé dans le Gestionnaire des tâches apparaît inactif ici aussi, sauf s'il se lance depuis le dossier Démarrage. Certains programmes 32 bits et les applications du Store n'y sont pas, le Gestionnaire des tâches les montre.

Attention aux lignes marquées **RunOnce** : ce sont des lancements prévus une seule fois, souvent la fin d'une installation. Les désactiver les efface, sans retour possible.

### Bloatware

29 applications livrées avec Windows ou poussées par Microsoft : jeux, Xbox, Météo, Cartes, Teams personnel… **Supprimer** en retire une de votre compte, **Tout supprimer** retire toutes celles qui sont installées. La liste contient aussi la Caméra, l'Horloge et l'ancienne application Courrier. Regardez-la sur la page avant de tout supprimer, car la confirmation ne montre que les huit premières.

## Sécurité

### Durcissement

Seize contrôles, en deux niveaux.

| Niveau | Contrôles |
|--------|-----------|
| **Essentiel** | Bureau à distance, SMBv1, exécution automatique des clés USB, contrôle de compte utilisateur (UAC), WDigest, LLMNR, NetBIOS, Credential Guard |
| **Recommandé** | Windows Script Host, journalisation PowerShell, spouleur d'impression, IPv6, partages administratifs, compte Invité, verrouillage de compte, audit avancé |

**Corriger** agit sur une ligne, **Appliquer essentiels** sur le premier niveau, **Appliquer tout** sur les deux. L'icône d'aide d'une ligne en explique l'intérêt.

Certaines corrections coupent une fonction dont vous vous servez peut-être : le Bureau à distance ne répond plus, une imprimante cesse d'imprimer. Avancez ligne par ligne si vous n'êtes pas sûr.

Deux corrections font moins que leur nom ne le laisse croire :

- **SMBv1** coupe le partage depuis ce PC. Les appareils qui ne connaissent que SMBv1 n'accèdent plus à ses dossiers partagés. L'accès de ce PC à un vieux disque réseau, lui, n'est pas coupé.
- **NetBIOS** reste actif. Wintyx arrête seulement la recherche de noms par diffusion, celle qui interroge tout le réseau local. Pour le couper entièrement, passez par les propriétés de chaque carte réseau, onglet WINS.

### Services

Quatorze services Windows souvent inutiles chez un particulier, groupés par niveau de risque : télémétrie, Xbox, télécopie, géolocalisation, biométrie, indexation… **Arrêter** coupe le service et l'empêche de repartir au prochain démarrage. **Démarrer** le relance et lui rend son mode de démarrage d'origine, sauf la télémétrie (DiagTrack) si la vie privée l'a déjà coupée.

### Protection des données

Dans le menu, la page s'appelle **Protection données**. Elle regroupe 21 réglages par catégorie : télémétrie, recherche, publicité, localisation, activité, saisie, réseau et rapports d'erreurs. **Protéger** en applique un, **Tout protéger** applique tous ceux qui sont recommandés.

Un seul est marqué **Facultatif** : SmartScreen. Le couper réduit ce qui part chez Microsoft, mais aussi votre protection contre les sites et les fichiers piégés. Il reste donc en dehors du score, des lots et des profils.

### Scanner de menaces

**Lancer le scan** passe en revue six sources : tâches planifiées, programmes au démarrage, ports ouverts, services non signés, clés de registre de démarrage et pare-feu. Le résultat donne un indice de risque de 0 à 100, un état par source et la liste de ce qui mérite un regard.

Le scanner lit des réglages et des signatures, il ne cherche pas de virus dans vos fichiers : **gardez votre antivirus**. Un logiciel honnête mais non signé peut apparaître. Rien n'est supprimé, chaque ligne porte **Correction manuelle requise**.

## Système

### Monitoring live

Le processeur, chaque cœur, la mémoire et les dix programmes les plus gourmands, en continu. Le curseur **Intervalle** va de 1 à 5 secondes, et l'intervalle réellement tenu s'affiche à côté. **Arrêter** met le suivi en pause.

### Santé système

La même mesure en plus court : deux anneaux pour le processeur et la mémoire, la durée depuis le dernier démarrage et le matériel.

### Réseau

- **Pare-feu** : l'état des trois profils (Domaine, Privé, Public). Wintyx ne lit pas les règles une par une.
- **Connectivité** : **Tester** envoie un ping à `8.8.8.8`, `1.1.1.1` et `google.com`.
- **IP publique** : **Afficher** la demande à `api.ipify.org`. Rien n'est demandé tant que vous ne cliquez pas.
- **DNS** : vide le cache des noms de domaine.
- **Test ping personnalisé** : l'adresse de votre choix.
- **Adaptateurs réseau** : adresses, passerelle, vitesse et DNS de chaque carte.

### Disques

L'espace utilisé et libre de chaque lecteur, disques amovibles compris s'ils sont branchés à ce moment-là.

### Pilotes

L'audit classe ce qu'il trouve en cinq catégories. Cliquez sur un chiffre pour filtrer la liste.

| Catégorie | Ce que cela veut dire |
|-----------|------------------------|
| **Non signés** | Pas de signature numérique valide. À regarder en premier |
| **Doublons** | D'anciennes versions d'un pilote sont restées à côté de la plus récente |
| **Fantômes** | Le périphérique n'est pas branché en ce moment, mais Windows garde sa trace |
| **Obsolètes** | Plus de deux ans, hors pilotes Microsoft |
| **OEM tiers** | Fourni par un fabricant. C'est une information, pas un défaut |

**Désinstaller** retire un pilote, **Supprimer** un périphérique fantôme, et **Nettoyer fantômes** les retire tous. Windows garde le dernier mot : il refuse de retirer un pilote dont un périphérique se sert encore.

Avant **Nettoyer fantômes**, rebranchez ce dont vous vous servez. Un casque débranché il y a une minute compte comme un fantôme, au même titre qu'une imprimante partie depuis des années.

Un pilote ancien n'est pas forcément mauvais. Avant d'en retirer un, ayez le nouveau sous la main.

### Mémoire

Le total et la part utilisée, les emplacements occupés, chaque barrette (vitesse, type, fabricant) et les quinze programmes qui prennent le plus de mémoire.

## Outils

### Mises à jour

La version exacte de Windows, la date de la dernière mise à jour et l'historique des correctifs installés. Cette page parle de Windows, pas de Wintyx, et n'installe rien.

### Tâches planifiées

Trois listes. **Suspectes** : un indice sérieux de détournement. **À vérifier** : une tâche sans auteur connu ou qui lance un interpréteur de commandes, le plus souvent posée par un logiciel ordinaire. **Toutes** : l'ensemble des tâches actives. **Désactiver** coupe la tâche sans la supprimer. Elle quitte alors la liste, et se remet depuis le Planificateur de tâches de Windows.

### Sauvegarde

- **Créer un point de restauration**, si Windows n'en a pas déjà fait un dans les dernières 24 heures. Dans ce cas, la page le dit au lieu d'annoncer un succès.
- **Sauvegarder les clés critiques** exporte les sept branches du registre que Wintyx surveille.
- **Restaurer** remet les valeurs d'une de ces sauvegardes, sans retirer ce qui a été ajouté depuis : pour ça, passez par **Comparer snapshots**. Le fichier est lu avant : il est refusé s'il supprime quelque chose ou s'il touche à autre chose que ces branches.
- La liste des points de restauration de Windows, avec les droits administrateur.

La carte **Protection système Windows** dit seulement si une stratégie la désactive. L'état de chaque disque se lit dans Paramètres > Système > Protection du système.

### Comparer snapshots

Un snapshot est la copie des sept branches prise avant une action en lot. Cette page montre ce qui a changé depuis.

1. Choisissez **Vs état actuel** ou **Vs autre snapshot**, puis le ou les snapshots.
2. Lancez la comparaison. Les différences se filtrent : modifiés, supprimés, ajoutés.
3. Cochez ce que vous voulez remettre, puis **Restaurer la sélection**. Wintyx prend d'abord un nouveau snapshot, et n'accepte pas plus de 50 changements à la fois.

Les valeurs communes à tout le PC demandent les droits administrateur. Une ligne à la case grisée se regarde seulement : Wintyx ne sait pas annuler ce changement.

Seules les branches présentes dans le snapshot sont comparées, ou dans les deux avec **Vs autre snapshot**, et la page dit combien manquent. Un snapshot pris sans droits administrateur n'en contient qu'une. Une sous-clé créée après le snapshot n'apparaît pas avec **Vs état actuel** : refaites une sauvegarde et comparez les deux.

### Logs

Le journal du jour, 200 lignes au plus, rafraîchi toutes les 5 secondes. Deux listes le filtrent : la portée (**Actions uniquement** garde les sauvegardes, les services, les refus et les échecs ; un réglage appliqué avec succès n'écrit pas de ligne) et le niveau. Les jours précédents sont dans le dossier des journaux, gardé une semaine.

### Benchmark

Quatre mesures en quelques secondes : processeur, mémoire, disque et latence réseau. **Optimiser & Re-tester** applique les réglages de la page Performance, puis mesure à nouveau et affiche l'écart.

L'historique garde les 20 derniers résultats, la page montre les cinq plus récents. Deux mesures ne se comparent bien que dans les mêmes conditions : fermez ce qui tourne à côté.

## En bas du menu

- **Diagnostic** vérifie les quatre choses dont Wintyx dépend : l'accès aux informations de Windows (WMI), PowerShell, les droits administrateur et son dossier de données. Si l'une d'elles tombe, un bandeau rouge le signale sur toutes les pages. L'absence de droits administrateur n'est qu'un avertissement.
- **Aide** reprend l'essentiel de ce guide dans l'application.
- **À propos** donne la version installée. C'est elle qu'il faut indiquer quand vous signalez un problème.

## Où sont vos données

| Emplacement | Contenu |
|-------------|---------|
| `%LOCALAPPDATA%\Wintyx\Logs` | Journaux, gardés 7 jours |
| `%LOCALAPPDATA%\Wintyx\Backups` | Exports du registre, dont les snapshots |
| `%LOCALAPPDATA%\Wintyx\RegistryBackups` | Ancienne valeur de chaque réglage du registre remplacé, quand c'était un texte ou un nombre |
| `%LOCALAPPDATA%\Wintyx\scores_history.json` et `benchmarks.json` | Historique des scores (90 jours) et des benchmarks |
| `%LOCALAPPDATA%\Wintyx\Plans` et `etat.json` | Suivi des plans de machine |
| `%APPDATA%\Wintyx` | Profils personnalisés, plans de machine et réglages |
| `HKCU\SOFTWARE\Wintyx` (registre) | Mode de démarrage d'origine des services arrêtés |
| `%LOCALAPPDATA%\com.wintyx.app` | Fichiers de WebView2, la fenêtre de Wintyx |
| Bureau | Les rapports que vous demandez, `Wintyx_Report_<date>.html` |

Wintyx n'envoie aucune de ces données. Ses sorties réseau sont celles de la page Réseau et le ping du benchmark. La fenêtre s'affiche avec WebView2, un composant de Windows : Microsoft peut en recevoir des données de diagnostic, dont une partie dépend du réglage **Diagnostics et commentaires** de Windows.

## Désinstaller ou repartir de zéro

Wintyx se désinstalle depuis Paramètres > Applications. Vos journaux, sauvegardes et profils restent sur le PC, au cas où vous en auriez encore besoin.

Si vous avez activé la garde d'un plan de machine, coupez-la **avant** de désinstaller : sa tâche planifiée et sa copie dans `Program Files\Wintyx\garde` ne partent pas avec l'application.

Pour repartir de zéro, fermez Wintyx et supprimez `%APPDATA%\Wintyx`, puis, dans `%LOCALAPPDATA%\Wintyx`, les dossiers et fichiers du tableau ci-dessus. **Ne supprimez pas `%LOCALAPPDATA%\Wintyx` en entier** : c'est aussi là que l'installeur recommandé pose l'application. Gardez `Backups` et `RegistryBackups` tant que vous pourriez vouloir revenir en arrière.

## En cas de problème

**Un message parle de privilèges administrateur.** Cliquez sur **Relancer en admin**, en bas de la fenêtre.

**Plusieurs pages sont en erreur en même temps.** Ouvrez **Diagnostic**. Si WMI est en échec, vérifiez dans l'outil Services de Windows que « Infrastructure de gestion Windows » est démarré.

**La latence du benchmark est énorme.** Votre pare-feu ou votre VPN bloque sans doute le ping. Les autres mesures restent valables, mais le score global baisse.

**Quelque chose ne marche plus après une action.** Pour une valeur du registre, voyez **Comparer snapshots**. Pour un service, **Démarrer** sur la page Services. L'impression n'y est pas : dans l'outil Services de Windows, remettez « Spouleur d'impression » en Automatique et démarrez-le. Sinon, la restauration du système de Windows, si un point a été créé avant l'action.

**Autre chose.** Ouvrez une [issue](https://github.com/WoldenMn/wintyx/issues/new/choose) avec votre version de Wintyx, celle de Windows et les étapes. Relisez le journal avant d'en coller un extrait : il contient des chemins et des noms propres à votre PC.
