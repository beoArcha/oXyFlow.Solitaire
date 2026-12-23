[English (US)](../../rules/pyramid.md) · **Polski** · [Deutsch](../../de/rules/pyramid.md) · [Français](../../fr/rules/pyramid.md) · [Italiano](../../it/rules/pyramid.md) · [Português (Brasil)](../../pt-br/rules/pyramid.md) · [Українська](../../uk/rules/pyramid.md) · [Nederlands](../../nl/rules/pyramid.md) · [Español](../../es/rules/pyramid.md) · [čeština](../../cs/rules/pyramid.md) · [svenska](../../sv/rules/pyramid.md) · [Türkçe](../../tr/rules/pyramid.md) · [Bahasa Indonesia](../../id/rules/pyramid.md) · [Română](../../ro/rules/pyramid.md) · [简体中文](../../zh/rules/pyramid.md) · [日本語](../../ja/rules/pyramid.md)

# Piramida

## Cel gry

Usuwaj karty, łącząc dwie, których wartości dają razem 13. Król ma wartość 13 sam w sobie.

## Układ

- 28 kart tworzy piramidę o siedmiu rzędach. Karta jest wolna dopiero wtedy, gdy obie karty ją zakrywające zniknęły.
- Pozostałe 24 karty tworzą talię. Karty dobrane z talii trafiają na stos odrzuconych.
- Wartości: as 1, walet 11, dama 12, król 13, każda inna karta ma wartość swojej liczby.
- Wariant swobodny pozwala przejść przez talię 3 razy i kończy się, gdy piramida jest pusta. Wariant klasyczny pozwala na 1 przejście i kończy się, gdy usuniesz wszystkie 52 karty.

## Ruchy

- Wolne karty to odsłonięte karty piramidy, górna karta talii i górna karta stosu odrzuconych.
- Wybierz wolną kartę, a potem drugą wolną kartę, tak aby ich wartości dawały razem 13. Obie karty znikają.
- Wolny król znika sam: wystarczy go wybrać.
- Gdy nie ma już żadnej pary, dobierz kartę z talii.

## Sterowanie

- **Lewo/Prawo/Góra/Dół** — Przesuwa kursor. Góra i dół wybierają też kartę w kolumnie.
- **Enter / Spacja** — Wybiera wolną kartę, a potem drugą, aby usunąć parę.
- **Esc** — Odkłada wybrane karty albo opuszcza grę.
- **s** — Dobiera kartę z talii.
- **a** — Przenosi karty spod kursora w najlepsze miejsce.
- **e** — Przenosi wierzchnią kartę ze stosu odrzuconych w najlepsze miejsce z dowolnego miejsca, bez przesuwania kursora.
- **u / Ctrl+Z** — Cofa ostatni ruch.
- **h** — Podświetla możliwy ruch.
- **w** — Pyta solver, czy rozdanie i gra od tego miejsca są do wygrania przy znanych wszystkich kartach.

Myszą: kliknij kartę, a potem cel; dwuklik przenosi kartę w najlepsze miejsce; kliknięcie talii dobiera kartę.

## Wskazówki

- Najpierw czyść dolne rzędy, aby więcej kart piramidy stało się wolnych.
- Zanim usuniesz kartę, sprawdź, czy druga karta nie jest potrzebna do innej pary.
- Naciśnij h, aby zobaczyć dostępną parę lub dobranie.
