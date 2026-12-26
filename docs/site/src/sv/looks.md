# Kort, teman och ljud

Allt på den här sidan finns i **Inställningar**. Fliken **Populärt** samlar det som folk ändrar oftast. På flikarna med
bilder visar en förhandsvisning hur ditt val ser ut.

Varje ändring gäller direkt och sparas direkt. Märket `•` står bredvid varje inställning som du har ändrat. Du får tillbaka
standardvärdet genom att trycka på <kbd>Backsteg</kbd> på den raden eller klicka på märket. **Återställ alla inställningar** på fliken
**System** gör det för alla. Språket, nedsatt syn, favoriter, statistik, prestationer och sparat spel finns kvar.

## Kort

- **Nio framsidestilar:** internationell, fransk, tysk, italiensk, spansk, portugisisk, schweizisk, ungersk och rysk,
  var och en med sina egna färgtecken eller bokstäver på knektar, damer och kungar.
- **Tre baksidestilar:** Gitter, Ornament och Snögubbar. **Baksidans färg** är ett eget val.
- **Framsidans färg:** temats färg, vit, elfenben, ljusgrå eller mörk.
- **Kortlek med fyra färger:** svarta spader, röda hjärter, blå ruter och gröna klöver.
- **Kortstorlek:** `]` gör korten större, `[` gör dem mindre och `0` låter spelet välja den storlek som får plats i
  fönstret.
- **Bord:** dess färg (temats egen, grön filt, blå, röd, grå, brun eller svart) och dess struktur (slät, filt eller
  linjerad).

## Teman

Ett tema är en uppsättning färger för hela spelet. Det finns elva: Mörkt, Ljust, Hög kontrast, Monokai, Dracula, Nord,
Gruvbox, Snöiga helger, Fyrverkerikväll, Tokyo Night och Miami-dag. Alla finns i [bilderna](gallery.md#themes).

Du kan också göra ditt eget: lägg en fil med namnet `theme.toml` i
[spelets mapp](questions.md#files). Den visas då i listan som **Eget**, om dess färger är tillräckligt läsbara.

## Typsnittet för korten {#card-font}

Spelet behöver inget särskilt typsnitt. Om du vill ha finare kortbilder har det ett eget typsnitt, **oXySol Mono**.

1. **Installera typsnittet.** Om du installerade spelet är det redan klart. Om du använder det utan installation,
   öppna mappen `fonts`
   bredvid spelet och installera filen `oXySolMono-Regular.ttf`.
2. **Låt din terminal använda det.** I den klassiska Windows-konsolen, ställ in **oXySol-typsnittet** till På i
   Inställningar, Utseende. I valfri
   annan terminal, välj typsnittet `oXySol Mono` i den terminalens inställningar.
3. **Välj det under Symboler** i Inställningar, Utseende. Spelet visar några kortsymboler och frågar om de ser rätt ut. Om
   du svarar Nej ändras ingenting.

## Ljud och musik

Fliken **Ljud** har en omkopplare och en volym för musiken, spelets ljud, vinsten och menyn.

- **Ljudstil:** Mjuk eller Retro. Den ändrar hur varje ljud och varje musikstycke spelas.
- **Musik:** jazz, pop, elektro, lugn och vinterhelger. Styckena för vinterhelgerna är vintersånger och är avstängda
  tills du slår på dem. Musiken spelas bara
  under ett spel, eller också i menyerna.
- **Vinstfirande:** en trumvirvel, trumpeter, vinterhelger eller ett slumpmässigt val.
- **Spelarfönster:** lyssna på varje stycke i sin helhet.

Det finns inget ljud i Linux-versionen utan installation, eller när du spelar över en fjärranslutning (SSH).
