[English](../features.md) · [Polski](../pl/features.md) · [Deutsch](../de/features.md) · [Español](../es/features.md) · [Français](../fr/features.md) · [Italiano](../it/features.md) · **Nederlands** · [Português (Brasil)](../pt-br/features.md) · [Українська](../uk/features.md)

# Functies

## Spellen

Drieëntwintig spellen in tien families, één programma, één set toetsen:

- **Klondike**: 1 of 3 kaarten trekken.
- **Spider**: 1, 2 of 4 kleuren.
- **FreeCell-familie**: FreeCell, Baker's Game, Eight Off en Seahaven Towers.
- **Piramide**: ontspannen of klassiek.
- **Yukon-familie**: Yukon, Russisch solitair, Alaska, Moosehide en Australisch.
- **Schorpioen-familie**: Schorpioen, Wesp en Drie blinde muizen.
- **Golf**: ruim zeven kolommen op de aflegstapel op, steeds één rang hoger of lager.
- **TriPeaks**: ruim drie pieken op de aflegstapel op, steeds één rang hoger of lager.
- **Canfield**: bouw vier basissen op vanaf een startrang; een reserve van 13 kaarten vult lege kolommen.
- **La Belle Lucie**: bouw achttien open waaiers aflopend per kleur, met twee herdelingen.

Het spelmenu zet de spellen onder familiekoppen die je kunt in- en uitvouwen, geeft de populaire spellen een ster, houdt
je favorieten in een eigen lijst en vindt een spel terwijl je de naam typt. De regels van elk spel staan in het
helpvenster (`i`, "Spelregels") en in meer detail in de
[wiki](https://github.com/beoArcha/oXyFlow.Solitaire/tree/main/docs/wiki/rules) (in het Engels).

### Regelopties

Tien rijen in Instellingen, tabblad Spel, veranderen de regels van het volgende spel: Klondike: doorgangen stapel
(Onbeperkt, 3 of 1) en Klondike: lege kolom (Alleen Heer of Elke kaart), de deelregel van Spider (Eerst kolommen vullen
of Ook met lege kolom), de vrije cellen van FreeCell (1 tot 4, voor FreeCell en Baker's Game), Golf: Heer en Aas, Golf:
op een Heer, TriPeaks: Heer en Aas, Canfield: kaarten trekken, Canfield: kolommen verplaatsen en La Belle Lucie: merci.
Een gewijzigde regel is op het speelveld te zien. De zoektocht naar winbare verdelingen en de winbaarheidscontrole
werken met elke regeloptie; de geselecteerde verdelingen zijn beoordeeld voor de standaardregels.

## Verdelingen: seeds, winbare verdelingen en moeilijkheid

Elke verdeling heeft een **seed**. Kopieer die met `c` om de verdeling opnieuw te spelen of te delen.

- **Alleen winbare verdelingen.** Een nieuw spel kan wachten op een verdeling waarvan de ingebouwde oplosser heeft
  bewezen dat hij winbaar is. De oplosser kent elke kaart, dus "winbaar" betekent dat de verdeling te winnen is, niet
  dat hij makkelijk is. Zet dit aan of uit met `w` in het spelmenu of in Instellingen, op het tabblad Spel. Het spelmenu
  markeert elk spel zonder deze zoekfunctie.
- **Is het winbaar?** Tijdens een spel stelt `w` de oplosser twee vragen tegelijk en toont beide antwoorden op het
  speelveld: of deze verdeling te winnen is (`Dit spel:`) en of hij vanaf jouw plek nog te winnen is (`Vanaf hier:`).
  Elk antwoord is winbaar, onwinbaar of onbekend, met een teken én een kleur.
- **Nieuw spel met seed.** Kies eerst het spel en dan waar de seed vandaan komt: typ er een, kies een van de
  verdelingen die je al hebt gespeeld (de nieuwste eerst, met resultaat en tijd), laat het spel er willekeurig een
  kiezen, of neem een van de **geselecteerde verdelingen**.
- **Vijf moeilijkheidsniveaus.** Elk spel behalve La Belle Lucie biedt voor elk niveau drie geselecteerde
  verdelingen, van heel makkelijk tot heel moeilijk. Alle zijn bewezen winbaar. De niveaus komen uit metingen: hoeveel
  werk de oplosser nodig had, hoe lang de winnende lijn is en of het alleen volgen van de hints de verdeling wint.

Winbare verdelingen, de winbaarheidscontrole en de geselecteerde verdelingen werken in elk spel, behalve in
La Belle Lucie.

## Hulp tijdens het spelen

- **Gidspaneel** (`g`): de spelgegevens, het doel, de toetsen (met een markering bij wat nu werkt) en de muisgebaren.
  Vanaf 130 kolommen staat het naast het speelveld, met bovenaan een knop **Nieuw spel**; op smallere terminals opent
  het in een venster.
- **Zettenpaneel** (`v`): de acties van het spel met hun toetsen, gemarkeerd wanneer ze nu werken, en de reden wanneer
  ze dat niet doen (als de hoogte het toelaat, of in het eigen venster). De stapelactie heet hier en in de gids "Stapel
  draaien", en in de regel `Actie:` onder het speelveld "omdraaien".
- **Hints** (`h`): het spel markeert een zet op het speelveld en noemt die. Standaard gebruiken hints alleen wat de
  speler kan zien; **Hintkennis** kan volledige kennis toestaan. **Beste zet (dicht)** (`b`) is de winnende zet die de
  oplosser vindt: hij kijkt naar dichte kaarten en telt als een hint.
- **Snelle zetten**: `a` stuurt de kaarten onder de cursor naar hun beste doel, `e` doet hetzelfde voor de bovenste kaart
  van de aflegstapel vanaf elke plek op het speelveld, en een dubbelklik werkt als `a`. Snelle zetten kun je uitzetten
  in Instellingen of in de snelle opties (`o`) als je elke kaart liever zelf neerlegt.
- **Aflegtoets (`e`)**: Automatisch (het beste doel, zoals hierboven), Halfautomatisch (op de stapel onder de cursor,
  als die de kaart aanneemt) of Uit. Je stelt hem in bij Instellingen, op het tabblad Spel, en in de snelle opties.
- **Automatisch voltooien**: zodra de winst zeker is, worden de resterende zetten voor je gespeeld. Je kunt het
  uitzetten; `f` rondt het spel dan af zodra de winst zeker is.
- **Geen zetten meer**: wanneer een spel geen geldige zet meer heeft, biedt een venster ongedaan maken, opnieuw
  starten en een nieuw spel. Je kunt het uitzetten in Instellingen, op het tabblad Spel, en in de snelle opties;
  het bord zegt dan dat dit spel niet meer te winnen is en noemt die toetsen, en een hint (`h`) opent het venster.
- **Ongedaan maken en opnieuw** (`u`, `r`), met een optie om zonder ongedaan maken te spelen.
- **Spel exporteren** (`x`): slaat het spel dat je speelt op als een bestand dat een mens of een AI kan lezen, in de
  map `snapshots` naast het opgeslagen spel. De regel onder het speelveld noemt het bestand. De weergave en het
  formaat kies je in Instellingen, op het tabblad Spel. De weergave Speler bevat alleen wat je op tafel ziet; Volledig
  bevat ook de dichte kaarten, de stapel op volgorde, de seed en alle zetten. Het formaat is JSON of TOML, met dezelfde
  gegevens.

## Toetsenbord en muis

Elke actie werkt met het toetsenbord en met de muis. Klik op een kaart om die op te pakken en op een doel om die neer te
leggen, dubbelklik voor een snelle zet, sleep een kaart naar zijn doel en klik met de rechtermuisknop om hem terug te
leggen. Voetteksten en knoppen zoals Nieuw spel of Sluiten tonen hun toets, en het actieve tabblad van een venster ziet
er nooit uit als de knop met focus. Het helpvenster (`?`) toont elke toets; het kan ook aan de zijkant van het scherm
vastgezet blijven (`d`). `q` vraagt of je wilt afsluiten, op elk scherm.

## Instellingen

Instellingen heeft vijf tabbladen:

- **Populair** opent als eerste en bundelt de instellingen die het vaakst worden gewijzigd: taal, thema,
  slechtziendheid, kaartgrootte, voorkantstijl, geluid, muziek en automatisch voltooien.
- **Kaarten** bevat alles over de kaarten: de stijl van de voorkant en de achterkant, de kleur van de voorkant, het
  vierkleurendek, de kleur van de achterkant, de kaartgrootte, de tafel, het auragebied en de doelmarkeringen.
- **Scherm** bevat alles over het venster: taal, slechtziendheid, thema, kleurenzicht, interfacegrootte, minder beweging,
  symbolen, kleurdiepte, volledig scherm en venstergrootte, het oXySol-lettertype, het lettertype met zijn grootte, en de
  procesprioriteit.
- **Geluid** bevat de klankkleur, het totale geluid, een schakelaar en een niveau voor muziek, spel-, winst- en
  menugeluiden, de muziekgenres, waar muziek speelt, of muziek bij winst dempt, en de winstvieringen. De klankkleur
  verandert hoe elk effect en elk stuk klinkt; de genres kiezen welke stukken spelen. De knop aan het eind van een rij
  speelt een fragment en een tweede klik stopt het; `p` doet hetzelfde voor de gekozen rij.
- **Spel** bevat de hulpmiddelen: het gidspaneel en het zettenpaneel, automatisch voltooien, snelle zet, de aflegtoets,
  het dialog geen zetten, hintkennis, stapelgeheugen, alleen winbare spellen, de weergave en het formaat van het geëxporteerde spel, de tien
  [regelopties](#regelopties) en het wissen van geschiedenis en statistieken.

Een voorbeeld naast de lijst toont een wijziging voordat je die bewaart, op Populair, Kaarten en Scherm. De lijst
blijft staan terwijl je een waarde wijzigt. Geluid en Spel hebben geen voorbeeld en centreren hun lijst.

## Kaarten en tafel

- **Negen voorkantstijlen**: Internationaal, Frans, Duits, Italiaans, Spaans, Portugees, Zwitsers, Hongaars en Russisch, elk met
  zijn eigen kleurtekens of hofkaartletters.
- **Twee achterkantstijlen** (Rooster en Ornament) en de **kleur van de achterkant** uit het thema, Monokai of Dracula.
- **Kleur van de voorkant**: die van het thema, wit, ivoor, lichtgrijs of donker.
- **Tafelkleur**: die van het thema, groen laken, blauw, rood, grijs, bruin of zwart. **Tafelstructuur**: effen, vilt of
  gelijnd.
- **Kaartgrootte**: maak de kaarten groter met `]` en kleiner met `[`; `0` keert terug naar de automatische grootte die
  in het venster past. Lange kolommen sluiten dichter op elkaar zodat hun laatste kaart altijd volledig zichtbaar
  blijft, en de kaarten worden pas kleiner als dat niet genoeg is.

## Thema's en toegankelijkheid

Zeven thema's: **Donker** en **Licht** voor het dagelijks spel, **Hoog contrast** voor slechtziendheid, **Monokai**,
**Dracula**, **Nord** en **Gruvbox**. Elk thema staat hieronder in dezelfde positie.

![Het thema Donker](../img/nl/theme-dark.svg)

![Het thema Licht](../img/nl/theme-light.svg)

![Het thema Hoog contrast](../img/nl/theme-high-contrast.svg)

![Het thema Monokai](../img/nl/theme-monokai.svg)

![Het thema Dracula](../img/nl/theme-dracula.svg)

![Het thema Nord](../img/nl/theme-nord.svg)

![Het thema Gruvbox](../img/nl/theme-gruvbox.svg)

- **Slechtziendheid.** Eén schakelaar, aangeboden bij de eerste start en in Instellingen: tekstcontrast van minstens 7:1
  in elk thema, de grootste kaarten die passen, een dikke aura, vette rang en kleurteken, grotere focus- en
  doelmarkeringen, en in de klassieke Windows-console een groter lettertype. Elk onderdeel blijft apart instelbaar, en
  de modus uitzetten herstelt je eerdere instellingen.
- **Kleurenzicht.** Modi voor protanopie, deuteranopie, tritanopie en monochroom veranderen de kleuren zodat wat je uit
  elkaar moet houden, uit elkaar blijft. Het **vierkleurendek** geeft elke kaartkleur een eigen tint: schoppen zwart,
  harten rood, ruiten blauw en klaveren groen.
- **Kleur is nooit het enige signaal.** De kleuren staan als tekens (♠ ♥ ♦ ♣) naast de rang, het item met focus heeft
  een symbool, opgepakte kaarten en doelen hebben hun eigen markeringen, winbaarheidsresultaten dragen √, × of ?, en
  twee regels onder het speelveld zeggen in woorden waar de cursor staat (`Nu:`) en wat je daar kunt doen (`Actie:`). De
  [toegankelijkheidspagina](https://github.com/beoArcha/oXyFlow.Solitaire/blob/main/docs/wiki/accessibility.md) van de
  wiki heeft de details.

## Statistieken

Het statistiekenscherm toont de resultaten per spel (overwinningen, reeksen, beste tijd en minste zetten) en een
geschiedenis van elke verdeling, de nieuwste eerst en in je lokale tijd. Vanuit de geschiedenis kun je een seed opnieuw
spelen, hem kopiëren, of de oplosser laten controleren of een verdeling winbaar was.

## Prestaties

Er zijn 23 prestaties te behalen: het eerste spel, de eerste winst, de eerste herstart, winst na herstart, tien keer
winnen, een variant van elke familie winnen, elke variant starten, overwinningen op rij en in totaal, en een winst zonder
hints of ongedaan maken. Als je er een behaalt, verschijnt een paar seconden onderaan het scherm een melding met het pictogram en de naam, en de nieuwste staat in de rechterbovenhoek van het hoofdmenu en het speelveld wanneer er ruimte is. Het scherm
Prestaties in het hoofdmenu somt ze alle op met de voorwaarde en de datum waarop je ze hebt behaald; een prestatie die je
nog niet hebt, toont `·` en "Nog niet", zodat het verschil niet van kleur afhangt.

## Windows-console

Op Windows hoort bij een spel dat je met een dubbelklik of met `oxysol -n` start, een eigen consolevenster. Het opent
standaard op volledig scherm, en in venstermodus kies je de grootte in Instellingen: Klein (130x40), Gemiddeld (195x60)
of Groot (260x80). Een spel dat in een al geopende console start, laat die console zoals hij is. In de klassieke
Windows-console veranderen Ctrl+Plus, Ctrl+Min en Ctrl+0 de lettergrootte van de console; andere terminals zoomen met hun
eigen toetsen.

## Talen

Het spel is beschikbaar in negen talen: Engels, Pools, Duits, Spaans, Frans, Italiaans, Nederlands, Braziliaans Portugees
en Oekraïens. Kies er een met de vlaggenkiezer linksboven in het hoofdmenu, of in Instellingen; de keuze geldt meteen.
Deze website is in dezelfde negen talen beschikbaar.

## Wat het nog niet is

oXySol is een voorlopige versie. Reken op ruwe randjes en meld ze in de
[issuetracker](https://github.com/beoArcha/oXyFlow.Solitaire/issues).
