# Otázky a odpovědi

## Instalace, aktualizace a odstranění

### Jak hru nainstalovat, aktualizovat nebo odstranit?

Na [stránce ke stažení](install.md) jsou kroky pro Windows, Mac a Linux.

### Windows nebo macOS varuje před souborem. Je to bezpečné?

Upozornění se objeví, protože soubor není podepsaný: certifikát stojí peníze a hra je zdarma. Abyste měli jistotu, že
váš soubor je ten, který jsme vydali, porovnejte ho se seznamem kontrolních součtů na [stránce ke
stažení](install.md#good-to-know).
Celý [zdrojový kód](https://github.com/beoArcha/oXyFlow.Solitaire) je veřejný.

### Proč na Linuxu není zvuk?

Verze bez instalace zvuk nemá. Nainstalujte místo toho balíček `.deb` nebo `.rpm`. Zvuk není ani při vzdáleném
připojení (SSH).

### Potřebuje hra internet?

Ne. Nikdy se k ničemu nepřipojuje a nejsou tu žádné reklamy ani účet.

## Okno

### Hra hlásí „Terminál je příliš malý“

Hra potřebuje 100 sloupců a 30 řádků. Zvětšete okno nebo zmenšete text pomocí <kbd>Ctrl</kbd>+<kbd>-</kbd> (na Macu
<kbd>Command</kbd>+<kbd>-</kbd>).

### Místo znaků karet vidím čtverce nebo otazníky

Vašemu písmu tyto znaky chybí. V Nastavení na kartě Vzhled nastavte **Symboly** na **ASCII**, nebo hru spusťte
příkazem `oxysol --ascii`.
Pak bude používat jen obyčejná písmena a znaky.

### Barvy vypadají špatně

V Nastavení na kartě Vzhled nastavte **Barevná hloubka** na 256 barev nebo 16 barev. Hra funguje i s 16 barvami. V
terminálu
bez jakýchkoli barev jsme ji netestovali.

### Jak změním jazyk?

Klikněte na vlajku v levém horním rohu hlavní nabídky nebo použijte Nastavení. Jazyk se změní hned.

## Rozdání {#deals}

### Jak si zahrát stejné rozdání znovu nebo ho poslat někomu dalšímu?

Každé rozdání má číslo, **seed**. Během hry stiskněte `c`, abyste ho zkopírovali. Druhá osoba zvolí v hlavní nabídce
**Nová hra ze seedu**, vybere stejnou hru a napíše číslo. Karty pak budou na každém počítači stejné. Pokud jste
v Nastavení změnili pravidla, druhá osoba je musí změnit stejně.

Chcete-li si zahrát znovu některé ze starých rozdání, zvolte **Nová hra ze seedu** a potom **Odehrané seedy**, nebo ho
najděte na obrazovce Statistiky.

### Co znamená „vyhratelné“?

Hra našla způsob, jak rozdání vyhrát, tah po tahu. Zná každou kartu, i ty zakryté, takže vyhratelné rozdání může být
i tak těžké pro někoho, kdo je nevidí.

### Jak dostanu jen vyhratelná rozdání?

V seznamu her stiskněte `w` nebo v Nastavení na kartě Pravidla zapněte **Jen vyhratelná rozdání**. Během hry `w` řekne, zda
šlo toto rozdání vyhrát od začátku a zda ho můžete vyhrát ještě teď.

### Proč hra někdy hlásí „nelze určit“?

Některá rozdání nejde v rozumném čase zkontrolovat. „Nelze určit“ znamená, že to nikdo neví, a ne že je rozdání
prohrané. La Belle Lucie žádnou takovou kontrolu nemá.

### Podvádějí rady?

Ne, pokud jim to nedovolíte. Rada (`h`) ví jen to, co vidíte. **Rada smí použít** v Nastavení na kartě Hra jí dovolí znát každou
kartu, nebo jen pravidla. Klávesa `b` ukáže vítězný tah a vždy se dívá na zakryté karty.

## Vaše data

### Kde jsou moje hry a nastavení? {#files}

V jedné složce na vašem počítači:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Bez instalace, v každém systému:** složka `data` vedle hry

### Jak přenesu hry na jiný počítač?

Zavřete hru na obou počítačích a potom zkopírujte celou složku.

### Jak smažu své statistiky?

V Nastavení na kartě Systém zvolte **Vymazat historii a statistiky**. Rozehraná hra zůstane zachována.
