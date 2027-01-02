# Cartas, temas y sonido

Todo lo de esta página está en **Ajustes**. La pestaña **Populares** reúne lo que la gente cambia más a menudo. En las
pestañas con imágenes, una vista previa muestra cómo queda lo que eliges.

Cada cambio vale al momento y se guarda al momento. La marca `•` aparece junto a cada ajuste que has cambiado. Para recuperar su valor
predeterminado, pulsa <kbd>Backspace</kbd> en esa fila o haz clic en la marca. **Restablecer todos los ajustes**, en la pestaña **Sistema**,
lo hace con todos. Se conservan el idioma, la baja visión, los favoritos, las estadísticas, los logros y la partida guardada.

## Cartas

- **Nueve estilos de caras:** Internacional, Francés, Alemán, Italiano, Español, Portugués, Suizo, Húngaro y Ruso, cada
  uno con sus propios signos de palo o letras en las jotas, reinas y reyes.
- **Cinco estilos de reversos:** Celosía, Carnaval, Ornamento, Muñecos de nieve y Cartas de amor. El **Color de los reversos** es una elección aparte.
- **Color de las caras:** el color del tema, blanco, marfil, gris claro u oscuro.
- **Baraja de cuatro colores:** picas negras, corazones rojos, diamantes azules y tréboles verdes.
- **Tamaño de cartas:** `]` hace las cartas más grandes, `[` las hace más pequeñas y `0` deja que el juego elija el tamaño que quepa en la
  ventana.
- **Mesa:** su color (el del tema, fieltro verde, azul, rojo, gris, marrón o negro) y su textura (lisa, fieltro o rayada).

## Temas

Un tema es un conjunto de colores para todo el juego. Hay quince: Oscuro, Claro, Alto contraste, Monokai, Dracula, Nord,
Gruvbox, Fiestas nevadas, Noche de fuegos artificiales, Tokyo Night, Día de Miami, Río de día, Venecia de noche, Jardín de rosas y Caja de bombones. Puedes verlos todos en las [imágenes](gallery.md#themes).

También puedes crear el tuyo: pon un archivo llamado `theme.toml` en la
[carpeta del juego](questions.md#files). Después aparece en la lista como **Personalizado**, si sus
colores son fáciles de leer.

## La fuente de las cartas {#card-font}

El juego no necesita ninguna fuente especial. Si quieres imágenes de cartas más finas, trae dos fuentes: **oXySol Mono**,
una fuente completa para un terminal que solo tiene una fuente, y **oXySol Symbols**, solo las imágenes de las cartas,
para poner detrás de una fuente que ya tengas.

1. **Instala las fuentes.** Si instalaste el juego, esto ya está hecho. Si lo usas sin instalar, abre la carpeta `fonts`
   junto al juego e instala los archivos `oXySolMono-Regular.ttf` y `oXySolSymbols-Regular.ttf`.
2. **Deja que tu terminal las use.** En la consola clásica de Windows, pon **Fuente oXySol** en Sí en Ajustes, Aspecto;
   usa `oXySol Mono`. En cualquier otro terminal, elige `oXySol Mono` como fuente completa o conserva tu fuente y pon
   `oXySol Symbols` detrás de ella.
3. **Pon Símbolos en fuente oXySol** en Ajustes, Aspecto. El juego muestra unos signos de cartas y pregunta si se ven bien. Si
   respondes No, no cambia nada.

## Sonido y música

La pestaña **Sonido** tiene un interruptor y un volumen para la música del juego, la música del menú, la música de victoria
y los efectos, además de un volumen máximo que los limita a todos.

- **Estilo de sonido:** Suave o Retro. Cambia cómo se reproduce cada sonido y cada pieza de música.
- **Música:** jazz, pop, electro, calma, fiestas de invierno y carnaval. Los dos últimos pertenecen a una
  [temporada](#seasons) y están apagados hasta que los enciendas.
- **Celebración:** un redoble de tambor, trompetas, fiestas de invierno, carnaval o una elección aleatoria.
- **Ventana del reproductor:** oye cada pieza completa, avanza o retrocede en ella, cambia su velocidad y ajusta el
  ecualizador.

No hay sonido en la versión de Linux sin instalar, ni cuando juegas por una conexión remota (SSH).

## Temporadas {#seasons}

Una temporada viste el juego durante unas semanas: el tema, el reverso, la música y la celebración cambian juntos. Cada
temporada está apagada hasta que la enciendas. Cuando empiezan sus días, el menú principal te pregunta. En Ajustes,
Temporadas, puedes encenderla y apagarla cualquier día, o dejar que empiece y termine sola. Cuando se apaga, vuelve lo
que tú habías elegido.

- **Fiestas de invierno**, 7 de diciembre – 6 de enero: nieve, villancicos y fuegos artificiales a medianoche.
- **Carnaval**, 28 de enero – 10 de febrero: los tambores de Río de Janeiro y las máscaras de Venecia.
