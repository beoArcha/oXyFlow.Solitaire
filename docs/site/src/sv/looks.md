# Kort, teman och ljud

Allt på den här sidan finns i **Inställningar**. Fliken **Populärt** samlar det som folk ändrar oftast. På flikarna med
bilder visar en förhandsvisning hur ditt val ser ut.

Varje ändring gäller direkt och sparas direkt. Märket `•` står bredvid varje inställning som du har ändrat. Du får tillbaka
standardvärdet genom att trycka på <kbd>Backsteg</kbd> på den raden eller klicka på märket. **Återställ alla inställningar** på fliken
**System** gör det för alla. Språket, nedsatt syn, favoriter, statistik, prestationer och sparat spel finns kvar.

## Kort

- **Nio framsidestilar:** internationell, fransk, tysk, italiensk, spansk, portugisisk, schweizisk, ungersk och rysk,
  var och en med sina egna färgtecken eller bokstäver på knektar, damer och kungar.
- **Fem baksidestilar:** Gitter, Karneval, Ornament, Snögubbar och Kärleksbrev. **Baksidans färg** är ett eget val.
- **Framsidans färg:** temats färg, vit, elfenben, ljusgrå eller mörk.
- **Kortlek med fyra färger:** svarta spader, röda hjärter, blå ruter och gröna klöver.
- **Kortstorlek:** `]` gör korten större, `[` gör dem mindre och `0` låter spelet välja den storlek som får plats i
  fönstret.
- **Bord:** dess färg (temats egen, grön filt, blå, röd, grå, brun eller svart) och dess struktur (slät, filt eller
  linjerad).

## Teman

Ett tema är en uppsättning färger för hela spelet. Det finns femton: Mörkt, Ljust, Hög kontrast, Monokai, Dracula, Nord,
Gruvbox, Snöiga helger, Fyrverkerikväll, Tokyo Night, Miami-dag, Rio på dagen, Venedig på natten, Rosenträdgård och Chokladask. Alla finns i [bilderna](gallery.md#themes).

Du kan också göra ditt eget: lägg en fil med namnet `theme.toml` i
[spelets mapp](questions.md#files). Den visas då i listan som **Eget**, om dess färger är tillräckligt läsbara.

## Typsnittet för korten {#card-font}

Spelet behöver inget särskilt typsnitt. Om du vill ha finare kortbilder har det två typsnitt: **oXySol Mono**, ett helt
typsnitt för en terminal som bara har ett typsnitt, och **oXySol Symbols**, bara kortbilderna, att lägga bakom ett
typsnitt du redan har.

1. **Installera typsnitten.** Om du installerade spelet är det redan klart. Om du använder det utan installation, öppna
   mappen `fonts` bredvid spelet och installera filerna `oXySolMono-Regular.ttf` och `oXySolSymbols-Regular.ttf`.
2. **Låt din terminal använda dem.** I den klassiska Windows-konsolen, ställ in **oXySol-typsnittet** till På i
   Inställningar, Utseende; den använder `oXySol Mono`. I valfri annan terminal väljer du `oXySol Mono` som helt
   typsnitt, eller behåller ditt typsnitt och lägger `oXySol Symbols` bakom det.
3. **Ställ in Symboler på oXySol-typsnitt** i Inställningar, Utseende. Spelet visar några kortsymboler och frågar om de ser rätt ut. Om du
   svarar Nej ändras ingenting.

## Ljud och musik

Fliken **Ljud** har en omkopplare och en volym för spelmusiken, menymusiken, vinstmusiken och
effekterna, och dessutom en maxvolym som gäller för allt.

- **Ljudstil:** Mjuk eller Retro. Den ändrar hur varje ljud och varje musikstycke spelas.
- **Musik:** jazz, pop, elektro, lugn, vinterhelger och karneval. De två sista hör till en [säsong](#seasons) och är
  avstängda tills du slår på dem.
- **Vinstfirande:** en trumvirvel, trumpeter, vinterhelger, karneval eller ett slumpmässigt val.
- **Spelarfönster:** lyssna på varje stycke i sin helhet, spola framåt eller bakåt, ändra hastigheten och
  ställ in equalizern.

Det finns inget ljud i Linux-versionen utan installation, eller när du spelar över en fjärranslutning (SSH).

## Säsonger {#seasons}

En säsong klär spelet i några veckor: temat, kortbaksidan, musiken och vinstfirandet byts tillsammans. Varje säsong är
av tills du slår på den. När dess dagar börjar frågar huvudmenyn dig. I Inställningar, Säsonger, kan du slå på och av
den vilken dag som helst, eller låta den börja och sluta av sig själv. När den slås av kommer dina egna val tillbaka.

- **Vinterhelger**, 7 december – 6 januari: snö, julsånger och fyrverkeri vid midnatt.
- **Karneval**, 28 januari – 10 februari: trummorna från Rio de Janeiro och maskerna från Venedig.
