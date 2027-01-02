# Cartes, thèmes et son

Tout cela est dans les **Paramètres**. L’onglet **Populaires** réunit ce que les gens changent le plus souvent. Sur les onglets avec
des images, un aperçu montre l’effet de ton choix.

Chaque changement s’applique et s’enregistre aussitôt. La marque `•` se trouve à côté de chaque réglage que tu as modifié. Pour
retrouver sa valeur par défaut, appuie sur <kbd>Backspace</kbd> sur cette ligne ou clique sur la marque. **Réinitialiser les
paramètres**, dans l’onglet **Système**, le fait pour tous. Ta langue, la basse vision, les favoris, les statistiques, les succès et la
partie enregistrée restent.

## Cartes

- **Neuf styles de faces :** International, Français, Allemand, Italien, Espagnol, Portugais, Suisse, Hongrois et Russe, chacun
  avec ses propres signes de couleur ou lettres sur les valets, dames et rois.
- **Cinq styles de dos :** Treillis, Carnaval, Ornement, Bonshommes de neige et Lettres d’amour. La **Couleur des dos** est un choix à part.
- **Couleur des faces :** celle du thème, blanc, ivoire, gris clair ou sombre.
- **Jeu à quatre couleurs :** pique noir, cœur rouge, carreau bleu et trèfle vert.
- **Taille des cartes :** `]` agrandit les cartes, `[` les réduit et `0` laisse le jeu choisir la taille qui tient dans la
  fenêtre.
- **Table :** sa couleur (celle du thème, feutre vert, bleu, rouge, gris, brun ou noir) et sa texture (uni, feutre ou
  ligné).

## Thèmes

Un thème est un ensemble de couleurs pour tout le jeu. Il y en a quinze : Sombre, Clair, Contraste élevé, Monokai, Dracula, Nord,
Gruvbox, Fêtes enneigées, Soir de feux d’artifice, Tokyo Night, Jour de Miami, Rio le jour, Venise la nuit, Roseraie et Boîte de chocolats. Ils sont tous montrés dans les [images](gallery.md#themes).

Tu peux aussi en créer un : mets un fichier nommé `theme.toml` dans le
[dossier du jeu](questions.md#files). Il apparaît alors dans la liste comme **Personnalisé**, si ses
couleurs se lisent facilement.

## La police de cartes {#card-font}

Le jeu n’a pas besoin d’une police spéciale. Si tu veux de plus belles images de cartes, il fournit deux polices :
**oXySol Mono**, une police complète pour un terminal qui n’en a qu’une, et **oXySol Symbols**, seulement les images
de cartes, à mettre derrière une police que tu as déjà.

1. **Installe les polices.** Si tu as installé le jeu, c’est fait. Si tu l’utilises sans installation, ouvre le dossier
   `fonts` à côté du jeu et installe les fichiers `oXySolMono-Regular.ttf` et `oXySolSymbols-Regular.ttf`.
2. **Indique-les à ton terminal.** Dans la console Windows classique, règle **Police oXySol** sur Oui dans les
   Paramètres, Affichage ; elle utilise `oXySol Mono`. Dans tout autre terminal, choisis `oXySol Mono` comme police
   complète, ou garde ta police et mets `oXySol Symbols` derrière elle.
3. **Règle Symboles sur police oXySol** dans les Paramètres, Affichage. Le jeu montre quelques signes de cartes et demande s’ils sont
   corrects. Si tu réponds Non, rien ne change.

## Son et musique

L’onglet **Son** a un interrupteur et un volume pour la musique en jeu, la musique du menu, la musique de victoire et
les effets, ainsi qu’un volume maximal qui les limite tous.

- **Style sonore :** Doux ou Rétro. Il change la façon dont chaque effet et chaque morceau sont joués.
- **Musique :** jazz, pop, électro, calme, fêtes d’hiver et carnaval. Les deux derniers genres appartiennent à une
  [saison](#seasons) et restent coupés tant que tu ne les actives pas.
- **Célébration :** Aléatoire, Roulements de tambour, Fêtes d’hiver, Carnaval ou Fanfares.
- **Fenêtre du lecteur :** écoute chaque morceau en entier, avance ou recule, change sa vitesse et règle l’égaliseur.

Il n’y a pas de son dans la version Linux sans installation, ni quand tu joues sur une connexion distante (SSH).

## Saisons {#seasons}

Une saison habille le jeu pendant quelques semaines : le thème, le dos des cartes, la musique et la célébration changent
ensemble. Chaque saison est coupée tant que tu ne l’actives pas. Quand ses jours commencent, le menu principal te pose
la question. Dans les Paramètres, Saisons, tu peux l’activer et la couper n’importe quel jour, ou la laisser commencer et
finir toute seule. Quand elle s’arrête, tes propres choix reviennent.

- **Fêtes d’hiver**, 7 décembre – 6 janvier : la neige, les chants de Noël et un feu d’artifice à minuit.
- **Carnaval**, 28 janvier – 10 février : les tambours de Rio de Janeiro et les masques de Venise.
