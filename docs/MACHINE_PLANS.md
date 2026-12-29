# Plans de machine

Une fonction avancée, pour qui règle son PC à la main et en a assez de tout refaire après chaque mise à jour de Windows. Vous décrivez vos réglages dans un fichier, Wintyx les applique, vérifie qu'ils tiennent et peut les remettre chaque lundi.

Si vous débutez, vous n'en avez pas besoin : les [profils](USER_GUIDE.md#profils) font l'essentiel en deux clics.

## Importer un plan

Un plan est un fichier texte au format JSON. Il reste sur votre PC, dans `%APPDATA%\Wintyx\plans`, et ne part nulle part.

L'import se fait en ligne de commande, avec le programme `wintyx-cli.exe` posé à côté de Wintyx :

```powershell
& "$env:LOCALAPPDATA\Wintyx\wintyx-cli.exe" plan importer .\mon-plan.json --nom mon-pc
```

Ce chemin est celui de l'installeur recommandé. Le nom accepte des lettres sans accent, des chiffres, `-` et `_`. La page **Plan de machine** se remplit ensuite.

## Un petit exemple

Ce plan ne contient qu'un réglage : afficher les extensions de fichiers dans l'Explorateur.

```json
{
  "elements": [
    {
      "id": "extensions-visibles",
      "famille": "Explorateur",
      "defaut": true,
      "titre": "Afficher les extensions de fichiers",
      "pourquoi": "Un fichier facture.pdf.exe se repère tout de suite.",
      "operations": [
        {
          "type": "registre",
          "cle": "HKCU:\\Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced",
          "nom": "HideFileExt",
          "genre": "DWord",
          "valeur": 0
        }
      ]
    }
  ]
}
```

- `id` sert de nom court, unique dans le plan. C'est lui que l'on tape en ligne de commande.
- `famille`, `titre` et `pourquoi` sont ce que vous lirez sur la page.
- `defaut` coche l'élément d'avance quand il vaut `true`.
- `operations` liste ce qu'il faut poser. Un élément peut en regrouper plusieurs.

Un plan sait aussi régler un service, une tâche planifiée ou un programme au démarrage, et retirer une application du Store. Chaque opération est contrôlée à l'import : un plan qui vise une cible interdite est refusé en entier. Vous voulez en écrire un plus complet ? Posez la question dans une [issue](https://github.com/WoldenMn/wintyx/issues/new/choose).

## Lire et appliquer

Chaque élément du plan affiche l'état lu sur votre PC :

| Pastille | Ce que cela veut dire |
|----------|------------------------|
| `déjà fait` | Rien à changer |
| `à faire (2 sur 3)` | Deux opérations sur trois restent à poser |
| `rien à faire (absent)` | Ce service ou cette application n'existe pas sur ce PC |
| `illisible (1)` | Une lecture a échoué, **Relire l'état** la refait |

Dépliez un élément pour voir chaque opération et sa valeur du moment.

**Appliquer la sélection** pose les éléments cochés, avec les droits administrateur. Wintyx demande un point de restauration, note les valeurs d'avant, applique, puis relit chaque opération. Ce qui n'a pas tenu à la relecture est compté comme une erreur.

**Revenir à avant**, dans la carte **Applications**, remet l'état noté. Une application du Store désinstallée ne se remet pas toute seule : sa page du Store s'ouvre. La carte **Ce que je ne touche pas** affiche les notes que le plan contient. Ce sont des notes, elles n'empêchent rien.

## La garde du lundi

Une mise à jour de Windows remet parfois ses propres réglages. La garde repasse derrière : chaque lundi à midi, ou au démarrage suivant si le PC était éteint, elle remet ce que vous avez déjà appliqué et qui a bougé. Si une application retirée est revenue, elle vous le signale sans y toucher.

**Activer la garde** crée une tâche planifiée nommée `wintyx-garde`. Comme elle tourne avec des droits élevés, elle se lance depuis une copie rangée dans `Program Files\Wintyx\garde`, que seuls les administrateurs peuvent modifier. Après une mise à jour de Wintyx, activez-la de nouveau pour recopier la nouvelle version.

**Couper la garde** arrête la tâche sans la supprimer. Faites-le avant de désinstaller Wintyx, la tâche ne part pas avec lui.

### Garder un réglage à votre façon

Vous avez changé un réglage exprès, et la garde le remettrait lundi. Trois boutons l'évitent :

- **Suivi par la garde**, sur chaque élément : éteint, la garde ne s'occupe plus de lui.
- **Laisser comme ça**, sur une ligne remise au dernier passage : la valeur posée reste, la garde n'y revient plus.
- **Remettre ma valeur**, sur la même ligne : votre valeur revient, et la garde n'y touche plus. Celui-ci demande les droits administrateur.

Seule la garde en tient compte. Si vous relancez **Appliquer la sélection** avec l'élément coché, il est posé quand même.

Ces choix sont enregistrés dans `%APPDATA%\Wintyx\reglages.json`. Un fichier abîmé est mis de côté, jamais écrasé, et la garde suit alors tout le plan.

## En ligne de commande

`wintyx-cli.exe` fait la même chose sans fenêtre, par exemple depuis une session à distance. Lancé seul, il affiche son aide.

| Commande | Effet |
|----------|-------|
| `plan lister` | Les plans importés |
| `plan apercu <nom>` | L'état de chaque élément. N'écrit aucun réglage |
| `plan appliquer <nom> --defaut` | Applique les éléments cochés d'avance |
| `plan appliquer <nom> --ids <a,b>` | Applique ceux que vous nommez |
| `plan annuler --dernier` | Revient à l'état d'avant la dernière application |
| `plan garde-apercu` | Ce que la garde remettrait, sans rien remettre |
| `plan garde-etat` | L'état de la garde et le bilan du dernier passage |
| `plan garde-activer`, `plan garde-couper` | Allume ou coupe la garde |
| `plan garde-laisser <id>`, `plan garde-suivre <id>` | Sort un élément de la garde, ou l'y remet |
| `plan garde-laisses` | Ce que la garde laisse de côté |

Appliquer, revenir en arrière, allumer ou couper la garde demandent un terminal lancé en administrateur. Le code de sortie vaut `0` quand tout va bien, `1` s'il y a eu des erreurs, `2` si la commande est refusée.

## Fichier d'état pour la supervision

Après chaque aperçu, chaque application et chaque passage de la garde, Wintyx écrit un résumé dans `%LOCALAPPDATA%\Wintyx\etat.json`. Un script ou un outil de supervision peut le lire. Il ne contient ni nom de machine, ni nom d'utilisateur.

```json
{
  "schema": 1,
  "version": "1.2.0",
  "ecritLe": "2026-01-01T12:00:00",
  "reglages": { "total": 23, "enPlace": 21, "aFaire": 2, "illisibles": 0 },
  "derives": [{ "id": "extensions-visibles", "titre": "Afficher les extensions de fichiers" }],
  "applisRevenues": [],
  "garde": { "active": true, "prochaine": "2026-01-05T12:00:00", "derniere": "2026-01-01T12:00:00" },
  "remisParLaGarde": [],
  "laissesParLaGarde": 1
}
```

`derives` liste les réglages recommandés qui ne sont plus en place. Les heures sont locales, et `prochaine` comme `derniere` valent `null` sans garde. Décochez **Publier l'état** sur la page pour ne plus écrire ce fichier : il est alors retiré.

## Ouvrir une page directement

`wintyx.exe --page machine-plan` ouvre Wintyx sur cette page, depuis un raccourci par exemple. Si l'application tourne déjà, sa fenêtre revient au premier plan et change de page.
