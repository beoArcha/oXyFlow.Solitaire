[English (US)](../../rules/tri_peaks.md) · **Polski** · [Deutsch](../../de/rules/tri_peaks.md) · [Français](../../fr/rules/tri_peaks.md) · [Italiano](../../it/rules/tri_peaks.md) · [Português (Brasil)](../../pt-br/rules/tri_peaks.md) · [Українська](../../uk/rules/tri_peaks.md) · [Nederlands](../../nl/rules/tri_peaks.md) · [Español](../../es/rules/tri_peaks.md) · [čeština](../../cs/rules/tri_peaks.md) · [svenska](../../sv/rules/tri_peaks.md) · [Türkçe](../../tr/rules/tri_peaks.md) · [Bahasa Indonesia](../../id/rules/tri_peaks.md) · [Română](../../ro/rules/tri_peaks.md) · [简体中文](../../zh/rules/tri_peaks.md) · [日本語](../../ja/rules/tri_peaks.md)

# TriPeaks

## Cel gry

Usuń wszystkie 28 kart z trzech szczytów, zagrywając je na stos odrzuconych.

## Układ

- 28 kart tworzy trzy zachodzące na siebie szczyty w rzędach po 3, 6, 9 i 10 kart. Tylko dolny rząd jest od razu odkryty; zakryta karta odwraca się, gdy znikną obie zasłaniające ją karty.
- Jedna karta zaczyna stos odrzuconych; pozostałe 23 tworzą talię. Nie ma stosów końcowych ani ponownego rozdania.

## Ruchy

- Zagraj wolną odkrytą kartę ze szczytu na stos odrzuconych, gdy jej ranga jest o jeden wyższa lub niższa od wierzchniej karty stosu, w dowolnym kolorze: siódemka pasuje do szóstki i ósemki.
- Król i as łączą się ze sobą: króla możesz zagrać na asa, a asa na króla.
- Każda zagrana karta staje się nową wierzchnią kartą stosu odrzuconych, więc ciąg może iść w górę, w dół albo zmienić kierunek.
- Gdy żadna karta ze szczytów nie pasuje, odkryj następną kartę z talii. Gdy talia jest pusta i nic nie pasuje, utknąłeś.

## Sterowanie

- **Lewo/Prawo/Góra/Dół** — Przesuwa kursor. Góra i dół wybierają też kartę w kolumnie.
- **Enter / Spacja** — Bierze karty spod kursora. Naciśnij ponownie na stosie docelowym, aby je położyć.
- **Esc** — Odkłada wybrane karty albo opuszcza grę.
- **s** — Dobiera kartę z talii.
- **a** — Przenosi karty spod kursora w najlepsze miejsce.
- **u / Ctrl+Z** — Cofa ostatni ruch.
- **h** — Podświetla możliwy ruch.
- **w** — Pyta solver, czy rozdanie i gra od tego miejsca są do wygrania przy znanych wszystkich kartach.

Myszą: kliknij kartę, a potem cel; dwuklik przenosi kartę w najlepsze miejsce; kliknięcie talii dobiera kartę.

## Wskazówki

- Szukaj długich ciągów, które odsłaniają zakryte karty w szczytach.
- Wykorzystuj przejście między królem i asem, aby połączyć wysokie i niskie serie przed odkryciem karty z talii.
- Utknąłeś? Naciśnij h, aby zobaczyć podpowiedź, lub u, aby cofnąć ruch.

## Opcje zasad

- **TriPeaks: Król i As**
  - Nie sąsiadują — Król i as nie sąsiadują ze sobą, więc nie ma przejścia przez koniec: na króla pasuje tylko dama, a na asa tylko dwójka.
