[English](../features.md) · **Polski** · [Deutsch](../de/features.md) · [Español](../es/features.md) · [Français](../fr/features.md) · [Italiano](../it/features.md) · [Nederlands](../nl/features.md) · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Funkcje

## Gry

Dwadzieścia trzy gry w dziesięciu rodzinach, jeden program, jeden zestaw klawiszy:

- **Klondike**: dobieranie 1 karty albo 3 kart.
- **Pająk**: 1, 2 lub 4 kolory.
- **Rodzina FreeCell**: FreeCell, Baker's Game, Eight Off i Seahaven Towers.
- **Piramida**: swobodna albo klasyczna.
- **Rodzina Yukon**: Yukon, Rosyjski pasjans, Alaska, Moosehide i Australijski.
- **Rodzina Skorpiona**: Skorpion, Osa i Trzy ślepe myszki.
- **Golf**: opróżnianie siedmiu kolumn na stos odrzuconych, po jednej randze w górę lub w dół naraz.
- **TriPeaks**: opróżnianie trzech szczytów na stos odrzuconych, po jednej randze w górę lub w dół naraz.
- **Canfield**: budowanie czterech stosów końcowych w górę od rangi bazowej; rezerwa 13 kart uzupełnia puste kolumny.
- **La Belle Lucie**: układanie osiemnastu odkrytych wachlarzy malejąco w kolorze, z dwoma ponownymi rozdaniami.

Menu gier grupuje gry pod zwijanymi i rozwijanymi nagłówkami rodzin, oznacza gwiazdką te popularne, trzyma
ulubione na osobnej liście i znajduje grę, kiedy wpisujesz jej nazwę. Zasady każdej gry są w oknie pomocy
(`i`, „Jak grać”), a obszerniej w
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (po angielsku).

### Opcje zasad

Dziesięć wierszy w Ustawieniach, na zakładce Rozgrywka, zmienia zasady następnej gry: „Klondike: przejścia talii”
(Bez limitu, 3 albo 1) i „Klondike: pusta kolumna” (Tylko Król albo Dowolna karta), „Spider: zasada rozdania”
(Najpierw zapełnij kolumny albo Także przy pustej kolumnie), „FreeCell: wolne komórki” (1 do 4, dla FreeCell i
Baker's Game), „Golf: Król i As”, „Golf: na Króla”, „TriPeaks: Król i As”, „Canfield: dobieranie z talii”, „Canfield:
przenoszenie kolumn” oraz „La Belle Lucie: merci”. Zmieniona zasada jest pokazana na
planszy. Wyszukiwanie rozdań do wygrania i sprawdzanie wygrywalności działają z każdą opcją zasad; wyselekcjonowane
rozdania są oceniane dla domyślnych zasad.

## Rozdania: ziarna, rozdania do wygrania i poziomy trudności

Każde rozdanie ma **ziarno**. Skopiuj je klawiszem `c`, żeby powtórzyć rozdanie albo się nim podzielić.

- **Tylko rozdania do wygrania.** Nowa gra może poczekać na rozdanie, które wbudowany solver udowodnił jako możliwe do
  wygrania. Solver zna każdą kartę, więc „do wygrania” znaczy, że rozdanie da się wygrać, a nie że jest łatwe.
  Przełączasz to klawiszem `w` w menu gry albo w Ustawieniach, na zakładce Rozgrywka. Menu gry oznacza gry,
  dla których nie ma takiego wyszukiwania.
- **Da się wygrać?** W trakcie gry `w` zadaje solverowi dwa pytania naraz i pokazuje obie odpowiedzi na planszy: czy to
  rozdanie da się wygrać (`Układ:`) i czy wciąż da się je wygrać stąd, gdzie jesteś (`Stąd:`). Każda odpowiedź
  brzmi: do wygrania, nie do wygrania albo nie wiadomo, i ma znak obok koloru.
- **Nowa gra z ziarna.** Najpierw wybierz grę, potem skąd ma pochodzić ziarno: wpisz je, wybierz jedno z rozdań, które
  już grałeś (najnowsze na początku, z wynikiem i czasem), pozwól grze wylosować jedno z nich albo weź jedno z
  **wyselekcjonowanych rozdań**.
- **Pięć poziomów trudności.** Każda gra poza La Belle Lucie oferuje po trzy wyselekcjonowane rozdania na poziom, od
  bardzo łatwego do bardzo trudnego. Wszystkie są udowodnione jako możliwe do wygrania. Poziomy wynikają z pomiarów: ile
  pracy wymagał solver, jak długa jest linia wygrywająca i czy samo podążanie za podpowiedziami wystarcza, by wygrać
  rozdanie.

Rozdania do wygrania, sprawdzanie wygrywalności i wyselekcjonowane rozdania działają w każdej grze poza
La Belle Lucie.

## Pomoc podczas gry

- **Panel przewodnika** (`g`): informacje o partii, cel gry, klawisze (z oznaczeniem tych działających teraz) oraz gesty
  myszą. Przy 130 kolumnach lub więcej stoi obok planszy, z przyciskiem **Nowa gra** u góry; na węższych terminalach
  otwiera się w oknie.
- **Panel możliwych ruchów** (`v`): działania gry z ich klawiszami, oznaczone, gdy działają teraz, oraz powód, gdy nie
  działają (jeśli starczy na to miejsca w pionie albo w jego oknie). Działanie talii nazywa się tutaj „Dobierz z
  talii”, tak samo jak w przewodniku, a w wierszu `Możesz:` pod planszą — „dobierz”.
- **Podpowiedzi** (`h`): gra zaznacza ruch na planszy i go nazywa. Domyślnie podpowiedzi korzystają tylko z tego, co
  widzi gracz; **Wiedza podpowiedzi** może pozwolić na pełną wiedzę. **Najlepszy ruch (zakryte)** (`b`) to wygrywający
  ruch, który znajduje solver: patrzy na zakryte karty i liczy się jako podpowiedź.
- **Szybkie ruchy**: `a` wysyła karty pod kursorem na najlepsze miejsce, `e` robi to samo z wierzchnią kartą stosu
  odrzuconych z dowolnego miejsca na planszy, a dwuklik działa jak `a`. Szybkie ruchy można wyłączyć w ustawieniach
  albo w szybkich opcjach (`o`), jeśli wolisz sam układać każdą kartę.
- **Klawisz odrzuconych (`e`)**: Automatyczny (najlepsze miejsce, jak wyżej), Półautomatyczny (na stos pod kursorem,
  jeśli go przyjmie) albo Wyłączony. Ustawia się go w Ustawieniach, na zakładce Rozgrywka, i w szybkich opcjach.
- **Automatyczne kończenie**: gdy wygrana jest pewna, pozostałe ruchy są wykonywane za Ciebie. Można je wyłączyć;
  wtedy `f` kończy grę, gdy wygrana jest pewna.
- **Nie ma już ruchów**: gdy gra nie ma żadnego dozwolonego ruchu, okno proponuje cofnięcie, grę od nowa i nową
  grę. Można je wyłączyć w Ustawieniach, na zakładce Rozgrywka, i w szybkich opcjach; plansza mówi wtedy, że tej
  gry nie da się już wygrać, i wymienia te klawisze, a podpowiedź (`h`) otwiera okno.
- **Cofnij i ponów** (`u`, `r`), z opcją gry bez cofania.
- **Wyeksportuj grę** (`x`): zapisuje grę, w którą grasz, jako plik, który może odczytać człowiek albo AI, w folderze
  `snapshots` obok zapisanej gry. Wiersz pod planszą podaje jego nazwę. Widok i format pliku wybierasz
  w Ustawieniach, na zakładce Rozgrywka. Widok Gracz zawiera tylko to, co widać na stole, a Pełny także zakryte karty,
  talię w kolejności, ziarno i wszystkie ruchy. Format to JSON albo TOML, dane są te same.

## Klawiatura i mysz

Każda czynność działa klawiaturą i myszą. Kliknij kartę, żeby ją podnieść, a potem cel, żeby ją położyć, zrób dwuklik
dla szybkiego ruchu, przeciągnij kartę na cel albo kliknij prawym przyciskiem, żeby ją odłożyć. Stopki ekranu i
przyciski skrótów, takie jak Nowa gra czy Zamknij, pokazują swój klawisz, a aktywna zakładka okna nigdy nie wygląda
jak przycisk w fokusie. Okno pomocy (`?`) wymienia każdy klawisz; może też zostać zadokowane z boku ekranu (`d`).
Klawisz `q` pyta, czy wyjść — na każdym ekranie.

## Ustawienia

Ustawienia mają pięć zakładek:

- **Popularne** otwiera się pierwsza i zbiera ustawienia zmieniane najczęściej: język, motyw, tryb słabowidzący, rozmiar
  kart, styl awersów, dźwięk, muzykę i automatyczne kończenie.
- **Karty** zawiera wszystko, co dotyczy kart: style awersów i rewersów, kolor awersów, talię czterokolorową, kolor
  rewersów, rozmiar kart, stół, zakres aury i znaczniki celów.
- **Ekran** zawiera wszystko, co dotyczy okna: język, tryb słabowidzący, motyw, widzenie barw, rozmiar interfejsu, mniej
  ruchu, symbole, liczbę kolorów, pełny ekran i rozmiar okna, czcionkę oXySol, krój i rozmiar czcionki oraz priorytet
  procesu.
- **Dźwięk** zawiera brzmienie, dźwięk ogólny, przełącznik i poziom dla Muzyki, Efektów gry, Efektów wygranej i
  Efektów menu, gatunki muzyki, miejsce jej odtwarzania, cichnięcie po wygranej i celebrację wygranej. Brzmienie
  zmienia to, jak brzmi każdy efekt i każdy utwór; gatunki wybierają, które utwory grają. Przycisk na końcu wiersza
  odtwarza próbkę dźwięku, a drugie kliknięcie ją zatrzymuje; `p` robi to samo z wybranym wierszem.
- **Rozgrywka** zawiera pomoce: panele przewodnika i możliwych ruchów, automatyczne kończenie, szybki ruch, klawisz
  odrzuconych, okno braku ruchów, wiedzę podpowiedzi, pamięć talii, tylko rozdania do wygrania, widok i format eksportowanej gry, dziesięć [opcji
  zasad](#opcje-zasad) oraz czyszczenie
  historii i statystyk.

Podgląd obok listy pokazuje zmianę, zanim ją zachowasz, na zakładkach Popularne, Karty i Ekran. Lista zostaje w
miejscu, kiedy zmieniasz wartość. Dźwięk i Rozgrywka nie mają podglądu i wyśrodkowują swoją listę.

## Karty i stół

- **Dziewięć stylów awersów**: Międzynarodowy, Francuski, Niemiecki, Włoski, Hiszpański, Portugalski, Szwajcarski, Węgierski i Rosyjski,
  każdy z własnymi znakami kolorów albo oznaczeniami figur.
- **Dwa style rewersów** (Kratka i Ornament) oraz **kolor rewersów** z motywu, Monokai lub Dracula.
- **Kolor awersów**: z motywu, biały, kremowy, jasnoszary albo ciemny.
- **Kolor stołu**: kolor motywu, zielony filc, niebieski, czerwony, szary, brązowy lub czarny. **Faktura stołu**:
  Gładki, Filc albo Liniowany.
- **Rozmiar kart**: powiększaj karty klawiszem `]`, a pomniejszaj klawiszem `[`; `0` przywraca automatyczny rozmiar,
  który mieści się w oknie. Długie kolumny się zbliżają, żeby ich ostatnia karta była zawsze w całości widoczna, a
  karty zmniejszają się tylko wtedy, gdy samo zbliżanie nie wystarcza.

## Motywy i dostępność

Siedem motywów: **Ciemny** i **Jasny** do codziennej gry, **Wysoki kontrast** dla słabego wzroku, **Monokai**,
**Dracula**, **Nord** i **Gruvbox**. Każdy pokazano tutaj na tej samej pozycji.

![Motyw Ciemny](../img/pl/theme-dark.svg)

![Motyw Jasny](../img/pl/theme-light.svg)

![Motyw Wysoki kontrast](../img/pl/theme-high-contrast.svg)

![Motyw Monokai](../img/pl/theme-monokai.svg)

![Motyw Dracula](../img/pl/theme-dracula.svg)

![Motyw Nord](../img/pl/theme-nord.svg)

![Motyw Gruvbox](../img/pl/theme-gruvbox.svg)

- **Tryb słabowidzący.** Jeden przełącznik, proponowany przy pierwszym uruchomieniu i w ustawieniach: kontrast tekstu co
  najmniej 7:1 w każdym motywie, największe karty, jakie się mieszczą, gruba aura, pogrubiona ranga i kolor, większe
  znaczniki fokusu i celów oraz, w klasycznej konsoli Windows, większa czcionka. Każdy element pozostaje do regulacji,
  a wyłączenie trybu przywraca wcześniejsze ustawienia.
- **Widzenie barw.** Tryby dla protanopii, deuteranopii, tritanopii i monochromatyczny zmieniają kolory tak, żeby to, co
  musisz rozróżniać, pozostało rozróżnialne. **Talia czterokolorowa** nadaje każdemu kolorowi własną barwę: piki
  czarne, kiery czerwone, karo niebieskie i trefle zielone.
- **Kolor nigdy nie jest jedynym sygnałem.** Kolory to znaki (♠ ♥ ♦ ♣) obok rangi, element w fokusie ma symbol,
  podniesione karty i cele mają własne znaczniki, wyniki sprawdzania wygrywalności mają √, × albo ?, a dwie linie pod
  planszą mówią słowami, gdzie jest kursor (`Teraz:`) i co możesz tam zrobić (`Możesz:`). Szczegóły są na
  [stronie dostępności](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) w wiki.

## Statystyki

Ekran statystyk pokazuje wyniki każdej gry (wygrane, serie, najlepszy czas i najmniejszą liczbę ruchów) oraz historię
każdego rozdania, najnowsze na początku i w Twoim czasie lokalnym. Z historii możesz ponownie zagrać ziarno,
skopiować je albo poprosić solver, żeby sprawdził, czy rozdanie było możliwe do wygrania.

## Osiągnięcia

Do zdobycia są 23 osiągnięcia: pierwsza gra, pierwsza wygrana i pierwszy restart, wygrana w każdej wersji rodziny,
rozpoczęcie każdej wersji, wygrane z rzędu i w sumie oraz wygrana bez podpowiedzi i cofania. Gdy zdobędziesz któreś, na
kilka sekund u dołu ekranu pojawia się powiadomienie z jego ikoną i nazwą, a najnowsze widać w prawym górnym rogu menu
głównego i planszy, gdy jest na to miejsce. Ekran
Osiągnięcia w menu głównym wymienia je wszystkie wraz z warunkiem i datą zdobycia; niezdobyte pokazuje `·` i
„Jeszcze nie”, więc różnica nie zależy od koloru.

## Konsola Windows

W systemie Windows gra uruchomiona dwukrotnym kliknięciem albo poleceniem `oxysol -n` ma własne okno konsoli. Domyślnie
otwiera się na pełnym ekranie, a w trybie okienkowym jej rozmiar wybierzesz w ustawieniach: 130 × 40, 195 × 60 lub
260 × 80. Gra uruchomiona w już otwartej konsoli zostawia tę konsolę bez zmian. W klasycznej konsoli Windows Ctrl+Plus,
Ctrl+Minus i Ctrl+0 zmieniają rozmiar czcionki konsoli; inne terminale powiększają klawiszami, które mają własne.

## Języki

Gra jest dostępna w dziewięciu językach: angielskim, polskim, niemieckim, hiszpańskim, francuskim, włoskim,
niderlandzkim, portugalskim brazylijskim i ukraińskim. Wybierz jeden z selektora flag w lewym górnym rogu menu głównego
albo w ustawieniach; zmiana działa od razu. Ta strona jest dostępna w tych samych dziewięciu językach.

## Czego jeszcze nie ma

oXySol jest wersją przedpremierową. Spodziewaj się nierówności i zgłaszaj je w
[rejestrze zgłoszeń](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
