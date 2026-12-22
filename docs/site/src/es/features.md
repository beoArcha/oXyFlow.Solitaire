[English](../features.md) · [Polski](../pl/features.md) · [Deutsch](../de/features.md) · **Español** · [Français](../fr/features.md) · [Italiano](../it/features.md) · [Nederlands](../nl/features.md) · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Funciones

## Juegos

Veintitrés juegos en diez familias, un solo programa, un solo conjunto de teclas:

- **Klondike**: robar 1 o robar 3.
- **Spider**: 1, 2 o 4 palos.
- **Familia FreeCell**: FreeCell, Baker's Game, Eight Off y Seahaven Towers.
- **Pirámide**: relajada o clásica.
- **Familia Yukon**: Yukon, Solitario ruso, Alaska, Moosehide y Australiano.
- **Familia Escorpión**: Escorpión, Avispa y Tres ratones ciegos.
- **Golf**: despejar siete columnas sobre el descarte, un rango más alto o más bajo cada vez.
- **TriPeaks**: despejar tres picos sobre el descarte, un rango más alto o más bajo cada vez.
- **Canfield**: construir cuatro bases desde un rango base; una reserva de 13 cartas llena las columnas vacías.
- **La Belle Lucie**: ordenar dieciocho abanicos boca arriba en orden descendente por palo, con dos repartos nuevos.

El menú de juegos lista los juegos bajo encabezados de familia que se pliegan y despliegan, marca con una estrella
los populares, guarda tus favoritos en su propia lista y encuentra un juego mientras escribes su nombre. Las reglas
de cada juego están en la ventana de ayuda (`i`, "Cómo jugar") y, con más detalle, en la
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (en inglés).

### Opciones de reglas

Diez filas en Ajustes, pestaña Juego cambian las reglas de la próxima partida: Klondike: pasadas del mazo
(Sin límite, 3 o 1) y Klondike: columna vacía (Solo Rey o Cualquier carta), Spider: regla de reparto (Primero llenar
columnas o También con columna vacía), FreeCell: celdas libres (1 a 4, para FreeCell y Baker's Game), Golf: Rey y As,
Golf: sobre un Rey, TriPeaks: Rey y As, Canfield: robo del mazo, Canfield: mover columnas y La Belle Lucie: merci. Una
regla cambiada se muestra en el tablero. La búsqueda de repartos ganables y la comprobación de ganabilidad funcionan
con todas las opciones de reglas; las partidas seleccionadas están valoradas para las reglas predeterminadas.

## Repartos: semillas, repartos ganables y dificultad

Cada reparto tiene una **semilla**. Cópiala con `c` para repetir el reparto o compartirlo.

- **Solo partidas ganables.** Una partida nueva puede esperar a un reparto que el solucionador integrado haya
  demostrado ganable. El solucionador conoce todas las cartas, así que "ganable" significa que el reparto se puede
  ganar, no que sea fácil. Se activa con `w` en el menú de juegos o en Ajustes, pestaña Juego. El menú de juegos marca
  los juegos que no tienen esa búsqueda.
- **¿Es ganable?** Durante una partida, `w` hace dos preguntas al solucionador a la vez y muestra ambas respuestas en
  el tablero: si esta partida se puede ganar (`Partida:`) y si todavía se puede ganar desde donde estás
  (`Desde aquí:`). Cada respuesta es ganable, no ganable o desconocida, con un signo además de un color.
- **Nueva partida con semilla.** Elige primero el juego y después de dónde sale la semilla: escribe una, elige uno de
  los repartos que ya has jugado (el más reciente primero, con el resultado y el tiempo), deja que el juego escoja uno
  de ellos al azar o toma una de las **partidas seleccionadas**.
- **Cinco niveles de dificultad.** Cada juego excepto La Belle Lucie ofrece tres partidas seleccionadas por nivel,
  de muy fácil a muy difícil. Todas están demostradas como ganables. Los niveles salen de mediciones: cuánto trabajo
  necesitó el solucionador, cuán larga es la línea ganadora y si seguir solo las pistas basta para ganar el reparto.

Los repartos ganables, la comprobación de ganabilidad y las partidas seleccionadas funcionan en todos los juegos
excepto en La Belle Lucie.

## Ayuda mientras juegas

- **Panel de guía** (`g`): los datos de la partida, el objetivo, las teclas (marcando las que funcionan ahora) y los
  gestos del ratón. A partir de 130 columnas se coloca junto al tablero, con un botón **Nueva partida** arriba; en
  terminales más estrechas se abre en una ventana.
- **Panel de jugadas posibles** (`v`): las acciones del juego con sus teclas, marcadas cuando funcionan ahora, y el
  motivo cuando no (si el espacio vertical lo permite, o en su ventana). La acción del mazo se llama aquí, en la guía
  y en la línea `Haz:` bajo el tablero, "Pasar mazo".
- **Pistas** (`h`): el juego marca una jugada en el tablero y la nombra. De forma predeterminada las pistas solo usan
  lo que puede ver el jugador; **Conocimiento de pistas** puede permitir el conocimiento completo. **Mejor jugada
  (ocultas)** (`b`) es la jugada ganadora que encuentra el solucionador: mira las cartas ocultas y cuenta como pista.
- **Jugadas rápidas**: `a` envía las cartas bajo el cursor a su mejor destino, `e` hace lo mismo con la carta de
  arriba del descarte desde cualquier punto del tablero, y un doble clic funciona como `a`. Las jugadas rápidas se
  pueden desactivar en Ajustes o en las opciones rápidas (`o`) si prefieres colocar cada carta tú mismo.
- **Tecla descarte (e)**: Automático (el mejor destino, como arriba), Semiautomático (sobre el montón bajo el cursor,
  si acepta la carta) o No. Se ajusta en Ajustes, pestaña Juego, y en las opciones rápidas.
- **Autoterminar**: cuando la victoria es segura, las jugadas restantes se hacen por ti. Se puede desactivar; entonces
  `f` termina la partida en cuanto la victoria es segura.
- **Sin jugadas restantes**: cuando una partida no tiene ninguna jugada válida, una ventana ofrece deshacer, reiniciar
  y una nueva partida. Se puede desactivar en Ajustes, pestaña Juego, y en las opciones rápidas; el tablero dice
  entonces que la partida ya no se puede ganar y nombra esas teclas, y una pista (`h`) abre la ventana.
- **Deshacer y rehacer** (`u`, `r`), con una opción para jugar sin deshacer.
- **Exportar la partida** (`x`): guarda la partida que estás jugando como un archivo que una persona o una IA pueden
  leer, en la carpeta `snapshots` junto a la partida guardada. La línea bajo el tablero indica el nombre del archivo.
  En Ajustes, pestaña Juego, eliges la vista y el formato. La vista Jugador contiene solo lo que puedes ver en la mesa;
  la vista Completa añade las cartas boca abajo, el mazo en orden, la semilla y todas las jugadas. El formato es JSON o
  TOML, con los mismos datos.

## Teclado y ratón

Cada acción funciona con el teclado y con el ratón. Haz clic en una carta para cogerla y en un destino para soltarla,
haz doble clic para una jugada rápida, arrastra una carta a su destino y haz clic derecho para devolverla. Las barras
inferiores y los botones de atajo, como Nueva partida o Cerrar, muestran su tecla, y la pestaña activa de una ventana
nunca parece el botón enfocado. La ventana de ayuda (`?`) lista todas las teclas; también puede quedarse anclada al
lado de la pantalla (`d`). `q` pregunta si quieres salir, en todas las pantallas.

## Ajustes

Ajustes tiene cinco pestañas:

- **Populares** se abre primero y reúne los ajustes que más se cambian: idioma, tema, baja visión, tamaño de cartas,
  estilo de caras, sonido, música y autoterminar.
- **Cartas** contiene todo lo relativo a las cartas: los estilos de caras y reversos, el color de las caras, la baraja
  de cuatro colores, el color de los reversos, el tamaño de cartas, la mesa, el aura y las marcas de destino.
- **Pantalla** contiene todo lo relativo a la ventana: idioma, baja visión, tema, visión del color, tamaño de
  interfaz, menos movimiento, símbolos, profundidad de color, pantalla completa y tamaño de ventana, la fuente oXySol,
  la fuente y su tamaño y la prioridad del proceso.
- **Sonido** contiene el timbre, el sonido general, un interruptor y un nivel para la música y los efectos de juego,
  de victoria y del menú, los géneros musicales, dónde suena la música, si la música baja al ganar y las
  celebraciones de victoria. El timbre cambia cómo suena cada efecto y cada pieza; los géneros eligen qué piezas
  suenan. El botón al final de una fila reproduce una muestra, y otro clic la detiene; `p` hace lo mismo con
  la fila elegida.
- **Juego** contiene las ayudas: los paneles de guía y de jugadas posibles, autoterminar, la jugada rápida, la tecla
  descarte, el diálogo sin jugadas, el conocimiento de pistas, la memoria del mazo, solo repartos ganables, la vista y el formato de la partida exportada, las diez
  [opciones de reglas](#opciones-de-reglas) y el
  borrado del historial y las estadísticas.

Una vista previa junto a la lista muestra un cambio antes de que lo conserves en Populares, Cartas y Pantalla. La
lista permanece en su sitio mientras cambias un valor. Sonido y Juego no tienen vista previa y centran su lista.

## Cartas y mesa

- **Nueve estilos de caras**: Internacional, Francés, Alemán, Italiano, Español, Portugués, Suizo, Húngaro y Ruso, cada uno con
  sus propios signos de palo o emblemas de figuras.
- **Dos estilos de reversos** (Celosía y Ornamento) y el **color de los reversos** del tema, Monokai o Dracula.
- **Color de las caras**: el del propio tema, blanco, marfil, gris claro u oscuro.
- **Color de la mesa**: el del tema, fieltro verde, azul, rojo, gris, marrón o negro. **Textura de la mesa**: lisa, de
  fieltro o rayada.
- **Tamaño de cartas**: haz las cartas más grandes con `]` y más pequeñas con `[`; `0` vuelve al tamaño automático
  que cabe en la ventana. Las columnas largas se juntan para que su última carta siempre se vea entera, y las cartas
  solo se reducen cuando juntarlas no basta.

## Temas y accesibilidad

Siete temas: **Oscuro** y **Claro** para el día a día, **Alto contraste** para la baja visión, **Monokai**,
**Dracula**, **Nord** y **Gruvbox**. Cada uno se muestra aquí en la misma posición.

![El tema Oscuro](../img/es/theme-dark.svg)

![El tema Claro](../img/es/theme-light.svg)

![El tema Alto contraste](../img/es/theme-high-contrast.svg)

![El tema Monokai](../img/es/theme-monokai.svg)

![El tema Dracula](../img/es/theme-dracula.svg)

![El tema Nord](../img/es/theme-nord.svg)

![El tema Gruvbox](../img/es/theme-gruvbox.svg)

- **Baja visión.** Un único interruptor, que se ofrece en el primer arranque y en Ajustes: contraste de texto de al
  menos 7:1 en cualquier tema, las cartas más grandes que quepan, un aura gruesa, rango y palo en negrita, marcas de
  foco y de destino más grandes y, en la consola clásica de Windows, una fuente más grande. Cada parte sigue siendo
  ajustable, y al desactivar el modo se recuperan tus ajustes anteriores.
- **Visión del color.** Los modos para protanopía, deuteranopía, tritanopía y monocromo cambian los colores para que
  las cosas que debes distinguir sigan distinguiéndose. La **baraja de cuatro colores** da a cada palo su propio
  color: picas negras, corazones rojos, diamantes azules y tréboles verdes.
- **El color nunca es la única señal.** Los palos son signos (♠ ♥ ♦ ♣) junto al rango, el elemento enfocado lleva un
  símbolo, las cartas cogidas y los destinos tienen sus propias marcas, los resultados de ganabilidad llevan √, × o ?,
  y dos líneas bajo el tablero dicen con palabras dónde está el cursor (`Ahora:`) y qué puedes hacer allí (`Haz:`). La
  [página de accesibilidad](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) de la
  wiki tiene los detalles.

## Estadísticas

La pantalla de estadísticas muestra los resultados de cada juego (victorias, rachas, mejor tiempo y menos movimientos)
y un historial de cada reparto, el más reciente primero y en tu hora local. Desde el historial puedes volver a jugar
una semilla, copiarla o pedir al solucionador que compruebe si un reparto era ganable.

## Logros

Hay 23 logros que conseguir: la primera partida, la primera victoria, el primer reinicio, la victoria tras reinicio,
diez victorias, ganar cada variante de una familia, empezar cada variante, victorias seguidas y en total, y una victoria
sin pistas ni deshacer. Cuando ganas uno, aparece durante unos segundos un aviso con su icono y su nombre en la parte inferior de la
pantalla, y el más reciente se muestra en la esquina superior derecha del menú principal y del tablero cuando hay sitio. La pantalla Logros del menú principal los lista todos con su condición y la fecha en que se ganó cada uno;
uno todavía no ganado muestra `·` y "Aún no", así que la diferencia no depende del color.

## Consola de Windows

En Windows, la partida que se inicia con doble clic, o con `oxysol -n`, tiene su propia ventana de consola. Se abre a
pantalla completa de forma predeterminada y, en modo ventana, puedes elegir su tamaño en Ajustes: 130 × 40, 195 × 60 o
260 × 80. Una partida iniciada en una consola que ya está abierta deja esa consola como está. En la consola clásica de
Windows, Ctrl+Más, Ctrl+Menos y Ctrl+0 cambian el tamaño de la fuente de la consola; otros terminales hacen zoom con
sus propias teclas.

## Idiomas

El juego está disponible en nueve idiomas: inglés, polaco, alemán, español, francés, italiano, neerlandés, portugués de
Brasil y ucraniano. Elige uno con el selector de banderas de la esquina superior izquierda del menú principal, o en
Ajustes; se aplica al instante. Este sitio web está disponible en los mismos nueve idiomas.

## Lo que aún no es

oXySol es una versión preliminar. Espera encontrar asperezas y cuéntanoslas en el
[gestor de incidencias](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
