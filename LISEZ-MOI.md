# Valoria Weather · Noël 0.4

**[Télécharger la bêta Windows x64](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.0-beta.1/Valoria-Noel-Natif-0.4-Windows-x64.zip)** · [English guide](README.md) · [Signaler un bug](https://github.com/Biscuitfr/Valoria-Weather/issues/new) · [Crédits et modifications](CHANGES.md) · [Compilation](BUILD.md)

Traverse une route enneigée à pied, puis repasse en voiture pour comparer les empreintes et les traces de pneus. Les flocons tombent dans le monde du jeu et la neige fraîche recouvre progressivement les marques. La neige habille aussi l’herbe, les arbres, les toits et les véhicules. Le mod fonctionne sans Menyoo ni ReShade.

[BSC](https://gta6-mods.fr/en/profile/bsc/) a adapté [Dynamic Weather & Seasons 0.9.1](https://github.com/kGierek/dynamic-weather-seasons/tree/de89393d33cc0749a40e6a33c4bc740c3f1cddd1) de lagman (kGierek). Valoria ajoute les profils de Noël et les raccourcis. Les effets météo et la neige interactive viennent du projet d’origine.

## Installation

La configuration de développement utilise **GTA VI 1.0.2.1, VODKA et [ViceHook](https://github.com/0x000NULL/vicehook) 0.14.2** sous Windows 64 bits. Les autres versions restent à vérifier. Utilise uniquement le mode histoire.

1. Télécharge [Valoria-Noel-Natif-0.4-Windows-x64.zip](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.0-beta.1/Valoria-Noel-Natif-0.4-Windows-x64.zip). Les archives de code source générées par GitHub nécessitent une compilation.
2. Ferme le jeu et sauvegarde tes réglages. Active les mods natifs et repère le dossier `mods` de VODKA qui contient le fichier actif `ViceHook.dll`. Si besoin, installe ViceHook séparément.
3. Dans **Fixes**, laisse **Dynamic Weather Fix** désactivé. **Rain Fix** peut rester activé. Désactive les autres contrôleurs météo, notamment Dynamic Weather & Seasons, DWSSnow et VarIableWeather, ainsi que les anciens filtres de neige Valoria.
4. Copie uniquement `mods/ValoriaNoelNatif.asi` depuis le ZIP dans ce même dossier `mods`, à côté de `ViceHook.dll`. Garde le reste de l’archive hors du jeu.
5. Lance le mode histoire et attends environ 30 secondes dehors en exploration libre. Le jeu peut marquer une courte pause lors de la première préparation des shaders. Avec une configuration neuve, le profil **2** est actif. Les missions gardent leur météo par défaut.

## Commandes

Appuie sur **F12** ou **RB/R1 + gauche de la croix directionnelle** pour ouvrir ou fermer le menu. Sur la page **Valoria Noël**, utilise les touches numériques au-dessus des lettres. Les flèches permettent de naviguer, Entrée valide et Retour arrière remonte d’une page.

| Touche | Profil | Chute de neige | Couverture |
| --- | --- | --- | --- |
| 0 | Arrêt | Aucune | Désactivée |
| 1 | Poudreuse | Légère | 100 % |
| 2 | Noël | Soutenue | 125 % |
| 3 | Blizzard | Intense | 150 % |

Le pourcentage règle l’intensité visuelle. Les empreintes et traces modifient l’aspect de la surface. La profondeur de collision et l’adhérence restent inchangées. Les traces et la couverture de la végétation sont expérimentales. Des scintillements restent possibles.

## Dépannage et retrait

- **Menu absent** — Vérifie que `mods/ViceHook.log` mentionne le fichier ASI. Relance complètement le jeu après tout changement de plugin.
- **Neige absente** — Vérifie Dynamic Weather Fix, puis sélectionne le profil 2. Cherche `ground cover built` dans `mods/ValoriaNoelNatif.log`.
- **Empreintes absentes** — Active les traces de pas et règle les traces de pneus au minimum sur le niveau bas. Fais un essai sur une route enneigée en exploration libre.
- **Baisse de performances** — Réduis le nombre de flocons et leur distance d’affichage.
- **Signalement** — Indique les versions du jeu et de ViceHook, le profil et le lieu. Joins si possible une courte vidéo. Copie les lignes utiles du journal avant de relancer le jeu et masque les chemins personnels.

Pour désinstaller le mod, ferme le jeu et retire `ValoriaNoelNatif.asi`. Tu peux aussi retirer les fichiers `.ini`, `.log` et `.season` du même nom. Rétablis tes réglages météo précédents.

[GPL-3.0-or-later](LICENSE) · [Licences tierces](THIRD-PARTY.txt)
