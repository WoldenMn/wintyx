# Wintyx

[![Version](https://img.shields.io/github/v/release/WoldenMn/wintyx?label=version&color=2EC4D6)](https://github.com/WoldenMn/wintyx/releases/latest)
[![Usage gratuit](https://img.shields.io/badge/usage-gratuit-2EC4D6)](LICENSE)
![Windows 10 et 11](https://img.shields.io/badge/Windows-10%20et%2011-0078D4)

Wintyx nettoie, allège et sécurise Windows 10 et 11 depuis une seule fenêtre, en français, gratuitement, sans compte à créer.

![Tableau de bord de Wintyx : score global, cinq domaines, évolution sur trente jours et état de l'antivirus](captures/tableau-de-bord.webp)

*Les captures de cette page montrent un PC d'exemple.*

## Télécharger

**[Télécharger la dernière version](https://github.com/WoldenMn/wintyx/releases/latest)**

| Fichier | Pour qui |
|---------|----------|
| `Wintyx_<version>_x64-setup.exe` | Vous, très probablement. S'installe pour votre compte, sans droits administrateur |
| `Wintyx_<version>_x64_fr-FR.msi` | Un parc de machines, par stratégie de groupe ou outil de déploiement |

Il faut Windows 10 ou 11 en 64 bits. Le `.exe` pèse environ 3 Mo, le `.msi` environ 6. Wintyx s'affiche avec WebView2, déjà présent sur Windows 11 et sur un Windows 10 à jour. S'il manque, l'installeur le télécharge chez Microsoft.

Wintyx ne se met pas à jour tout seul. Pour changer de version, lancez le nouvel installeur par-dessus l'ancienne. Si vous avez déjà la 1.0.0 ou la 1.1.0, choisissez **Ne pas désinstaller** quand l'installeur la signale : l'autre choix s'arrête sur une erreur, sans rien effacer.

### Vérifier le fichier avant de l'ouvrir

L'installeur ne porte pas de signature numérique. Au premier lancement, Windows affiche donc **Windows a protégé votre ordinateur**. Avant de continuer, comparez l'empreinte du fichier avec celle que la page de la version affiche à côté de son nom, après `sha256:`. Dans le dossier du téléchargement, cette commande PowerShell la calcule :

```powershell
Get-FileHash .\Wintyx_*_x64-setup.exe -Algorithm SHA256
```

PowerShell l'écrit en majuscules et GitHub en minuscules, cette différence ne compte pas. Les deux sont identiques ? Cliquez sur **Informations complémentaires**, puis sur **Exécuter quand même**. Sinon, laissez ce fichier fermé et téléchargez-le de nouveau ici.

## Ce que fait l'application

**Savoir où en est le PC.** Cinq scores disent ce qui est déjà réglé : vie privée, services, durcissement, performance, applications préinstallées. Un clic sur l'un d'eux ouvre le détail, ligne par ligne.

**Faire le ménage.** Fichiers temporaires, cache de Windows Update, corbeille, programmes qui se lancent au démarrage, et 29 applications livrées avec Windows que vous n'avez peut-être jamais ouvertes.

**Fermer ce qui ne sert pas.** Seize contrôles de sécurité, quatorze services et vingt et un réglages de vie privée, chacun expliqué en une phrase avant que vous décidiez.

![Page Durcissement : chaque contrôle de sécurité avec son niveau, son état et son bouton Corriger](captures/durcissement.webp)

**Trier les pilotes.** Les doublons, ceux d'un appareil qui n'est pas branché en ce moment, ceux qui ont plus de deux ans et ceux qui ne sont pas signés, dans une seule liste. Rebranchez vos appareils avant de nettoyer.

![Page Pilotes : le total, puis les doublons, les fantômes et les obsolètes, avec un bouton pour chacun](captures/pilotes.webp)

**Mesurer.** Un suivi en direct du processeur et de la mémoire, un benchmark avant et après une optimisation, et l'évolution de vos scores sur 7 et 30 jours.

![Page Monitoring live en thème clair : processeur, mémoire, chaque cœur et les programmes les plus gourmands](captures/suivi-en-direct.webp)

**Revenir en arrière.** Avant une action en lot, Wintyx copie sept branches sensibles du registre. Une page montre ensuite ce qui a changé et remet les valeurs que vous cochez.

Les tâches planifiées, le réseau, les disques, la mémoire, les sauvegardes, les journaux et les profils ont aussi leur page, décrite dans le [guide](docs/USER_GUIDE.md). L'application a un thème sombre et un thème clair, et s'utilise aussi au clavier.

## Avant de cliquer partout

Wintyx modifie Windows pour de vrai : registre, services, pilotes, tâches planifiées. Lisez ce qu'une action va changer avant de valider. Pour une longue liste, la confirmation montre souvent les huit premiers éléments et compte les autres. Tout est sur la page concernée.

- **Tout ne revient pas en un clic.** Un fichier nettoyé est perdu. Une application supprimée se réinstalle depuis le Microsoft Store. Un réglage changé un par un se remet à la main : Wintyx note son ancienne valeur quand c'était un texte ou un nombre, et beaucoup de réglages n'en ont pas sur un Windows neuf. Le [guide](docs/USER_GUIDE.md#avant-et-après-une-action) dit lesquels ne laissent pas de trace.
- **Certains réglages coupent des fonctions utiles.** Le bouton « Protéger tout » du tableau de bord ferme le Bureau à distance, comme le profil « Bureau ». Le profil « Discrétion max » coupe aussi l'impression, et le [guide](docs/USER_GUIDE.md) dit comment la rallumer.
- **Ce n'est pas un antivirus.** Le scanner lit des réglages et signale ce qui sort de l'ordinaire, il ne cherche pas de virus dans vos fichiers. Gardez Windows Defender ou le vôtre.
- **Un point de restauration n'est pas garanti.** Windows en accepte un par 24 heures, et seulement avec les droits administrateur. Avant une action en lot, Wintyx affiche « Point de restauration créé » quand c'est fait, et vous prévient si la limite de 24 heures l'en empêche. Un autre échec est seulement noté dans le journal : si le premier message ne vient pas, considérez qu'il n'y a pas de point.
- **100 partout n'est pas un but.** Le score compte des recommandations appliquées, pas un niveau de danger.

Sans droits administrateur, vous pouvez déjà presque tout consulter. Pour modifier un réglage commun à tout le PC, le bouton **Relancer en admin**, en bas de la fenêtre, rouvre Wintyx avec ces droits.

## Vos données

Ni compte, ni publicité, ni télémétrie. Les scores, journaux et sauvegardes restent dans votre dossier utilisateur, et le [guide](docs/USER_GUIDE.md#où-sont-vos-données) donne chaque emplacement.

Wintyx contacte Internet dans deux cas, et seulement quand vous cliquez : un `ping` pour le test de connexion et le benchmark (`8.8.8.8`, `1.1.1.1`, `google.com` ou l'adresse de votre choix), et la lecture de votre adresse IP publique auprès d'`api.ipify.org`.

Sa fenêtre s'affiche avec WebView2, un composant de Windows. Microsoft peut en recevoir des données de diagnostic, dont une partie dépend du réglage **Diagnostics et commentaires** de Windows. Wintyx n'envoie pas vos données par là.

## En savoir plus

| Page | Contenu |
|------|---------|
| [Guide d'utilisation](docs/USER_GUIDE.md) | L'application page par page |
| [Plans de machine](docs/MACHINE_PLANS.md) | Pour utilisateurs avancés : vos réglages dans un fichier, vérifiés chaque semaine, et la ligne de commande |
| [Nouveautés](CHANGELOG.md) | Ce qui change d'une version à l'autre |
| [Sécurité](SECURITY.md) | Ce que Wintyx touche, ses protections, ses limites |
| [Composants tiers](LICENCES-TIERCES.txt) | Les logiciels d'autres auteurs que Wintyx contient, et leurs licences |

Pour un bug ou une idée, ouvrez une [issue](https://github.com/WoldenMn/wintyx/issues/new/choose) avec votre version de Wintyx, celle de Windows et les étapes. Une faille de sécurité se signale en privé, la marche à suivre est dans [SECURITY.md](SECURITY.md).

## Licence

Wintyx est gratuit, chez vous comme au travail. Vous pouvez donner l'installeur d'origine à qui vous voulez, gratuitement et avec sa licence. Le modifier, le vendre, le louer, l'intégrer à un autre produit ou service, ou le décompiler demande un accord écrit, hors des cas prévus par la loi. Le nom, le logo et les captures ne servent pas à un autre produit, et la fouille de textes et de données comme l'entraînement d'IA sont refusés.

À partir de la version 1.2.0, le code source n'est plus publié. Les versions 1.0.0 et 1.1.0 ne sont plus proposées ici ; si vous les avez déjà, elles gardent leur licence MIT.

Le texte complet est dans [LICENSE](LICENSE), les composants d'autres auteurs dans [LICENCES-TIERCES.txt](LICENCES-TIERCES.txt).

© 2026 WOLDENM
