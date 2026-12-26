# Vragen en antwoorden

## Installeren, bijwerken en verwijderen

### Hoe kan ik het spel installeren, bijwerken of verwijderen?

Op de [downloadpagina](install.md) staan de stappen voor Windows, Mac en Linux.

### Windows of macOS waarschuwt mij voor het bestand. Is het veilig?

De waarschuwing komt omdat het bestand niet is ondertekend: een certificaat kost geld, en het spel is gratis. Om zeker
te zijn
dat je het bestand hebt dat wij hebben gepubliceerd, vergelijk je het met de lijst met controlesommen op de
[downloadpagina](install.md#good-to-know). De hele [broncode](https://github.com/beoArcha/oXyFlow.Solitaire) is publiek.

### Waarom is er geen geluid op Linux?

De versie zonder installatie heeft geen geluid. Installeer in plaats daarvan het pakket `.deb` of `.rpm`. Er is ook geen
geluid via een externe (SSH-)verbinding.

### Heeft het spel internet nodig?

Nee. Het maakt nergens verbinding mee, en er zijn geen advertenties en geen account.

## Het venster

### Er staat „Terminal te klein”

Het spel heeft 100 kolommen en 30 rijen nodig. Maak het venster groter, of maak de tekst kleiner met
<kbd>Ctrl</kbd>+<kbd>-</kbd> (op
een Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Ik zie vierkantjes of vraagtekens in plaats van kaartsymbolen

Je lettertype mist deze tekens. Zet in Instellingen, Weergave **Symbolen** op **ASCII**, of start het spel met `oxysol
--ascii`. Dan
gebruikt het alleen gewone letters en tekens.

### De kleuren kloppen niet

Zet in Instellingen, Weergave **Kleurdiepte** op 256 of 16 kleuren. Het spel werkt ook met 16 kleuren. We hebben het niet
getest in een terminal zonder kleur.

### Hoe verander ik de taal?

Klik op de vlag linksboven in het hoofdmenu, of gebruik Instellingen. De taal verandert meteen.

## Spellen {#deals}

### Hoe speel ik hetzelfde spel opnieuw, of stuur ik het naar iemand anders?

Elk spel heeft een nummer, de **seed**. Druk tijdens een spel op `c` om het te kopiëren. De ander kiest **Nieuw spel
met seed**
in het hoofdmenu, kiest hetzelfde spel en typt het nummer. Dan zijn de kaarten op elke computer hetzelfde. Heb je de
regels in
Instellingen veranderd, dan moet de ander dat op dezelfde manier doen.

Om een van je oude spellen opnieuw te spelen, kies je **Nieuw spel met seed** en daarna **Gespeelde seeds**, of zoek
het op in
Statistieken.

### Wat betekent „winbaar”?

De oplosser heeft een manier gevonden om het spel te winnen, zet voor zet. Hij kent elke kaart, ook de dichte, dus een
winbaar
spel kan toch moeilijk zijn voor een speler die ze niet ziet.

### Hoe krijg ik alleen winbare spellen?

Druk op `w` in de spellenlijst, of zet **Alleen winbare spellen** aan in Instellingen, Regels. Tijdens een spel zegt `w`
of dit spel vanaf het begin te winnen was, en of je nu nog kunt winnen.

### Waarom staat er soms „onbeslist”?

Sommige spellen zijn te moeilijk om in een redelijke tijd te controleren. „Onbeslist” betekent dat niemand het weet, niet dat
het spel verloren is. Voor La Belle Lucie bestaat die controle niet.

### Spelen hints vals?

Nee, tenzij je dat toestaat. Een hint (`h`) weet alleen wat je kunt zien. **Hints gebruiken** in Instellingen, Spel bepaalt
of een hint elke
kaart kent, of alleen de regels. De toets `b` toont een winnende zet en kijkt altijd naar de dichte kaarten.

## Jouw gegevens

### Waar staan mijn spellen en instellingen? {#files}

In één map op je computer:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Zonder installeren, op elk systeem:** de map `data` naast het spel

### Hoe verplaats ik mijn spellen naar een andere computer?

Sluit het spel op beide computers en kopieer daarna de hele map.

### Hoe verwijder ik mijn statistieken?

Kies **Geschiedenis en statistieken wissen** in Instellingen, Systeem. Een spel dat je niet hebt afgemaakt, blijft bewaard.
