# Dutch Glossary (nl-NL)

Dutch texts in oXySol must use this glossary for consistency.

| English | Dutch | Notes |
|---|---|---|
| deal (A), one arrangement | spel | Een spel met een seed; `Winbaar` betekent dat het te winnen is; de locale gebruikt nog `Partijen` en `partij` in `menu.toml`: `menu.seed.played_prompt`, `menu.seed.played_none`, `menu.seed.history_unreadable` |
| deal (B), to deal | delen / delen | Kaarten uitdelen, ook een nieuwe rij in Spider |
| winnable | winbaar | Bewijsbaar winbaar; statistieken: `Winbaar` |
| solitaire (a game) | solitair | Genrenaam; de locale gebruikt nog `solitaire` in `common.toml`: `common.tagline` en `cli.toml`: `cli.help` |
| foundation | basis | Doelstapels van aas tot koning per kleur (Meervoud: basissen; Kop: `Basis {number}`) |
| tableau / column | kolom | Speelkolommen op het bord (Meervoud: kolommen) |
| stock | stapel | Trekstapel / voorraadkaarten; de locale gebruikt nog `voorraad` in `board.toml`: `board.guide.winnable_note` en `rules.toml`: `rules.yukon.layout_6`; hetzelfde woord `stapel` dient ook voor `pile (generic)` |
| turn the stock | omdraaien | De stapel omdraaien (`stapel omdraaien`) |
| waste | aflegstapel | Open kaarten getrokken van de stapel |
| free cell | vrije cel | Tijdelijk vak in FreeCell (Meervoud: vrije cellen) |
| reserve | reserve | Reserveplaatsen in Drie blinde muizen (Bordnaam: `Reserve {number}`, kort: `R{number}`); de locale gebruikt nog `reserveplaats` in `rules.toml`: `rules.scorpion.layout_4`, `rules.scorpion.moves_6` |
| run | reeks | Geordende kaartenreeks |
| run size | selectiegrootte | Aantal kaarten dat samen bewogen wordt (`+/-: selectiegrootte`) |
| pile (generic) | stapel | Elke hoop op het bord (`board.moves.reason.target_rejects`: `Deze stapel weigert hem`); hetzelfde woord als voor `stock` |
| restart (a game) | opnieuw / herstart | Spel opnieuw starten (Header: `Herstart: {count}`, Knop: `Opnieuw starten`, Actie: `Shift+R: opnieuw`); hetzelfde woord `opnieuw` dient ook voor `redo` (`board.action.redo` = `{key}: opnieuw`) |
| win without a restart | zonder herstart | Statistiekenkolom: `Geen herstart` |
| no undo | geen onged. | Bord-header: `Geen onged.` (Statistieken: `zonder ongedaan maken`) |
| win rate | Winst % | Statistiekenkolom |
| best time | Beste tijd | Statistiekenkolom: `Snelste` |
| fewest moves | Min. zetten | Statistiekenkolom, verkort vanwege 100 kolommen breedte |
| unknown (solvable?) | onbekend | Oplosbaarheid niet gecontroleerd of onbeslisbaar: `Winbaar: onbekend`; Legenda `? onbekend`; de locale gebruikt nog `onbeslist` in `board.toml`: `board.status.winnable_deal_unknown`, `board.status.winnable_here_unknown` |
| not checked | ongecontroleerd | Oplosbaarheid niet gecontroleerd: `- ongecontroleerd` |
| Page Up / Page Down | PgUp/PgDn | Toetsen in voetteksten: `Omhoog/Omlaag/PgUp/PgDn: scrollen` |
| rejected move | Ongeldige zet: … | Prefix voor alle `board.error.*`; hele melding maximaal 40 tekens |
| hints and help | hints en hulp | Groep in Instellingen |
| goal | speldoel | Kop in de gids en de regels |
| target | doel | Plek waar een gepakte kaart heen kan |
| help | hulp | Venster met toetsen en regels; de hint is een zetaanbeveling; de locale gebruikt nog `Help` in `menu.toml`: `menu.help`, `help.toml`: `help.action.help`, `common.toml`: `common.dialog.help_title` |
| Settings (the screen) | Instellingen | Scherm van de instellingen |
| target marks | doelmarkeringen | Markeringen van geldige doelvakken |
| quick options | snelle opties | Optiepaneel tijdens het spel |
| face-up / face-down | open / dicht | Kaartstatus; dichte kaart; de locale gebruikt nog `gedekt` in `board.toml`: `board.guide.winnable_note` |
| pick up / drop / put back | pakken / neerleggen / terugleggen | Kaartacties; de locale gebruikt ook `leggen` in `board.toml`: `board.guide.select` |
| undo / redo | ongedaan maken / opnieuw | Zetten terugdraaien of opnieuw uitvoeren |
| move (noun) | zet | Eén kaartzet (Meervoud: zetten; `Zetten: {moves}`) |
| draw | trekken | Kaart van de stapel trekken (`1 kaart trekken`, `trekzet`); in `rules.toml`: `rules.control.stock` staat nog `Draai een kaart van de stapel om.` |
| seed | seed | Willekeurige getalwaarde voor de verdeling |
| hint | hint | Zetaanbeveling (QA-R6-44: blijft Hint) |
| quick move | snelle zet | Direct naar beste doel verplaatsen |
| suit | kleur | Een van de vier kaartkleuren (klaveren, ruiten, harten, schoppen); hofkaarten: boer, vrouw, koning; aas; hetzelfde woord `kleur` dient ook voor `color`; de locale gebruikt ook `kaartkleur` in `rules.toml`: `rules.yukon.layout_3`, `rules.yukon.layout_4`, `rules.yukon.layout_5`, `rules.yukon.layout_6` |
| rank | rang | De waarde van een kaart: `één rang hoger of lager`; Canfield: `startrang` |
| color (red or black) | kleur | Rood of zwart (`afwisselend in kleur`, `een rode 6 op een zwarte 7`); hetzelfde woord als voor `suit` |
| Spider | Spider | Ongewijzigd |
| Pyramid | Piramide | Vertaald met -e |
| Scorpion | Schorpioen | Nederlandse naam van het dier en het spel |
| Wasp | Wesp | Nederlandse naam van het dier en het spel |
| Three Blind Mice | Drie blinde muizen | Vertaald, zoals in andere talen |
| Russian Solitaire | Russisch solitair | Naam van de variant (`common.variant.yukon_russian`); in de regels ook `Russisch solitair` |
| Australian | Australisch | Bijvoeglijk naamwoord alleen, zoals in andere talen; in de regels `Australisch solitair` (`rules.yukon.layout_6`) |
| Klondike | Klondike | Ongewijzigd |
| FreeCell | FreeCell | Ongewijzigd |
| Baker's Game | Baker's Game | Ongewijzigde eigennaam, zoals in andere talen |
| Eight Off | Eight Off | Ongewijzigde eigennaam, zoals in andere talen |
| Seahaven Towers | Seahaven Towers | Ongewijzigde eigennaam, zoals in andere talen |
| Yukon | Yukon | Ongewijzigd |
| Alaska | Alaska | Ongewijzigd |
| Moosehide | Moosehide | Ongewijzigd |
| Golf | Golf | Ongewijzigd |
| TriPeaks | TriPeaks | Ongewijzigd |
| Draw 1 / Draw 3 | 1 kaart / 3 kaarten | Trekmodus in Klondike |
| Relaxed / Classic | ontspannen / klassiek | Spelvarianten van Piramide |
| tab (UI) | tab | Tabblad in interface (Toets: Tab) |
| dock (help window) | vastzetten | Helpvenster zijwaarts vastzetten |
| achievement | prestatie | Scherm: `Prestaties`; melding: `Prestatie: {name}` |
| statistics | statistieken | Scherm: `Statistieken` |
| streak | reeks | Statistiekenkolom: `Reeks` (`Beste reeks`); in tekst `winsten op rij`; hetzelfde woord `reeks` dient ook voor `run` |
| assisted | geholpen | Tag in statistieken: `geholpen`; de locale gebruikt nog `Hulp` in `stats.toml`: `stats.summary.assisted` |
| low vision | slechtziendheid | Instelling: `Slechtziendheid`; de locale gebruikt ook `Slechtziendheidsmodus` in `menu.toml`: `menu.low_vision.prompt` |
| guide (panel) | gids | Zijpaneel met hints voor de geselecteerde kaart en toetsen; venstertitel `Gids` (`board.guide.window_title`), instelling `Gidspaneel` (`settings.row.guide_panel`) |
