# Plans de machine

Un plan de machine porte les reglages propres a un PC (valeurs du registre, services, taches planifiees, programmes au demarrage, applis du Store a retirer), decrits dans un fichier JSON qui reste chez vous, dans `%APPDATA%\Wintyx\plans\`. Il se pose une fois en ligne de commande : `wintyx-cli plan importer <plan.json> --nom <nom>`.

- **Apercu** : chaque element montre l'etat lu sur le PC (`deja fait`, `a faire (n sur m)`, `rien a faire (absent)`, `illisible`) et, deplie, chaque operation avec sa valeur actuelle.
- **Appliquer la selection** : les elements recommandes sont coches d'office. Wintyx prend un point de restauration et un instantane des valeurs d'avant, applique, puis relit chaque operation ; une operation non conforme a la relecture est comptee en erreur.
- **Revenir a avant** : remet l'etat d'avant d'une application ; une appli desinstallee ouvre sa page du Store.
- **Garde du lundi** : une tache planifiee (`wintyx-garde`) remet chaque lundi a 12:00 ce qui a ete valide si une mise a jour l'a defait, et signale une appli revenue sans la retirer. La carte liste ce que le dernier passage a remis, avec la valeur trouvee. `Couper la garde` la desactive sans la supprimer. La tache tourne avec les droits eleves, donc elle lance une copie de `wintyx-cli.exe` posee par « Activer la garde » sous `Program Files\Wintyx\garde`, que seuls les administrateurs peuvent changer ; reactiver la garde apres une mise a jour recopie la nouvelle version.
- **Ce que je ne touche pas** : une note du plan (`nonTouche`), affichee telle quelle avec sa raison. Elle n'exclut rien : ni l'application ni la garde ne la lisent. Pour qu'un reglage ne soit plus remis, voir [Garder un reglage a ta facon](#garder-un-reglage-a-ta-facon).
- **Sans ecran** : `wintyx-cli` fait tout cela en ligne de commande, par exemple dans une session SSH (`wintyx-cli plan apercu <nom>`, `appliquer <nom> --defaut`, `annuler --dernier`, `garde-apercu`, `garde-activer`, `garde-laisser <id>`). L'essai a blanc, sans rien ecrire, c'est `apercu` et `garde-apercu`. `--banc` ecrit vraiment sur la machine, mais sans droits ni point de restauration, journaux dans `%TEMP%\Wintyx-essai` ; `--essai` en est l'ancien nom, toujours accepte, qui le rappelle a chaque appel.

## Garder un reglage a ta facon

Un reglage change a la main (Parametres, `services.msc`, Planificateur) serait remis le lundi suivant. Trois gestes l'evitent :

- **Suivi par la garde**, l'interrupteur de chaque carte : eteint, la garde laisse toutes les operations de l'element. S'il affiche « 1 sur 4 laisse », un clic les remet toutes sous sa garde. Sans droits administrateur.
- **Laisser comme ca**, sur une ligne remise au dernier passage : la valeur posee par la garde reste, elle n'y touche plus. Sans droits administrateur.
- **Remettre ma valeur**, sur la meme ligne : remet la valeur que la garde avait trouvee, la relit, puis laisse l'operation. Demande les droits administrateur, comme « Appliquer la selection ». Si la valeur ne revient pas, rien n'est laisse et l'erreur s'affiche.

En ligne de commande, sans droits non plus :

```
wintyx-cli plan garde-laisser <id-element> [--plan <nom>]
wintyx-cli plan garde-suivre (<id-element> | --tout) [--plan <nom>]
wintyx-cli plan garde-laisses
```

Une operation laissee n'est ni lue ni remise par la garde, meme si un plan est illisible. « Appliquer la selection » la pose toujours si son element est coche : seule la garde la laisse.

Tout vit dans `%APPDATA%\Wintyx\reglages.json`, modifiable a la main :

```json
{
  "_aide": { "gardeLaisses": "...", "publierEtat": "..." },
  "gardeLaisses": [
    {
      "identite": "{\"type\":\"tache\",\"chemin\":\"\\\\Editeur\\\\\",\"nom\":\"Agent\"}",
      "element": "exemple",
      "quoi": "Tâche \\Editeur\\Agent : désactivée",
      "le": "2026-01-01T12:00:00",
      "geste": "laissé"
    }
  ],
  "publierEtat": true
}
```

Retirer une ligne remet l'operation sous la garde ; une liste vide fait tout suivre. `identite` seule est obligatoire, c'est elle que la garde compare. Un fichier absent, vide ou illisible ne laisse rien : la garde suit tout, et dit dans son journal qu'il est illisible. Wintyx ne remplace jamais un fichier illisible en silence, il le met de cote en `reglages.json.illisible-<date>`.

Chaque passage ecrit aussi la liste de ce qu'il a remis dans `%LOCALAPPDATA%\Wintyx\Plans\<date>_garde\remis.json`.

Une lecture qui echoue pendant un passage est refaite une fois apres 2 secondes. Le `journal.txt` du meme dossier porte `relu au 2e essai` si elle passe alors ; sinon la ligne `ERREUR` finit par `(2 essais)`, et elle seule compte dans les erreurs du bilan.

## Fichier d'etat pour la supervision

Apres chaque apercu, application ou passage de garde, Wintyx ecrit `%LOCALAPPDATA%\Wintyx\etat.json` (UTF-8, ecriture atomique), lisible par tout outil de supervision ou script. Il ne contient rien d'identifiant : ni nom de machine, ni utilisateur, ni chemin. La case « Publier l'etat » de la page le coupe (le fichier est alors retire) ; le reglage vit dans `%APPDATA%\Wintyx\reglages.json` (`"publierEtat": false`).

```json
{
  "schema": 1,
  "version": "2.21.0",
  "ecritLe": "2026-01-01T12:00:00",
  "reglages": { "total": 23, "enPlace": 21, "aFaire": 2, "illisibles": 0 },
  "derives": [{ "id": "exemple", "titre": "Reglage recommande qui n'est plus en place" }],
  "applisRevenues": ["Editeur.Appli"],
  "garde": { "active": true, "prochaine": "2026-01-05T12:00:00", "derniere": "2026-01-01T12:00:00" },
  "remisParLaGarde": ["Tâche \\Editeur\\Agent : désactivée"],
  "laissesParLaGarde": 1
}
```

`ecritLe`, `prochaine` et `derniere` sont en heure locale, sans fuseau ; `prochaine` et `derniere` valent `null` sans garde. `enPlace` compte les elements deja faits ou sans objet sur ce PC ; `derives` liste les elements recommandes qui ne sont pas en place. `remisParLaGarde` (libelles) et `laissesParLaGarde` (compte) viennent du dernier passage de la garde, depuis la 2.21.0 ; le dossier du profil, le nom d'utilisateur et le nom de machine y sont remplaces par leur variable Windows. Un lecteur qui trouve un `schema` plus recent que celui qu'il connait doit le traiter comme inconnu.

## Ouvrir une page directement

`wintyx.exe --page <id>` ouvre Wintyx sur une page (par exemple `--page machine-plan`), depuis un raccourci ou un Stream Deck. Wintyx tourne en une seule instance : relance alors qu'il est ouvert, il ramene sa fenetre au premier plan et change de page.
