# Pytania i odpowiedzi

## Instalacja, aktualizacja i usuwanie

### Jak zainstalować, zaktualizować albo usunąć grę?

Na [stronie pobierania](install.md) są kroki dla Windows, Maca i Linuksa.

### Windows albo macOS ostrzega o pliku. Czy to bezpieczne?

Ostrzeżenie pojawia się, bo plik nie jest podpisany: certyfikat kosztuje, a gra jest darmowa. Aby mieć pewność, że Twój
plik jest tym, który opublikowaliśmy, porównaj go z listą sum kontrolnych na [stronie pobierania](install.md#good-to-know).
Cały [kod źródłowy](https://github.com/beoArcha/oXyFlow.Solitaire) jest publiczny.

### Dlaczego na Linuksie nie ma dźwięku?

Wersja bez instalowania nie ma dźwięku. Zainstaluj zamiast tego pakiet `.deb` albo `.rpm`. Nie ma też dźwięku przy
połączeniu zdalnym (SSH).

### Czy gra potrzebuje internetu?

Nie. Nigdy z niczym się nie łączy, nie ma reklam ani konta.

## Okno

### Pokazuje się „Zbyt mały terminal”

Gra potrzebuje 100 kolumn i 30 wierszy. Powiększ okno albo zmniejsz tekst: <kbd>Ctrl</kbd>+<kbd>-</kbd> (na Macu
<kbd>Command</kbd>+<kbd>-</kbd>).

### Zamiast znaków kart widzę kwadraty albo znaki zapytania

Twojej czcionce brakuje tych znaków. W Ustawieniach, na zakładce Ekran, ustaw **Symbole** na **ASCII** albo uruchom grę
poleceniem `oxysol --ascii`. Wtedy używa tylko zwykłych liter i znaków.

### Kolory wyglądają źle

W Ustawieniach, na zakładce Ekran, ustaw **Liczba kolorów** na 256 kolorów albo 16 kolorów. Gra działa też w 16 kolorach. Nie testowaliśmy jej w terminalu bez żadnych kolorów.

### Jak zmienić język?

Kliknij flagę w lewym górnym rogu menu głównego albo użyj Ustawień. Język zmienia się od razu.

## Rozdania {#deals}

### Jak zagrać to samo rozdanie jeszcze raz albo wysłać je komuś?

Każde rozdanie ma numer, czyli **ziarno**. Naciśnij `c` w trakcie gry, aby je skopiować. Druga osoba wybiera
**Nowa gra z ziarna (seed)** w menu głównym, wybiera tę samą grę i wpisuje numer. Karty są wtedy takie same na każdym
komputerze. Jeśli zmienisz zasady w Ustawieniach, druga osoba musi zmienić je tak samo.

Aby zagrać ponownie jedno ze starych rozdań, wybierz **Nowa gra z ziarna (seed)**, a potem **Zagrane ziarna**, albo
znajdź je w statystykach.

### Co znaczy „do wygrania”?

Gra znalazła sposób, jak wygrać to rozdanie, ruch po ruchu. Zna każdą kartę, także zakryte, więc rozdanie do wygrania
może być nadal trudne dla gracza, który ich nie widzi.

### Jak dostawać tylko rozdania do wygrania?

Naciśnij `w` na liście gier albo włącz **Tylko rozdania do wygrania** w Ustawieniach, na zakładce Rozgrywka. W trakcie
gry `w` mówi, czy to rozdanie da się wygrać i czy nadal możesz wygrać z miejsca, w którym jesteś.

### Dlaczego czasem pokazuje się „nie wiadomo”?

Niektórych rozdań nie da się sprawdzić w rozsądnym czasie. „Nie wiadomo” znaczy, że nikt tego nie wie, a nie że
rozdanie jest przegrane. La Belle Lucie w ogóle nie ma takiego sprawdzania.

### Czy podpowiedzi oszukują?

Nie, chyba że o to poprosisz. Podpowiedź (`h`) wie tylko to, co widzisz. **Wiedza podpowiedzi** w Ustawieniach, na
zakładce Rozgrywka, pozwala jej znać każdą kartę albo tylko zasady. Klawisz `b` pokazuje wygrywający ruch i zawsze
patrzy na zakryte karty.

## Twoje dane

### Gdzie są moje gry i ustawienia? {#files}

W jednym folderze na Twoim komputerze:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Bez instalowania, w każdym systemie:** folder `data` obok gry

### Jak przenieść gry na inny komputer?

Zamknij grę na obu komputerach, a potem skopiuj cały folder.

### Jak usunąć swoje statystyki?

Wybierz **Wyczyść historię i statystyki** w Ustawieniach, na zakładce Rozgrywka. Niedokończona gra zostaje.
