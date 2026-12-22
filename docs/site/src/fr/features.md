[English](../features.md) · [Polski](../pl/features.md) · [Deutsch](../de/features.md) · [Español](../es/features.md) · **Français** · [Italiano](../it/features.md) · [Nederlands](../nl/features.md) · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Fonctionnalités

## Jeux

Vingt-trois jeux en dix familles, un seul programme, un seul jeu de touches :

- **Klondike** : tirer 1 ou 3 cartes.
- **Spider** : 1, 2 ou 4 couleurs.
- **Famille FreeCell** : FreeCell, Baker's Game, Eight Off et Seahaven Towers.
- **Pyramide** : détente ou classique.
- **Famille Yukon** : Yukon, Solitaire russe, Alaska, Moosehide et Australienne.
- **Famille Scorpion** : Scorpion, Guêpe et Trois souris aveugles.
- **Golf** : vider sept colonnes sur la défausse, un rang plus haut ou plus bas à la fois.
- **TriPeaks** : vider trois pics sur la défausse, un rang plus haut ou plus bas à la fois.
- **Canfield** : monter quatre fondations à partir d’un rang de base ; une réserve de 13 cartes remplit les colonnes vides.
- **La Belle Lucie** : ordonner dix-huit éventails face visible en ordre décroissant à la couleur, avec deux redistributions.

Le menu des jeux range les jeux sous des titres de famille qui se plient et se déplient, met une étoile aux jeux
populaires, garde vos favoris dans leur propre liste et trouve un jeu dès que vous tapez son nom. Les règles de chaque
jeu sont dans la fenêtre d’aide (`i`, « Comment jouer »), et plus en détail dans le
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (en anglais).

### Options de règles

Dix lignes dans les Paramètres, onglet Jouabilité, changent les règles de la partie suivante : Klondike : passages du talon
(Illimité, 3 ou 1) et Klondike : colonne vide (Roi seulement ou Toute carte), la règle de donne de Spider (Colonnes
remplies d’abord, ou Même avec une colonne vide), les cellules libres de FreeCell (1 à 4, pour FreeCell et Baker's
Game), Golf : Roi et As, Golf : sur un Roi, TriPeaks : Roi et As, Canfield : pioche, Canfield : déplacement et
La Belle Lucie : merci. Une règle modifiée est affichée sur le plateau. La recherche de donnes gagnables et la
vérification de la gagnabilité fonctionnent avec chaque option de règle ; les parties sélectionnées sont notées pour
les règles par défaut.

## Donnes : graines, donnes gagnables et difficulté

Chaque donne a une **graine**. Copiez-la avec `c` pour rejouer la donne ou la partager.

- **Donnes gagnables uniquement.** Une nouvelle partie peut attendre une donne que le solveur intégré a prouvée
  gagnable. Le solveur connaît chaque carte : « gagnable » signifie donc que la donne peut être gagnée, pas qu’elle est
  facile. Activez ou désactivez ce choix avec `w` dans le menu des jeux ou dans les paramètres, onglet Jouabilité. Le
  menu des jeux marque chaque jeu qui n’a pas cette recherche.
- **Est-elle gagnable ?** Pendant une partie, `w` pose au solveur deux questions à la fois et affiche les deux réponses
  sur le plateau : si cette donne peut être gagnée (`La donne:`) et si elle peut encore être gagnée d’où vous êtes
  (`D'ici:`). Chaque réponse est gagnable, non gagnable ou inconnue, avec un signe en plus d’une couleur.
- **Nouvelle partie avec graine.** Choisissez d’abord le jeu, puis l’origine de la graine : saisir une graine, choisir
  une des parties déjà jouées (la plus récente d’abord, avec le résultat et le temps), laisser le jeu en tirer une au
  hasard, ou prendre une des **parties sélectionnées**.
- **Cinq niveaux de difficulté.** Tous les jeux sauf La Belle Lucie proposent trois parties sélectionnées par
  niveau, de très facile à très difficile. Toutes sont prouvées gagnables. Les niveaux viennent de mesures : le travail
  que le solveur a dû fournir, la longueur de la ligne gagnante et le fait que suivre seulement les indices suffise à
  gagner la donne.

Les donnes gagnables, la vérification de la gagnabilité et les parties sélectionnées fonctionnent dans tous les jeux
sauf La Belle Lucie.

## Aide pendant la partie

- **Panneau du guide** (`g`) : les informations de la partie, le but du jeu, les touches (en marquant celles qui
  fonctionnent maintenant) et les gestes à la souris. À 130 colonnes ou plus, il se place à côté du plateau, avec un
  bouton **Nouvelle partie** en haut ; sur les terminaux plus étroits, il s’ouvre dans une fenêtre.
- **Panneau des coups possibles** (`v`) : les actions du jeu avec leurs touches, marquées lorsqu’elles fonctionnent
  maintenant, et la raison lorsqu’elles ne fonctionnent pas (si la hauteur le permet, ou dans sa fenêtre). L’action de
  la pioche s’appelle ici **Tirer pioche**, comme dans le guide, et la ligne `Possible:` sous le plateau dit
  **piocher**.
- **Indices** (`h`) : le jeu marque un coup sur le plateau et le nomme. Par défaut les indices n’utilisent que ce que le
  joueur peut voir ; **Connaissance des indices** peut permettre la pleine connaissance. **Meilleur coup (caché)** (`b`)
  est le coup gagnant que trouve le solveur : il regarde les cartes cachées et compte comme un indice.
- **Coups rapides** : `a` envoie les cartes sous le curseur vers leur meilleure cible, `e` fait de même pour la carte
  du dessus de la défausse, depuis n’importe où sur le plateau, et un double-clic agit comme `a`. Les coups rapides
  peuvent être désactivés dans les Paramètres ou dans les options rapides (`o`) si vous préférez placer chaque carte
  vous-même.
- **Touche défausse (e)** : Automatique (la meilleure cible, comme ci-dessus), Semi-auto (sur la pile sous le curseur,
  si elle accepte la carte) ou Non (désactivée). Elle se règle dans les Paramètres, onglet Jouabilité, et dans les
  options rapides.
- **Fin automatique** : dès que la victoire est certaine, les coups restants sont joués pour vous. Elle peut être
  désactivée ; `f` termine alors la partie dès que la victoire est certaine.
- **Plus aucun coup** : lorsqu’une partie n’a aucun coup légal, une boîte propose annuler, relancer et une
  nouvelle partie. Elle peut être désactivée dans les Paramètres, onglet Jouabilité, et dans les options rapides ;
  le plateau dit alors que la partie ne peut plus être gagnée et nomme ces touches, et un indice (`h`) ouvre la boîte.
- **Annuler et rétablir** (`u`, `r`), avec une option pour jouer sans annulation.
- **Exporter la partie** (`x`) : enregistre la partie en cours dans un fichier qu’une personne ou une IA peut lire,
  dans le dossier `snapshots` à côté de la partie enregistrée. La ligne sous le plateau donne le nom du fichier. La vue
  et le format se choisissent dans les paramètres, onglet Jouabilité. La vue Joueur contient seulement ce que vous voyez
  sur la table ; la vue Complète ajoute les cartes face cachée, la pioche dans l’ordre, la graine et tous les coups. Le
  format est JSON ou TOML, avec les mêmes données.

## Clavier et souris

Chaque action fonctionne au clavier et à la souris. Cliquez une carte pour la prendre puis une cible pour la poser,
double-cliquez pour un coup rapide, glissez une carte sur sa cible et faites un clic droit pour la reposer. Les pieds
d’écran et les boutons de raccourci comme Nouvelle partie ou Fermer affichent leur touche, et l’onglet actif d’une
fenêtre ne ressemble jamais au bouton qui a le focus. La fenêtre d’aide (`?`) liste chaque touche ; elle peut aussi
rester ancrée sur le côté de l’écran (`d`). `q` demande si vous voulez quitter, sur chaque écran.

## Paramètres

Les paramètres comportent cinq onglets :

- **Populaires** s’ouvre en premier et rassemble les réglages les plus souvent modifiés : langue, thème, basse vision,
  taille des cartes, style des faces, son, musique et fin automatique.
- **Cartes** regroupe tout ce qui touche aux cartes : style des faces et des dos, couleur des faces, jeu à quatre
  couleurs, couleur des dos, taille des cartes, table, aura et marques de cible.
- **Écran** regroupe tout ce qui touche à la fenêtre : langue, basse vision, thème, vision des couleurs, taille
  d’interface, animations réduites, symboles, profondeur des couleurs, plein écran et taille de fenêtre, police oXySol,
  police et sa taille, et priorité du processus.
- **Son** regroupe le timbre, le son général, un interrupteur et un niveau pour la musique et pour les effets du jeu, de
  victoire et du menu, les genres musicaux, où la musique joue, si elle baisse à la victoire et les célébrations de
  victoire. Le timbre change le son de chaque effet et de chaque morceau ; les genres choisissent quels morceaux jouent.
  Le bouton au bout d’une ligne joue un extrait, et un second clic l’arrête ; `p` fait de même pour la ligne choisie.
- **Jouabilité** regroupe les aides : panneaux du guide et des coups possibles, fin automatique, coup rapide,
  touche défausse, boîte sans coups, connaissance des indices, mémoire de la pioche, donnes gagnables uniquement, la vue et le format de la partie exportée, les dix
  [options de règles](#options-de-règles) et l’effacement de l’historique et des statistiques.

Un aperçu à côté de la liste montre une modification avant que vous la gardiez dans Populaires, Cartes et Écran. La liste reste
en place pendant que vous changez une valeur. Son et Jouabilité n’ont pas d’aperçu et centrent leur liste.

## Cartes et table

- **Neuf styles de faces** : International, Français, Allemand, Italien, Espagnol, Portugais, Suisse, Hongrois et Russe, chacun
  avec ses propres signes de couleur ou emblèmes des figures.
- **Deux styles de dos** (Treillis et Ornement) et la **couleur des dos** du thème, Monokai ou Dracula.
- **Couleur des faces** : celle du thème, blanc, ivoire, gris clair ou sombre.
- **Couleur de la table** : celle du thème, feutre vert, bleu, rouge, gris, brun ou noir. **Texture de la table** : uni,
  feutre ou ligné.
- **Taille des cartes** : agrandissez les cartes avec `]` et réduisez-les avec `[` ; `0` revient à la taille
  automatique qui tient dans la fenêtre. Les colonnes longues se resserrent pour que leur dernière carte reste toujours
  entièrement visible, et les cartes ne rétrécissent que lorsque le resserrement ne suffit pas.

## Thèmes et accessibilité

Sept thèmes : **Sombre** et **Clair** pour le jeu de tous les jours, **Contraste élevé** pour la basse vision,
**Monokai**, **Dracula**, **Nord** et **Gruvbox**. Chacun est montré ici sur la même position.

![Le thème Sombre](../img/fr/theme-dark.svg)

![Le thème Clair](../img/fr/theme-light.svg)

![Le thème Contraste élevé](../img/fr/theme-high-contrast.svg)

![Le thème Monokai](../img/fr/theme-monokai.svg)

![Le thème Dracula](../img/fr/theme-dracula.svg)

![Le thème Nord](../img/fr/theme-nord.svg)

![Le thème Gruvbox](../img/fr/theme-gruvbox.svg)

- **Basse vision.** Un seul interrupteur, proposé au premier démarrage et dans les paramètres : contraste du texte d’au
  moins 7:1 dans tous les thèmes, les plus grandes cartes qui tiennent, une aura épaisse, un rang et une couleur en
  gras, des marques de focus et de cible plus grandes et, dans la console Windows classique, une police plus grande.
  Chaque élément reste réglable, et désactiver le mode rétablit vos réglages précédents.
- **Vision des couleurs.** Des modes pour la protanopie, la deutéranopie, la tritanopie et le monochrome modifient les
  couleurs pour que ce que vous devez distinguer reste distinct. Le **jeu à quatre couleurs** donne une couleur à
  chaque couleur de carte : piques noirs, cœurs rouges, carreaux bleus et trèfles verts.
- **La couleur n’est jamais le seul signal.** Les couleurs sont des signes (♠ ♥ ♦ ♣) à côté du rang, l’élément en focus
  porte un symbole, les cartes prises et les cibles ont leurs propres marques, les résultats de gagnabilité portent √,
  × ou ?, et deux lignes sous le plateau indiquent en toutes lettres où se trouve le curseur (`Actuel:`) et ce que vous
  pouvez y faire (`Possible:`). La
  [page sur l’accessibilité](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) du
  wiki donne les détails.

## Statistiques

L’écran Statistiques montre les résultats de chaque jeu (victoires, séries, meilleur temps et moins de coups) et
l’historique de chaque donne, la plus récente d’abord et à votre heure locale. Depuis l’historique, vous pouvez rejouer
une graine, la copier ou demander au solveur de vérifier si une donne était gagnable.

## Succès

Il y a 23 succès à obtenir : la première partie, la première victoire, le premier redémarrage, la victoire après reprise,
dix victoires, une victoire dans chaque variante d’une famille, chaque variante commencée, des victoires d’affilée et au
total, et une victoire sans indices ni annulation. Quand vous en obtenez un, une notification avec son icône et son nom apparaît quelques secondes en bas de l’écran, et le plus récent s’affiche dans le coin supérieur droit du menu principal et du plateau s’il y a la place.
L’écran Succès du menu principal les liste tous avec leur condition et la date où chacun a été obtenu ; un succès pas
encore obtenu affiche `·` et « Pas encore », pour que la différence ne dépende pas de la couleur.

## Console Windows

Sous Windows, une partie lancée par un double-clic, ou avec `oxysol -n`, possède sa propre fenêtre de console. Elle
s’ouvre en plein écran par défaut, et en mode fenêtré vous pouvez choisir sa taille dans les paramètres : Petite
(130x40), Moyenne (195x60) ou Grande (260x80). Une partie lancée dans une console déjà ouverte laisse cette console
telle quelle. Dans la console Windows classique, Ctrl+Plus, Ctrl+Moins et Ctrl+0 changent la taille de la police de la
console ; les autres terminaux zooment avec leurs propres touches.

## Langues

Le jeu est disponible en neuf langues : anglais, polonais, allemand, espagnol, français, italien, néerlandais, portugais
du Brésil et ukrainien. Choisissez-en une avec le sélecteur de drapeaux en haut à gauche du menu principal, ou dans les
paramètres ; elle s’applique tout de suite. Ce site est disponible dans les mêmes neuf langues.

## Ce qui n’est pas encore là

oXySol est une préversion. Attendez-vous à des aspérités, et signalez-les-nous dans le
[suivi des tickets](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
