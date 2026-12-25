# Valoria Weather · Noël 0.4.4

**[Télécharger le ZIP Windows x64 pour LARP](https://github.com/Biscuitfr/Valoria-Weather/releases/download/v0.4.4/Valoria-Noel-0.4.4-LARP-Windows-x64.zip)** · [English guide](README.md) · [Crédits](CHANGES.md)

La neige recouvre les rues, la végétation et les véhicules. Les pas et les pneus laissent des traces que les flocons recouvrent progressivement. Appuie sur **F12** ou **RB/R1 + flèche gauche de la croix directionnelle** pour ouvrir le menu.

Cette version utilise uniquement le module météo ASI. Elle retire les guirlandes, les lumières de rue, les bonhommes de neige et le raccourci F7 de Valoria Fêtes.

## Réglages F12

Sur la page **Valoria Noël**, choisis d’abord un profil avec les touches 1 à 3. Le profil 0 coupe la neige et la glisse. Les profils peuvent modifier la quantité de flocons et la couverture générale. Ils conservent la densité au sol et le risque de chute.

### Densité de neige

- **Densité au sol** règle l’épaisseur visuelle de 25 % à 200 % par pas de 25 %. À 100 %, le rendu est celui de la 0.4.3. Les valeurs faibles laissent le terrain transparaître. Les valeurs fortes comblent les zones partiellement couvertes. L’effet est plus visible sur un chemin ou une pente que sur un sol déjà blanc. Le terrain et les collisions gardent leur hauteur physique.
- **Quantité de flocons** règle la chute de neige dans l’air. Une quantité plus importante peut réduire la portée ou les performances.
- Le réglage **Couverture générale** de la page principale agit aussi sur les arbres, les toits et les pentes.

### Glisse et eau

- L’adhérence de ta voiture et celle des voitures des PNJ sont indépendantes. Plus la valeur est basse, plus les véhicules glissent.
- **Glisse à pied** règle l’intensité du dérapage. Cette option est désactivée sur une installation neuve.
- **Risque de glisser** s’applique toutes les cinq secondes de marche ou de course éligible sur une carte enneigée.
- **Risque de chute** s’applique une fois par glissade. Il peut être désactivé ou réglé sur 10 %, 25 %, 50 %, 75 % ou 100 %. La valeur initiale est de 25 %. Le jeu décide si la chute est possible. S’il la refuse, le personnage poursuit sa glissade. Le mod ne force pas les réactions bloquées par une mission ou un autre mod.
- Pour tester, choisis un endroit plat, loin des routes et de l’eau. Active la glisse et passe temporairement le risque de chute à 100 %. Le personnage doit d’abord glisser. Un saut, une chute en cours, la nage ou une entrée dans un intérieur reconnu annulent la tentative.

## Installation et retour en arrière

Utilise le mode histoire avec GTA VI 1.0.2.1, LarpMoreBetter 0.8.1 et un pont ViceHook VISE fonctionnel. Vérifie la présence de bin/ViceHook.dll et désactive les autres mods météo. Ferme le jeu et garde une copie du module précédent et de bin/ValoriaNoelNatif.ini hors du jeu. Si tu as utilisé la 0.4.2 ou la 0.4.3, déplace bin/scripts/ValoriaFetes.luau hors du dossier des scripts.

Copie uniquement **bin/plugins/ValoriaNoelNatif.asi** dans le dossier correspondant de LARP. Laisse weather_fix désactivé. Les préférences précédentes sont relues. Conserve les sources et documents hors des dossiers du jeu.

Pour annuler, ferme le jeu puis remets les fichiers sauvegardés à leurs emplacements respectifs. Le fichier bin/ValoriaNoelNatif.log indique les glissades et les réponses du jeu aux demandes de chute. Au premier chargement, attends environ 30 secondes dehors. La couverture et les traces varient selon les surfaces. Certaines zones abritées peuvent rester enneigées.

Voir CHANGES.md, LICENSE et THIRD-PARTY.txt pour les crédits et licences.
