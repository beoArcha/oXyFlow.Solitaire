# Monte Carlo

## Objetivo

Elimina las 52 cartas en parejas. Monte Carlo elimina parejas del mismo rango; Monte Carlo Trece elimina parejas que suman 13 y un rey solo. Nestor elimina parejas del mismo rango que no tienen que ser vecinas.

## Distribución

- Monte Carlo y Monte Carlo Trece: veinticinco cartas boca arriba forman una cuadrícula de 5x5. Las 27 cartas restantes esperan boca abajo en el mazo.
- Monte Carlo y Monte Carlo Trece: las parejas eliminadas se reúnen en el montón de retiradas junto a la cuadrícula. No hay descarte y el mazo se recorre una sola vez.
- Nestor tiene otro tablero: ocho columnas de seis cartas boca arriba, sin rangos repetidos en una columna, y encima cuatro cartas de reserva. No hay mazo.

## Movimientos

- En Monte Carlo, elige una carta vecina del mismo rango para retirar ambas. En Monte Carlo Trece, elige una carta vecina para que los valores sumen 13; un rey se elimina solo con una selección. Dos cartas son vecinas en horizontal, en vertical y en diagonal por la esquina.
- Monte Carlo y Monte Carlo Trece: en cualquier momento tras retirar al menos una pareja, pulsa s o haz clic en el mazo o en el botón Compactar para compactar las cartas.
- Monte Carlo y Monte Carlo Trece: al compactar, las cartas restantes avanzan en orden de lectura (de izquierda a derecha, fila por fila) y el mazo rellena los huecos finales.
- Monte Carlo y Monte Carlo Trece: cuando el mazo se vacía aún puedes compactar para acercar las cartas restantes, hasta eliminar las 52 o quedar sin parejas vecinas.
- En Nestor, elige dos cartas libres cualesquiera del mismo rango: la última carta de una columna o una carta de reserva. No tienen que ser vecinas y no hay huecos que compactar.

## Controles

- **Izquierda/Derecha/Arriba/Abajo** — Mueve el cursor. Arriba y Abajo también eligen una carta dentro de una columna.
- **Enter / Espacio** — Elige una carta y luego una carta vecina para eliminar la pareja. En Nestor las cartas no tienen que ser vecinas.
- **Esc** — Cancela las cartas cogidas o sal de la partida.
- **s** — Monte Carlo y Monte Carlo Trece: compacta las cartas en orden de lectura y rellena la cuadrícula desde el mazo.
- **a** — Envía las cartas bajo el cursor a su mejor destino.
- **u / Ctrl+Z** — Deshaz el último movimiento.
- **h** — Resalta un movimiento que puedes hacer.
- **w** — Pregunta al solucionador si la partida, y el juego desde aquí, se puede ganar conociendo todas las cartas.

Con el ratón: clic en una carta y luego en su pareja; doble clic elimina una pareja si solo hay una opción, y en Monte Carlo Trece el rey se elimina con un clic. Monte Carlo y Monte Carlo Trece: haz clic en el mazo o en Compactar para compactar las cartas.

## Consejos

- Antes de compactar, comprueba si quitar una pareja más juntará otra pareja al desplazarse las cartas.
- En Monte Carlo, cuando tres cartas del mismo rango se tocan, mira qué dos dejan a la tercera junto a otra pareja tras compactar.
- ¿Atascado? Pulsa h para una pista o u para deshacer un movimiento.
- En Monte Carlo Trece, un rey siempre se elimina en el acto. Si una carta tiene dos vecinas que suman 13 con ella, piensa qué eliminación reúne mejor tras compactar.
- En Nestor, empieza por las parejas que descubren las columnas más largas y guarda las cartas de reserva para un rango atascado.

## Opciones de las reglas

- **Compactar cartas (Monte Carlo, Monte Carlo Trece)**
  - Se compactan solas — Monte Carlo y Monte Carlo Trece: las cartas se compactan solas justo después de retirar cada pareja. Monte Carlo y Monte Carlo Trece: cuando el mazo se vacía, las cartas siguen compactándose solas tras cada pareja hasta retirar las 52 cartas o que no queden parejas vecinas.
- **Cartas de reserva (Nestor)**
  - Solo la última — Nestor tiene otro tablero: ocho columnas de seis cartas boca arriba, sin rangos repetidos en una columna, y encima cuatro cartas de reserva en fila (solo la última restante está libre). No hay mazo. En Nestor, elige dos cartas libres del mismo rango: la última carta de una columna o la última carta de reserva restante. No tienen que ser vecinas y no hay huecos que cerrar.
