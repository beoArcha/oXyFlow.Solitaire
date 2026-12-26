# Preguntas

## Instalar, actualizar y quitar

### ¿Cómo instalo, actualizo o quito el juego?

La [página de descarga](install.md) tiene los pasos para Windows, Mac y Linux.

### Windows o macOS me avisan sobre el archivo. ¿Es seguro?

El aviso aparece porque el archivo no está firmado: un certificado cuesta dinero y el juego es gratis. Para comprobar que tu archivo es el que publicamos, compáralo con la lista de sumas de comprobación en la [página de descarga](install.md#good-to-know). Todo el
[código fuente](https://github.com/beoArcha/oXyFlow.Solitaire) es público.

### ¿Por qué no hay sonido en Linux?

La versión sin instalar no lo tiene. Instala el paquete `.deb` o `.rpm` en su lugar. Tampoco hay sonido por una conexión
remota (SSH).

### ¿El juego necesita internet?

No. Nunca se conecta a nada, y no hay anuncios ni cuenta.

## La ventana

### Dice «Terminal demasiado pequeño»

El juego necesita 100 columnas y 30 filas. Haz la ventana más grande, o haz el texto más pequeño con <kbd>Ctrl</kbd>+<kbd>-</kbd> (en
un Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Veo cuadrados o signos de interrogación en lugar de signos de cartas

Tu fuente no tiene estos signos. En Ajustes, Aspecto, pon **Símbolos** en **ASCII**, o abre el juego con `oxysol --ascii`. Entonces
usa solo letras y signos simples.

### Los colores se ven mal

En Ajustes, Aspecto, pon **Profundidad de color** en 256 o 16 colores. El juego también funciona con 16 colores. No lo hemos
probado en un terminal sin ningún color.

### ¿Cómo cambio el idioma?

Haz clic en la bandera en la esquina superior izquierda del menú principal, o usa Ajustes. El idioma cambia al instante.

## Partidas {#deals}

### ¿Cómo vuelvo a jugar la misma partida o se la envío a un amigo?

Cada partida tiene un número, la **semilla**. Pulsa `c` durante una partida para copiarla. Tu amigo elige **Nueva partida con semilla** en el
menú principal, elige el mismo juego y escribe el número. Las cartas serán las mismas en cada ordenador. Si has cambiado las
reglas en Ajustes, tu amigo debe cambiarlas igual.

Para volver a jugar una de tus partidas antiguas, elige **Nueva partida con semilla** y luego **Semillas jugadas**, o encuéntrala en Estadísticas.

### ¿Qué significa «ganable»?

El juego ha encontrado una forma de ganar la partida, movimiento a movimiento. Conoce cada carta, también las boca abajo, así que una partida
ganable puede seguir siendo difícil para un jugador que no las ve.

### ¿Cómo consigo solo partidas ganables?

Pulsa `w` en la lista de juegos, o activa **Solo partidas ganables** en Ajustes, Reglas. Durante una partida, `w` dice si esta
partida se puede ganar, y si todavía puedes ganar desde donde estás.

### ¿Por qué a veces dice «sin decidir»?

Algunas partidas son demasiado difíciles de comprobar en un tiempo razonable. «Sin decidir» significa que nadie lo sabe, no que la partida está
perdida. La Belle Lucie no tiene ninguna comprobación de este tipo.

### ¿Las pistas hacen trampa?

No, salvo que las pidas. Una pista (`h`) solo sabe lo que ves. **Las pistas pueden usar** en Ajustes, Juego le permite conocer
cada carta, o solo las reglas. La tecla `b` muestra un movimiento ganador y siempre mira las cartas boca abajo.

## Tus datos

### ¿Dónde están mis partidas y ajustes? {#files}

En una carpeta de tu ordenador:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Sin instalar, en cada sistema:** la carpeta `data` junto al juego

### ¿Cómo paso mis partidas a otro ordenador?

Cierra el juego en ambos ordenadores y luego copia toda la carpeta.

### ¿Cómo borro mis estadísticas?

Elige **Borrar historial y estadísticas** en Ajustes, Sistema. La partida sin terminar se conserva.
