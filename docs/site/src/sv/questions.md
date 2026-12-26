# Frågor

## Installera, uppdatera och ta bort

### Hur installerar, uppdaterar eller tar jag bort spelet?

På [nedladdningssidan](install.md) finns stegen för Windows, Mac och Linux.

### Windows eller macOS varnar mig för filen. Är den säker?

Varningen visas eftersom filen inte är signerad: ett certifikat kostar pengar och spelet är gratis. För att vara säker
på att din
fil är den vi publicerade, jämför den med listan över kontrollsummor på [nedladdningssidan](install.md#good-to-know). Hela
[källkoden](https://github.com/beoArcha/oXyFlow.Solitaire) är offentlig.

### Varför finns det inget ljud på Linux?

Versionen utan installation har inget ljud. Installera paketet `.deb` eller `.rpm` i stället. Det finns inte heller
något ljud över en fjärranslutning (SSH).

### Behöver spelet internet?

Nej. Det ansluter aldrig till något, och det finns ingen reklam och inget konto.

## Fönstret

### Det står ”Terminalen är för liten”

Spelet behöver 100 kolumner och 30 rader. Gör fönstret större, eller gör texten mindre med <kbd>Ctrl</kbd>+<kbd>-</kbd> (på
en Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Jag ser rutor eller frågetecken i stället för kortsymboler

Ditt typsnitt saknar dessa tecken. I Inställningar, Utseende, ställ in **Symboler** till **ASCII**, eller starta spelet
med `oxysol --ascii`. Då
använder det bara vanliga bokstäver och tecken.

### Färgerna ser fel ut

I Inställningar, Utseende, ställ in **Färgdjup** till 256 eller 16 färger. Spelet fungerar också med 16 färger. Vi har inte
testat det i en terminal utan någon färg alls.

### Hur ändrar jag språket?

Klicka på flaggan i det övre vänstra hörnet av huvudmenyn, eller använd Inställningar. Språket ändras direkt.

## Givar {#deals}

### Hur spelar jag om samma giv, eller skickar den till någon?

Varje giv har ett nummer, **seeden**. Tryck på `c` under ett spel för att kopiera den. Den andra personen väljer
**Nytt spel från seed** i
huvudmenyn, väljer samma spel och skriver numret. Då blir korten desamma på alla datorer. Om du har ändrat reglerna i
Inställningar måste den andra personen ändra dem på samma sätt.

För att spela om en av dina gamla givar, välj **Nytt spel från seed** och sedan **Spelade seedar**, eller hitta den i
Statistik.

### Vad betyder ”lösbar”?

Spelet har hittat ett sätt att vinna given, drag för drag. Det känner till varje kort, även de dolda, så en lösbar giv kan
fortfarande vara svår för den som inte ser dem.

### Hur får jag bara lösbara givar?

Tryck på `w` i spellistan, eller slå på **Bara lösbara givar** i Inställningar, Regler. Under ett spel berättar `w` om
given gick att vinna från början och om du fortfarande kan vinna.

### Varför står det ibland ”inte avgjord”?

Vissa givar är för svåra att kontrollera inom rimlig tid. ”Inte avgjord” betyder att svaret inte är känt, inte att
given är förlorad. För La Belle Lucie finns ingen sådan kontroll.

### Fuskar tipsen?

Nej, om du inte tillåter det. Ett tips (`h`) vet bara vad du kan se. **Tips får använda** i Inställningar, Spel låter
det känna till
varje kort, eller bara reglerna. Tangenten `b` visar ett vinnande drag och tittar alltid på de dolda korten.

## Dina uppgifter

### Var finns mina spel och inställningar? {#files}

I en mapp på din dator:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Utan installation, på alla system:** mappen `data` bredvid spelet

### Hur flyttar jag mina spel till en annan dator?

Stäng spelet på båda datorerna, kopiera sedan hela mappen.

### Hur tar jag bort min statistik?

Välj **Rensa historik och statistik** i Inställningar, System. Ett spel du inte har avslutat finns kvar.
