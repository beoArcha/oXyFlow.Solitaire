# Questions

## Installation, mise à jour et suppression

### Comment installer, mettre à jour ou supprimer le jeu ?

La [page de téléchargement](install.md) donne les étapes pour Windows, Mac et Linux.

### Windows ou macOS m’affiche un avertissement sur le fichier. Est-ce sans danger ?

L’avertissement apparaît parce que le fichier n’est pas signé : un certificat coûte de l’argent et le jeu est gratuit. Pour vérifier que votre fichier est celui que nous avons publié, comparez-le avec la liste des sommes de contrôle sur la [page de téléchargement](install.md#good-to-know). Tout le
[code source](https://github.com/beoArcha/oXyFlow.Solitaire) est public.

### Pourquoi n’y a-t-il pas de son sous Linux ?

La version sans installation n’en a pas. Installez plutôt le paquet `.deb` ou `.rpm`. Il n’y a pas de son non plus sur une connexion
distante (SSH).

### Le jeu a-t-il besoin d’Internet ?

Non. Il ne se connecte à rien, et il n’y a ni publicité ni compte.

## La fenêtre

### Il affiche « Terminal trop petit »

Le jeu demande 100 colonnes et 30 lignes. Agrandissez la fenêtre, ou réduisez le texte avec <kbd>Ctrl</kbd>+<kbd>-</kbd> (sur
un Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Je vois des carrés ou des points d’interrogation à la place des signes de cartes

Votre police ne connaît pas ces signes. Dans les Paramètres, Écran, réglez **Symboles** sur **ASCII**, ou lancez le jeu avec `oxysol --ascii`. Il utilise alors
seulement des lettres et des signes simples.

### Les couleurs sont incorrectes

Dans les Paramètres, Écran, réglez **Profondeur des couleurs** sur 256 ou 16 couleurs. Le jeu fonctionne aussi avec 16 couleurs. Nous n’avons
pas testé le jeu dans un terminal sans couleur.

### Comment changer la langue ?

Cliquez sur le drapeau en haut à gauche du menu principal, ou utilisez les Paramètres. La langue change tout de suite.

## Donnes {#deals}

### Comment rejouer la même donne ou l’envoyer à un ami ?

Chaque donne a un numéro, la **graine**. Appuyez sur `c` pendant une partie pour la copier. Votre ami choisit **Nouvelle partie avec graine** dans le
menu principal, prend le même jeu et tape le numéro. Les cartes sont alors les mêmes sur chaque ordinateur. Si vous avez changé les
règles dans les Paramètres, votre ami doit les changer de la même façon.

Pour rejouer une de vos anciennes donnes, choisissez **Nouvelle partie avec graine**, puis **Graines jouées**, ou retrouvez-la dans les Statistiques.

### Que veut dire « gagnable » ?

Le jeu a trouvé une façon de gagner la donne, coup par coup. Il connaît chaque carte, même celles qui sont face cachée ; une donne gagnable peut
donc rester difficile pour un joueur qui ne les voit pas.

### Comment n’avoir que des donnes gagnables ?

Appuyez sur `w` dans la liste des jeux, ou activez **Donnes gagnables uniquement** dans les Paramètres, Jouabilité. Pendant une partie, `w` dit si cette
donne peut être gagnée, et si vous pouvez encore gagner depuis votre position.

### Pourquoi écrit-il parfois « indécis » ?

Certaines donnes sont trop difficiles à vérifier en un temps raisonnable. « Indécis » signifie que personne ne le sait, pas que la donne est perdue. La
Belle Lucie n’a aucun contrôle de ce genre.

### Les indices trichent-ils ?

Non, sauf si vous le demandez. Un indice (`h`) ne connaît que ce que vous voyez. **Connaissance des indices** dans les Paramètres, Jouabilité, lui permet de connaître
chaque carte, ou seulement les règles. La touche `b` montre un coup gagnant et regarde toujours les cartes face cachée.

## Mes données

### Où sont mes parties et mes réglages ? {#files}

Dans un seul dossier sur votre ordinateur :

- **Windows :** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac :** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux :** `~/.local/share/oxysol`
- **Sans installation, sur chaque système :** le dossier `data` à côté du jeu

### Comment déplacer mes parties vers un autre ordinateur ?

Fermez le jeu sur les deux ordinateurs, puis copiez le dossier entier.

### Comment effacer mes statistiques ?

Choisissez **Effacer l’historique et les stats** dans les Paramètres, Jouabilité. Une partie non terminée est conservée.
