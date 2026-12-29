# French Glossary (fr-FR)

French texts in oXySol must use this glossary for consistency.

| English | French | Notes |
|---|---|---|
| deal (A), one arrangement | donne | Une donne avec une graine ; `Gagnable` signifie qu'elle peut être gagnée |
| deal (B), to deal | distribuer / distribution | Distribuer des cartes, aussi une nouvelle rangée au Spider |
| winnable | gagnable | Gagnable de façon prouvée ; statistiques : `Gagnable` |
| solitaire (a game) | solitaire | Nom habituel du genre en français ; `Le solitaire de bureau ultime pour le terminal` ; la locale utilise encore `patience` dans `rules.toml` : `yukon.layout_6` |
| foundation | fondation | Pile d'arrivée de l'as au roi (Pluriel : fondations) |
| tableau / column | colonne | Pile de jeu / colonne (Pluriel : colonnes) |
| stock | pioche | Réserve de cartes à piocher |
| turn the stock | piocher | Piocher une carte depuis la pioche (`{key} : piocher`, `Piocher`) ; la locale utilise encore `retourner` dans `rules.toml` : `canfield.moves_5`, `golf.layout_2`, `yukon.layout_6`, et `board.toml` : `moves.reason.no_stock` |
| waste | défausse | Cartes piochées dans la pioche |
| free cell | cellule libre | Emplacement temporaire dans FreeCell (Pluriel : cellules libres) |
| reserve | réserve | Places de réserve dans Trois souris aveugles (nom du plateau : `Réserve {number}`, abrégé : `R{number}`) |
| run | suite | Suite ordonnée de cartes |
| run size | taille suite | Nombre de cartes déplacées ensemble (Barre d'actions : `+/-: taille suite`) |
| pile (generic) | pile | Toute pile du plateau (`Cette pile la refuse`) |
| restart (a game) | recommencer | Recommencer la partie (En-tête : `Repris : N`, Bouton : `Recommencer`) |
| win without a restart | sans reprise | Colonne de statistiques : `Sans reprise` |
| no undo | sans annul. | Abrégé dans l'en-tête et les statistiques : `Sans annul.` |
| win rate | Victoires % | Colonne de statistiques |
| best time | meilleur temps | Colonne de statistiques : `Record` |
| fewest moves | Min. coups | Colonne de statistiques |
| unknown (solvable?) | inconnu | Solvabilité non décidée : `{sign} inconnu`, légende `inconnu` ; la locale utilise encore `indécis` dans `board.toml` : `status.winnable_deal_unknown`, `status.winnable_here_unknown` |
| not checked | non vérifié | Solvabilité non vérifiée (légende des statistiques : `non vérifié`) |
| Page Up / Page Down | PgUp/PgDn | Touches : `PgUp` / `PgDn` ; actions : `Page précédente` / `Page suivante` |
| Enter / Esc | Enter / Esc | Noms de touche sans traduction, comme dans la table des touches et dans Paramètres |
| rejected move | Coup illégal : … | Préfixe de chaque `board.error.*` ; garder le message court pour la ligne `Actuel : {text}` |
| hints and help | indices et aide | Groupe dans Paramètres |
| goal | objectif | Titre du guide et des règles |
| target | cible | Emplacement où peut aller une carte prise |
| help | aide | Fenêtre des touches et des règles ; l'indice est une recommandation de coup |
| Settings (the screen) | Paramètres | Écran des paramètres |
| target marks | marques de cible | Indicateurs d'emplacements valides |
| quick options | options rapides | Panneau d'options en jeu |
| face-up / face-down | face visible / face cachée | État des cartes ; retourner = rendre visible |
| pick up / drop / put back | prendre / poser / reposer | Actions de déplacement des cartes |
| undo / redo | annuler / rétablir | Annuler ou rétablir des coups |
| move (noun) | coup | Un déplacement de carte (pluriel : coups ; en-tête : `Coups : {moves}`) ; la locale utilise encore `déplacement` dans `settings.toml` : `row.canfield_partial_move` |
| draw | piocher | Piocher une carte depuis la pioche : `Pioche une carte.` ; nom : `tirage` (`Tirage 1 carte`) |
| seed | graine | Valeur aléatoire pour la donne (seed) |
| hint | indice | Recommandation de coup |
| quick move | coup rapide | Envoi direct vers la meilleure destination |
| suit | couleur | Une des quatre couleurs (pique, cœur, carreau, trèfle) ; figures : valet, dame, roi ; as (`{rank} de {suit}`) ; la locale utilise encore `enseigne` dans `rules.toml` : `yukon.layout_3`, `yukon.layout_4`, `yukon.layout_5`, `yukon.layout_6`, et `settings.toml` : `desc.card_face`, `desc.color_vision`, `desc.glyphs` |
| rank | rang | Valeur d'une carte : `d'un rang plus haut ou plus bas` ; la locale utilise encore `valeur` dans `rules.toml` : `spider.moves_1`, `pyramid.layout_3` |
| color (red or black) | couleur | Rouge ou noir : `en alternant les couleurs`, par exemple `un 6 rouge sur un 7 noir` ; même mot que pour `suit` |
| Spider | Spider | Inchangé |
| Pyramid | Pyramide | Avec un -e en français |
| Scorpion | Scorpion | Inchangé |
| Wasp | Guêpe | Nom français de la guêpe et du jeu |
| Three Blind Mice | Trois souris aveugles | Traduit, comme dans les autres langues |
| Russian Solitaire | Solitaire russe | Nom de la variante (`variant.yukon_russian`) ; dans les règles : `Le solitaire russe` (`rules.toml` : `yukon.layout_3`) |
| Australian | Australienne | Adjectif seul, comme dans les autres langues ; dans les règles : `La patience australienne` (`rules.toml` : `yukon.layout_6`) |
| Klondike | Klondike | Inchangé |
| FreeCell | FreeCell | Inchangé |
| Baker's Game | Baker's Game | Inchangé |
| Eight Off | Eight Off | Inchangé |
| Seahaven Towers | Seahaven Towers | Inchangé |
| Yukon | Yukon | Inchangé |
| Alaska | Alaska | Même orthographe en français |
| Moosehide | Moosehide | Inchangé |
| Golf | Golf | Inchangé |
| TriPeaks | TriPeaks | Inchangé |
| Draw 1 / Draw 3 | 1 carte / 3 cartes | Mode de tirage dans Klondike |
| Relaxed / Classic | détente / classique | Variantes de Pyramide |
| tab (UI) | onglet | Onglet d'interface (Touche clavier : Tab) |
| dock (help window) | ancrer | Ancrer l'aide sur le côté ; `Focus sur l'aide` pour la fenêtre ancrée |
| achievement | succès | Écran : `Succès` |
| statistics | statistiques | Écran : `Statistiques` |
| streak | série | Colonne de statistiques : `Série` (`Meilleure série`) ; en prose : `victoires de suite` |
| assisted | assistée | Étiquette d'assistance des statistiques : `assistée` ; la locale utilise encore `Aide` dans `stats.toml` : `summary.assisted` |
| low vision | basse vision | Mode d'accessibilité : `Basse vision` (menu et réglage) |
| guide (panel) | guide | Panneau latéral avec des indices sur la carte ciblée et les touches (titre : `Guide`, réglage : `Panneau du guide`) |
