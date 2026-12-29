# Spanish Glossary (es-ES)

Spanish texts in oXySol must use this glossary for consistency.

| English | Spanish | Notes |
|---|---|---|
| deal (A), one arrangement | partida | Una partida con una semilla; `Ganable` significa que se puede ganar |
| deal (B), to deal | repartir / reparto | Repartir cartas, también una fila nueva en Spider |
| winnable | ganable | Demostrada ganable; estadísticas: `Ganable` |
| solitaire (a game) | solitario | Nombre habitual del género en español; `El solitario de oficina definitivo para el terminal` |
| foundation | base | Pila de destino del as al rey por palo (Plural: bases) |
| tableau / column | columna | Pila de juego en el tapete (Plural: columnas) |
| stock | mazo | Pila o montón para robar cartas |
| turn the stock | pasar | Gira el mazo (`{key}: pasar mazo`, `Pasar mazo`); el locale aún usa `voltear` y `dar vuelta` en `rules.toml`: `canfield.moves_5`, `yukon.layout_6` |
| waste | descarte | Montón de cartas descubiertas robadas del mazo |
| free cell | celda libre | Espacio temporal en FreeCell (Plural: celdas libres) |
| reserve | reserva | Lugares de reserva en Tres ratones ciegos (nombre: `Reserva {number}`, corto: `R{number}`) |
| run | secuencia | Secuencia ordenada de cartas |
| run size | secuencia | Número de cartas movidas juntas (Barra de acciones: `+/-: secuencia`) |
| pile (generic) | montón | Cualquier montón del tablero; el locale aún usa `pila` en `rules.toml`: `control.select` |
| goal | objetivo | Título de la guía y de las reglas |
| target | destino | Lugar al que puede ir una carta cogida |
| restart (a game) | reiniciar | Reiniciar la partida (Encabezado: `Reinic.: {count}`, Botón: `Reiniciar`) |
| win without a restart | sin reinicio | Columna de estadísticas: `Sin reinicio` |
| no undo | sin deshacer / sin desh. | Encabezado abreviado: `Sin desh.`; estadísticas: `sin deshacer` |
| undo / redo | deshacer / rehacer | Deshacer o rehacer jugadas |
| win rate | % ganadas | Columna de estadísticas |
| best time | mejor tiempo | Columna de estadísticas: `Récord` |
| fewest moves | Menos mov. | Columna de estadísticas abreviada para caber en 100 columnas |
| unknown (solvable?) | desconocido | Formas: `desconocido` / `desconocida`; el locale aún usa `sin decidir` en `board.toml`: `status.winnable_deal_unknown`, `status.winnable_here_unknown`, e `incierta` en `stats.toml`: `legend.unknown`, `winnable.unknown` |
| not checked | sin comprobar | No comprobada en la leyenda de estadísticas: `sin comprobar` |
| Page Up / Page Down | RePág / AvPág | Teclas: `RePág` / `AvPág`; acciones: `Página arriba` / `Página abajo` |
| Enter / Esc | Enter / Esc | Nombres de tecla sin traducir, como en la tabla de teclas y en Ajustes |
| rejected move | Jugada inválida: … | Prefijo de todos los `board.error.*`; mantén el mensaje corto para la fila `Ahora:` |
| hints and help | pistas y ayuda | Grupo en Ajustes |
| hint | pista | Recomendación de jugada |
| help | ayuda | Ventana de teclas y reglas; la pista es una recomendación de jugada |
| Settings (the screen) | Ajustes | Pantalla de ajustes |
| target marks | marcas de destino | Indicadores de destinos válidos |
| quick options | opciones rápidas | Panel de opciones durante el juego |
| face-up / face-down | boca arriba / boca abajo | Estado de las cartas; descubierta / boca abajo |
| pick up / drop / put back | coger / soltar / devolver | Acciones de movimiento de cartas |
| move (noun) | movimiento | Un movimiento de carta (plural: movimientos); el locale aún usa `jugada` en `board.toml`: `no_moves.title` |
| draw | robar | Roba una carta del mazo (`Roba una carta del mazo.`, `Robar del mazo`) |
| seed | semilla | Valor numérico aleatorio para repartir la partida |
| quick move | jugada rápida | Envío directo al mejor destino |
| suit | palo | Uno de los cuatro palos (tréboles, diamantes, corazones, picas); figuras: jota, reina, rey; as |
| rank | rango | El valor de una carta: `uno mayor o uno menor`; el locale aún usa `valor` en `rules.toml`: `spider.moves_1`, `pyramid.layout_3` |
| color (red or black) | color | `alternando colores`, por ejemplo `un 6 rojo sobre un 7 negro`, es alternar colores, no palos |
| Spider | Spider | Sin cambios |
| Pyramid | Pirámide | Con tilde en la a |
| Scorpion | Escorpión | Nombre español del animal y del juego |
| Wasp | Avispa | Nombre español de la avispa |
| Three Blind Mice | Tres ratones ciegos | Traducido, como en otros idiomas |
| Russian Solitaire | Solitario ruso | Nombre habitual en español (variante de Yukon) |
| Australian | Australiano | Adjetivo solo, como en otros idiomas; en las reglas: `El solitario australiano` |
| Klondike | Klondike | Sin cambios |
| FreeCell | FreeCell | Sin cambios |
| Baker's Game | Baker's Game | Sin cambios, como en otros idiomas |
| Eight Off | Eight Off | Sin cambios, como en otros idiomas |
| Seahaven Towers | Seahaven Towers | Sin cambios, como en otros idiomas |
| Yukon | Yukon | Sin cambios |
| Alaska | Alaska | Misma grafía en español |
| Moosehide | Moosehide | Sin cambios |
| Golf | Golf | Sin cambios |
| TriPeaks | TriPeaks | Sin cambios |
| Draw 1 / Draw 3 | 1 carta / 3 cartas | Modo de robo en Klondike |
| Relaxed / Classic | relajada / clásica | Variantes de Pirámide |
| tab (UI) | pestaña | Pestaña de la interfaz (Tecla: Tab) |
| dock (help window) | anclar | Anclar la ventana de ayuda a un lado |
| achievement | logro | Pantalla: `Logros` |
| statistics | estadísticas | — |
| streak | racha | Una racha de victorias es `victorias seguidas` en prosa; estadísticas: `Racha` |
| assisted | asistida | Etiqueta de asistencia en estadísticas; columna: `Asist.` |
| low vision | baja visión | Modo de accesibilidad; fila: `Baja visión` |
| guide (panel) | guía | Panel lateral con pistas para la carta enfocada y las teclas (título: `Guía`, ajuste: `Panel de guía`) |
