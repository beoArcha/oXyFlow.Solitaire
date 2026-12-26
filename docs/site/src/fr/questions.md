# Questions

## Installation, mise à jour et suppression

### Comment installer, mettre à jour ou supprimer le jeu ?

La [page de téléchargement](install.md) donne les étapes pour Windows, Mac et Linux.

### Windows ou macOS m’affiche un avertissement sur le fichier. Est-ce sans danger ?

L’avertissement apparaît parce que le fichier n’est pas signé : un certificat coûte de l’argent et le jeu est gratuit. Pour vérifier que ton fichier est celui que nous avons publié, compare-le avec la liste des sommes de contrôle sur la [page de téléchargement](install.md#good-to-know). Tout le
[code source](https://github.com/beoArcha/oXyFlow.Solitaire) est public.

### Pourquoi n’y a-t-il pas de son sous Linux ?

La version sans installation n’en a pas. Installe plutôt le paquet `.deb` ou `.rpm`. Il n’y a pas de son non plus sur une connexion
distante (SSH).

### Le jeu a-t-il besoin d’Internet ?

Non. Il ne se connecte à rien, et il n’y a ni publicité ni compte.

## La fenêtre

### Il affiche « Terminal trop petit »

Le jeu demande 100 colonnes et 30 lignes. Agrandis la fenêtre, ou réduis le texte avec <kbd>Ctrl</kbd>+<kbd>-</kbd> (sur
un Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Je vois des carrés ou des points d’interrogation à la place des signes de cartes

Ta police ne connaît pas ces signes. Dans les Paramètres, Affichage, règle **Symboles** sur **ASCII**, ou lance le jeu avec `oxysol --ascii`. Il utilise alors
seulement des lettres et des signes simples.

### Les couleurs sont incorrectes

Dans les Paramètres, Affichage, règle **Profondeur des couleurs** sur 256 ou 16 couleurs. Le jeu fonctionne aussi avec 16 couleurs. Nous n’avons
pas testé le jeu dans un terminal sans couleur.

### Comment changer la langue ?

Clique sur le drapeau en haut à gauche du menu principal, ou utilise les Paramètres. La langue change tout de suite.

## Donnes {#deals}

### Comment rejouer la même donne ou l’envoyer à un ami ?

Chaque donne a un numéro, la **graine**. Appuie sur `c` pendant une partie pour la copier. Ton ami choisit **Nouvelle partie avec graine** dans le
menu principal, prend le même jeu et tape le numéro. Les cartes sont alors les mêmes sur chaque ordinateur. Si tu as changé les
règles dans les Paramètres, ton ami doit les changer de la même façon.

Pour rejouer une de tes anciennes donnes, choisis **Nouvelle partie avec graine**, puis **Graines jouées**, ou retrouve-la dans les Statistiques.

### Que veut dire « gagnable » ?

Le jeu a trouvé une façon de gagner la donne, coup par coup. Il connaît chaque carte, même celles qui sont face cachée ; une donne gagnable peut
donc rester difficile pour un joueur qui ne les voit pas.

### Comment n’avoir que des donnes gagnables ?

Appuie sur `w` dans la liste des jeux, ou active **Donnes gagnables uniquement** dans les Paramètres, Règles. Pendant une partie, `w` dit si cette
donne peut être gagnée, et si tu peux encore gagner depuis ta position.

### Pourquoi écrit-il parfois « indécis » ?

Certaines donnes sont trop difficiles à vérifier en un temps raisonnable. « Indécis » signifie que personne ne le sait, pas que la donne est perdue. La
Belle Lucie n’a aucun contrôle de ce genre.

### Les indices trichent-ils ?

Non, sauf si tu le demandes. Un indice (`h`) ne connaît que ce que tu vois. **Les indices utilisent** dans les Paramètres, Jouabilité, lui permet de connaître
chaque carte, ou seulement les règles. La touche `b` montre un coup gagnant et regarde toujours les cartes face cachée.

## Mes données

### Où sont mes parties et mes réglages ? {#files}

Dans un seul dossier sur ton ordinateur :

- **Windows :** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac :** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux :** `~/.local/share/oxysol`
- **Sans installation, sur chaque système :** le dossier `data` à côté du jeu

### Comment déplacer mes parties vers un autre ordinateur ?

Ferme le jeu sur les deux ordinateurs, puis copie le dossier entier.

### Comment effacer mes statistiques ?

Choisis **Effacer l'historique et les stats** dans les Paramètres, Système. Une partie non terminée est conservée.
