# Accessibilité

Chaque action fonctionne au clavier, et presque toutes aussi à la souris ; la couleur n’est jamais le seul signe de quoi que ce soit. Cette page dit ce qui aide, où le trouver, et ce que le jeu ne sait pas faire.

## Basse vision

**Basse vision** est un seul interrupteur. Le jeu le propose au premier démarrage, et on le trouve toujours dans les Paramètres, onglets Populaires et Affichage. Il règle :

- le thème **Contraste élevé**, avec un contraste d’au moins 7:1 pour tout le texte, dans n’importe quel thème choisi plus tard,
- les plus grandes cartes qui tiennent dans la fenêtre, avec les rangs et les couleurs en gras,
- une lueur épaisse et des marques plus grandes pour la carte choisie et ses cibles,
- un texte plus grand, dans la console Windows classique. Dans les autres terminaux, utilisez leur propre zoom, généralement <kbd>Ctrl</kbd>+<kbd>+</kbd> (sur un Mac <kbd>Command</kbd>+<kbd>+</kbd>).

Vous pouvez encore changer chacun de ces réglages. Quand vous désactivez l’interrupteur, vos réglages précédents reviennent.

## Vision des couleurs

- **Vision des couleurs** dans les Paramètres, onglet Affichage, a des modes pour la protanopie, la deutéranopie, la tritanopie et le monochrome. Ils remplacent les couleurs qui portent un sens par des couleurs qui restent bien distinctes.
- Le **Jeu à quatre couleurs** donne une teinte propre à chaque couleur de carte.

## Signes et mots à côté des couleurs

- Les couleurs sont des signes (♠ ♥ ♦ ♣) à côté du rang.
- L’élément choisi porte une marque (`►`), de même que les cartes prises et les places où elles peuvent aller.
- La réponse à « Gagnable ? » a aussi un signe : `√` gagnable, `×` non gagnable, `?` inconnu.
- Deux lignes sous le plateau disent en mots ce qui se passe. `Actuel :` nomme la carte sous le curseur, par exemple `Actuel : Colonne 1 : quatre de carreau`. `Action :` énumère les touches qui agissent à cet instant.

## Clavier et souris

- `?` ou <kbd>F1</kbd> ouvre la liste de toutes les touches. Elles sont aussi sur la page [Commandes](controls.md).
- `v` énumère chaque action, dit lesquelles fonctionnent maintenant et pourquoi les autres non.
- À la souris, cliquez sur une carte puis sa cible, ou glissez-la. Un double-clic l’envoie à la meilleure place.
- Rien ne demande de vitesse. L’horloge ne fait que compter, et `u` annule un coup.

## Moins d’animations

**Animations réduites** dans les Paramètres, onglet Affichage, arrête les animations. **Fin automatique** joue quand même un par un les derniers coups d’une partie gagnée. N’importe quelle touche l’arrête, et vous pouvez la désactiver dans les Paramètres, onglet Jouabilité.

## Ce qu’il ne sait pas faire

- **Lecteurs d’écran :** nous n’avons pas testé le jeu avec l’un d’eux, donc nous ne pouvons pas promettre qu’il fonctionne. Les lignes `Actuel :` et `Action :` sont du texte simple, mais le plateau est une image faite de caractères.
- **Synthèse vocale et braille :** le jeu n’a rien de prévu pour cela.
- **Vos propres touches :** les touches ne peuvent pas être changées.
- **Une petite fenêtre :** le jeu demande 100 colonnes et 30 lignes. Un texte très grand peut ne pas laisser cette place. Dans une fenêtre plus petite, appuyez sur `q` pour quitter.
- **N’importe quel niveau sonore à la souris :** le curseur avance par pas de 5 %. Pour un niveau intermédiaire, tapez le nombre dans les Paramètres, onglet Son.
- **Le contraste complet en 16 couleurs :** sur les cartes claires, seules les couleurs de cartes noires ont un contraste complet, même en Basse vision. Les autres sont les moins lisibles avec la couleur des faces Gris clair. Le jeu vérifie les couleurs RVB de votre propre thème, pas les 16 couleurs nommées.

Si quelque chose vous empêche de jouer, veuillez [nous le signaler](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
