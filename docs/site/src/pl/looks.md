# Karty, motywy i dźwięk

Wszystko z tej strony jest w **Ustawieniach**. Zakładka **Popularne** zbiera to, co ludzie zmieniają najczęściej. Na
zakładkach z obrazkami podgląd pokazuje, jak wygląda Twój wybór.

Każda zmiana działa od razu i od razu się zapisuje. Znak `•` stoi obok każdego ustawienia, które zmienisz. Aby przywrócić
wartość domyślną, naciśnij <kbd>Backspace</kbd> w tym wierszu albo kliknij znak. **Przywróć ustawienia domyślne** na zakładce
**System** robi to ze wszystkimi naraz; zostają język, tryb słabowidzący, ulubione, statystyki, osiągnięcia i zapisana gra.

## Karty

- **Dziewięć stylów awersów:** Międzynarodowy, Francuski, Niemiecki, Włoski, Hiszpański, Portugalski, Szwajcarski,
  Węgierski i Rosyjski, każdy z własnymi znakami kolorów albo literami na waletach, damach i królach.
- **Pięć stylów rewersów:** Kratka, Karnawał, Ornament, Bałwanki i Listy miłosne. **Kolor rewersów** wybiera się osobno.
- **Kolor awersów:** kolor motywu, biały, kremowy, jasnoszary albo ciemny.
- **Talia czterokolorowa:** piki są czarne, kiery czerwone, kara niebieskie, a trefle zielone.
- **Rozmiar kart:** `]` powiększa karty, `[` je zmniejsza, a `0` pozwala grze wybrać rozmiar dopasowany do okna.
- **Stół:** jego kolor (kolor motywu, zielony filc, niebieski, czerwony, szary, brązowy albo czarny) i faktura
  (gładki, filc albo liniowany).

## Motywy

Motyw to zestaw kolorów dla całej gry. Jest ich piętnaście: Ciemny, Jasny, Wysoki kontrast, Monokai, Dracula, Nord,
Gruvbox, Śnieżne święta, Noc fajerwerków, Tokyo Night, Dzień w Miami, Rio za dnia, Wenecja w nocy, Ogród różany i Bombonierka. Wszystkie są na stronie
[Obrazki z gry](gallery.md#themes).

Możesz też zrobić własny: wstaw plik o nazwie `theme.toml` do [folderu gry](questions.md#files). Wtedy pojawi się na
liście jako **Własny**, jeśli jego kolory są wystarczająco łatwe do odczytania.

## Czcionka kart {#card-font}

Gra nie potrzebuje żadnej specjalnej czcionki. Jeśli chcesz ładniejszych obrazków kart, ma dwie własne czcionki:
**oXySol Mono**, całą czcionkę do terminala, który ma tylko jedną czcionkę, oraz **oXySol Symbols**, same obrazki kart,
do umieszczenia za czcionką, którą już masz.

1. **Zainstaluj czcionki.** Jeśli gra jest zainstalowana, nie musisz nic robić. Jeśli używasz wersji bez instalowania,
   otwórz folder `fonts` obok gry i zainstaluj pliki `oXySolMono-Regular.ttf` i `oXySolSymbols-Regular.ttf`.
2. **Pozwól terminalowi ich użyć.** W klasycznej konsoli Windows ustaw w Ustawieniach, na zakładce Wygląd,
   **Czcionka oXySol** na Tak; konsola używa wtedy `oXySol Mono`. W każdym innym terminalu wybierz `oXySol Mono` jako
   całą czcionkę albo zostaw swoją czcionkę i dodaj za nią `oXySol Symbols`.
3. **Ustaw Symbole na Czcionka oXySol** w Ustawieniach, na zakładce Wygląd. Gra pokazuje kilka znaków kart i pyta, czy wyglądają dobrze.
   Jeśli odpowiesz Nie, nic się nie zmieni.

## Dźwięk i muzyka

Zakładka **Dźwięk** ma przełącznik i głośność dla muzyki w grze, muzyki w menu, muzyki po wygranej i efektów, a do
tego maksymalną głośność dla wszystkiego naraz.

- **Styl dźwięku:** Łagodny albo Retro. Zmienia on, jak brzmi każdy dźwięk i każdy utwór.
- **Muzyka:** Jazz, Pop, Electro, Spokojna, Święta zimowe i Karnawał. Dwa ostatnie gatunki należą do [sezonu](#seasons)
  i są wyłączone, dopóki ich nie włączysz.
- **Celebracja wygranej:** Werbel, Fanfary, Święta zimowe, Karnawał albo Losowa.
- **Okno odtwarzacza:** posłuchaj w całości każdego utworu, przewiń go w dowolne miejsce, zmień jego prędkość i ustaw
  korektor.

W wersji dla Linuksa bez instalowania nie ma dźwięku, podobnie jak przy grze przez połączenie zdalne (SSH).

## Sezony {#seasons}

Sezon przebiera grę na kilka tygodni: motyw, rewers kart, muzyka i celebracja wygranej zmieniają się razem. Każdy sezon
jest wyłączony, dopóki go nie włączysz. Gdy zaczynają się jego dni, pyta o niego menu główne. W Ustawieniach, na
zakładce Sezony, możesz go włączyć i wyłączyć w dowolnym dniu albo pozwolić, żeby zaczynał się i kończył sam. Gdy się
wyłącza, wracają Twoje własne wybory.

- **Święta zimowe**, 7 grudnia – 6 stycznia: śnieg, kolędy i fajerwerki o północy.
- **Karnawał**, 28 stycznia – 10 lutego: bębny z Rio de Janeiro i maski z Wenecji.
