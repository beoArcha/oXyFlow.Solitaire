# Monte Carlo

## Cel gry

Usuń wszystkie 52 karty parami. Monte Carlo usuwa pary tej samej rangi, a Trzynastki Monte Carlo pary dające razem 13 oraz króla samego. Nestor usuwa pary tej samej rangi, które nie muszą sąsiadować.

## Układ

- Monte Carlo i Trzynastki Monte Carlo: dwadzieścia pięć odkrytych kart tworzy układ 5x5. Pozostałe 27 kart leży zakrytych w talii.
- Monte Carlo i Trzynastki Monte Carlo: usunięte pary trafiają na stos usuniętych obok układu. Nie ma stosu odrzuconych, a talię wykorzystuje się tylko raz.
- Nestor ma inną planszę: osiem kolumn po sześć odkrytych kart, bez powtórzonej rangi w kolumnie, a nad nimi cztery karty rezerwy. Nie ma talii.

## Ruchy

- W Monte Carlo wybierz sąsiednią kartę tej samej rangi, aby usunąć obie. W Trzynastkach Monte Carlo wybierz sąsiednią kartę tak, aby wartości dawały razem 13; król znika sam po jednym wyborze. Karty sąsiadują poziomo, pionowo i po przekątnej.
- Monte Carlo i Trzynastki Monte Carlo: w dowolnym momencie po usunięciu choć jednej pary naciśnij s albo kliknij talię lub przycisk Zsuń karty, aby zsunąć karty.
- Monte Carlo i Trzynastki Monte Carlo: zsunięcie kart przesuwa pozostałe karty w kolejności czytania (od lewej do prawej, rząd po rzędzie) i uzupełnia puste miejsca na końcu z talii.
- Monte Carlo i Trzynastki Monte Carlo: gdy talia jest pusta, nadal możesz zsuwać karty, aby zbliżyć do siebie pozostałe, dopóki nie usuniesz wszystkich 52 albo nie zabraknie par.
- W Nestorze wybierz dowolne dwie wolne karty tej samej rangi: ostatnią kartę kolumny albo kartę rezerwy. Nie muszą sąsiadować i nie ma luk do zsuwania.

## Sterowanie

- **Lewo/Prawo/Góra/Dół** — Przesuwa kursor. Góra i dół wybierają też kartę w kolumnie.
- **Enter / Spacja** — Wybiera kartę, a potem sąsiednią, aby usunąć parę. W Nestorze karty nie muszą sąsiadować.
- **Esc** — Odkłada wybrane karty albo opuszcza grę.
- **s** — Monte Carlo i Trzynastki Monte Carlo: zsuwa karty w kolejności czytania i uzupełnia układ z talii.
- **a** — Przenosi karty spod kursora w najlepsze miejsce.
- **u / Ctrl+Z** — Cofa ostatni ruch.
- **h** — Podświetla możliwy ruch.
- **w** — Pyta solver, czy rozdanie i gra od tego miejsca są do wygrania przy znanych wszystkich kartach.

Myszą: kliknij kartę, a potem kartę do pary; dwuklik usuwa parę, gdy pasuje tylko jedna karta, a w Trzynastkach Monte Carlo król znika po jednym kliknięciu. Monte Carlo i Trzynastki Monte Carlo: kliknij talię lub przycisk Zsuń karty, aby zsunąć karty.

## Wskazówki

- Zanim zsuniesz karty, sprawdź, czy usunięcie jeszcze jednej pary nie zbliży do siebie kolejnej pasującej pary po przesunięciu.
- W Monte Carlo, gdy sąsiadują trzy karty tej samej rangi, wybierz parę tak, by trzecia po zsunięciu miała szansę trafić na czwartą.
- Utknąłeś? Naciśnij h, aby zobaczyć podpowiedź, lub u, aby cofnąć ruch.
- W Trzynastkach Monte Carlo król zawsze znika od razu. Gdy karta ma dwóch sąsiadów dających z nią 13, sprawdź, który wybór najlepiej ustawi karty po zsunięciu.
- W Nestorze zacznij od par, które odkrywają najdłuższe kolumny, a karty rezerwy zachowaj dla rangi, która utknęła.

## Opcje zasad

- **Zsuwanie kart (Monte Carlo, Trzynastki Monte Carlo)**
  - Automatycznie — Monte Carlo i Trzynastki Monte Carlo: karty zsuwają się same zaraz po usunięciu każdej pary. Monte Carlo i Trzynastki Monte Carlo: gdy talia jest pusta, karty nadal zsuwają się same po każdej parze, dopóki nie usuniesz wszystkich 52 kart albo nie zabraknie par.
- **Karty rezerwy (Nestor)**
  - Tylko ostatnia — Nestor ma inną planszę: osiem kolumn po sześć odkrytych kart, bez powtórzonej rangi w kolumnie, a nad nimi cztery karty rezerwy w rzędzie (wolna jest tylko ostatnia pozostała). Nie ma talii. W Nestorze wybierz dowolne dwie wolne karty tej samej rangi: ostatnią kartę kolumny albo ostatnią pozostałą kartę rezerwy. Nie muszą sąsiadować i nie ma luk do zsuwania.
