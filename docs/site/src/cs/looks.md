# Karty, motivy a zvuk

Všechno na této stránce najdete v **Nastavení**. Karta **Oblíbené** shromažďuje to, co lidé mění nejčastěji. Na kartách
s obrázky náhled ukáže, jak vaše volba vypadá.

Každá změna platí hned a hned se také uloží. Značka `•` stojí u každého nastavení, které jste změnili. Výchozí hodnotu
vrátíte, když na daném řádku stisknete <kbd>Backspace</kbd> nebo na značku kliknete. **Obnovit všechna nastavení na výchozí** na kartě **Systém**
to udělá se všemi najednou; zůstanou jazyk, slabý zrak, oblíbené hry, statistiky, úspěchy a uložená hra.

## Karty

- **Devět stylů líce:** mezinárodní, francouzský, německý, italský, španělský, portugalský, švýcarský, maďarský a
  ruský, každý s vlastními znaky barev nebo písmeny na klucích, dámách a králích.
- **Pět stylů rubu:** Mřížka, Karneval, Ornament, Sněhuláci a Milostné dopisy. **Barva rubu** je samostatná volba.
- **Barva líce:** podle motivu, bílá, slonovinová, světle šedá nebo tmavá.
- **Čtyřbarevný balíček:** piky černé, srdce červená, káry modré a kříže zelené.
- **Velikost karet:** `]` karty zvětší, `[` je zmenší a `0` nechá hru zvolit velikost, která se do okna vejde.
- **Stůl:** jeho barva (podle motivu, zelená plst, modrá, červená, šedá, hnědá nebo černá) a textura (prostá, plst
  nebo linkovaná).

## Motivy

Motiv je sada barev pro celou hru. Je jich patnáct: Tmavý, Světlý, Vysoký kontrast, Monokai, Dracula, Nord,
Gruvbox, Sněžné svátky, Silvestrovská noc, Tokyo Night, Miamský den, Rio ve dne, Benátky v noci, Zahrada růží a Bonboniéra. Všechny najdete na stránce
[Obrázky](gallery.md#themes).

Můžete si udělat i vlastní motiv: vložte soubor s názvem `theme.toml` do
[složky hry](questions.md#files). Pak se objeví v seznamu jako **Vlastní**, pokud se jeho barvy dají snadno přečíst.

## Písmo karet {#card-font}

Hra nepotřebuje žádné zvláštní písmo. Pokud chcete jemnější obrázky karet, má vlastní dvě písma: **oXySol Mono**, celé
písmo pro terminál, který má jen jedno písmo, a **oXySol Symbols**, jen obrázky karet, které se vloží za písmo, které už
máte.

1. **Nainstalujte písma.** Pokud jste hru instalovali, je to hotové. Pokud ji používáte bez instalace, otevřete složku
   `fonts` vedle hry a nainstalujte soubory `oXySolMono-Regular.ttf` a `oXySolSymbols-Regular.ttf`.
2. **Nastavte je v terminálu.** V klasické konzoli Windows nastavte v Nastavení na kartě Vzhled **Písmo oXySol** na
   Zapnuto; používá `oXySol Mono`. V každém jiném terminálu buď vyberte `oXySol Mono` jako celé písmo, nebo nechte své
   písmo a přidejte za něj `oXySol Symbols`.
3. **Nastavte Symboly na Písmo oXySol** v Nastavení na kartě Vzhled. Hra ukáže několik znaků karet a zeptá se, jestli vypadají správně.
   Pokud odpovíte Ne, nic se nezmění.

## Zvuk a hudba

Karta **Zvuk** má přepínač a hlasitost pro hudbu ve hře, hudbu v nabídce, hudbu při výhře a efekty a navíc
maximální hlasitost pro všechno dohromady.

- **Styl zvuku:** Měkký nebo Retro. Mění, jak zní každý zvuk a každá skladba.
- **Hudba:** Jazz, Pop, Electro, Klidná, Zimní svátky a Karneval. Poslední dva žánry patří k [sezoně](#seasons) a jsou
  vypnuté, dokud je nezapnete.
- **Oslava výhry:** Víření bubnů, Trubky, Zimní svátky, Karneval nebo Náhodná.
- **Okno přehrávače:** poslechněte si každou skladbu celou, přetáčejte ji, změňte její rychlost a nastavte ekvalizér.

V linuxové verzi bez instalace není zvuk, ani když hrajete přes vzdálené připojení (SSH).

## Sezony {#seasons}

Sezona hru na pár týdnů oblékne: společně se změní motiv, rub karet, hudba a oslava výhry. Každá sezona je vypnutá,
dokud ji nezapnete. Když začnou její dny, hlavní nabídka se vás zeptá. V nastavení na kartě Sezony ji můžete zapnout a
vypnout kdykoli, nebo ji nechat začínat a končit samu. Když se vypne, vrátí se vaše vlastní volby.

- **Zimní svátky**, 7. prosince – 6. ledna: sníh, koledy a půlnoční ohňostroj.
- **Karneval**, 28. ledna – 10. února: bubny z Ria de Janeira a masky z Benátek.
