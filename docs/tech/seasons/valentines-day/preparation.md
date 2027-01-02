# Valentine's Day: the preparation of the season (O-241, step a)

## Abstract

The season is about love in all its moods, told by old tunes in the styles of today. This document has its dates, its music with the origin of every old melody, its four wins,
the rule that keeps its heart apart from the suit, and the plan of steps b to h. The owner has decided about
everything but one win: the arrow waits for an answer to three new samples. One old print has still to be found, that of *Je te veux*. What is decided stands under [Decisions](#decisions), what is
open under [Questions for the owner](#questions-for-the-owner).

## Contents

- [The custom and the dates](#the-custom-and-the-dates)
- [The days shared with Carnival](#the-days-shared-with-carnival)
- [The music](#the-music)
- [What makes the hard styles](#what-makes-the-hard-styles)
- [The arrow: three samples of bachata](#the-arrow-three-samples-of-bachata)
- [The origin of the melodies](#the-origin-of-the-melodies)
- [What the synthesis can and cannot do](#what-the-synthesis-can-and-cannot-do)
- [The four wins](#the-four-wins)
- [The heart and the suit](#the-heart-and-the-suit)
- [The themes and the card back](#the-themes-and-the-card-back)
- [The pictures that exist](#the-pictures-that-exist)
- [Steps b to h](#steps-b-to-h)
- [Questions for the owner](#questions-for-the-owner)
- [Decisions](#decisions)

## The custom and the dates

**The season lasts from 7 to 14 February.** In India these eight days are Valentine's Week, each with a name of its own, from Rose Day on the 7th to Valentine's Day on the 14th:
[IndiaCSR](https://indiacsr.in/valentines-week-full-list-of-dates-from-rose-day-to-valentines-day/), [Business Today](https://www.businesstoday.in/amp/latest/trends/story/valentines-week-2025-seven-days-of-love-promises-begin-soon-check-whole-valentines-calendar-here-463673-2025-02-06).

The link between the saint's day and love is usually credited to Chaucer, about 1380: [University of North Carolina](https://college.unc.edu/2020/02/chaucer-valentines/),
[Dartmouth](https://home.dartmouth.edu/news/2014/02/happy-valentines-day-thanks-chaucer). Written valentines are known from the 1500s, printed cards from the end of the 18th century:
[History](https://www.history.com/articles/history-of-valentines-day). The legends of the saint and the link to the Lupercalia are disputed, so no text of the game tells them as facts.

## The days shared with Carnival

Carnival is on until 10 February, so the two seasons share four days. This was tried in the game on 2027-01-02 with a stand-in for the season, from 28 January to 15 February:

| Day | What the player meets |
|---|---|
| 7 February | The menu asks about Valentine's Day. After Yes its theme, back and pictures are on top |
| 7 to 10 February | The season turned on last gives the theme, the back and the pictures. By the code, the music and the wins of both are drawn together |
| 11 February | The menu asks to turn Carnival off. The look of Valentine's Day stays |
| 15 February | The menu asks to turn Valentine's Day off. The player's own choices come back |
| First start on 8 February | The menu asks about Carnival, then about Valentine's Day, in the order of the list |

**Nothing is wrong, so no code changes.** One thing matters: the entry stands after Carnival in `SEASONS`. Then Valentine's Day is also on top for a player who starts on the 8th or has both on
Automatic. Step b adds a test for it.

## The music

Romantic classics and folk songs about love, each in a contemporary style (owner, 2027-01-02). The titles come last, when the pieces are accepted. **Accepted** means that the owner has heard the
sample and keeps it. Lengths are those of the samples; the full pieces follow in step e.

| # | Melody | Style | State | Setting of the sample |
|---|---|---|---|---|
| G1 | Schubert, *Ständchen* | salsa romántica | accepted | D minor, 172, 28 s. One bar of 3/4 becomes one of 4/4; brass answers in the two bars between the phrases; the bell enters with the refrain. Bars 19 and 20 are ours |
| G2 | Chopin, *Fantaisie-Impromptu* | liquid drum and bass | accepted | C sharp minor, then D flat major, 174, 28 s. Chopin's printed tempo (half note = 84) is the tempo of the style, so nothing is stretched |
| G3 | Bizet, Habanera from *Carmen* | reggaeton | accepted | 92, 26 s. Bizet's own bass carries the beat |
| G4 | Tchaikovsky, *Romeo and Juliet*, love theme | synth-pop | accepted | D major, 116, 27 s. Octave bass, sixteenths above, Tchaikovsky's own sighing second voice |
| G5 | *À la claire fontaine*, France and Canada | neo-soul | accepted | F major, 88, 27 s. Chords with ninths, late notes, a second voice and a busier beat from the refrain on |
| G6 | *Czerwone jabłuszko*, Poland | soft deep house | accepted | 120, 26 s. The whole tune, twice as long as in the print |
| G7 | *Arirang*, Korea | lo-fi, in its own 3/4 | accepted | 100, 29 s. A second voice from the fifth bar of the tune, another bass figure in each of four bars |
| G8 | *Greensleeves*, England | slow R&B | accepted | 92, 25 s, in its own 6/8 |
| M1 | Satie, *Je te veux* (menu) | city pop | accepted | 104, 25 s. Two bars of 3/4 become one of 4/4 |
| M2 | Liszt, *Liebestraum* no. 3 (menu) | smooth jazz | accepted | 86, 28 s. Straight sixteenths; the lead stands for the saxophone |
| W1 | Beethoven, *Für Elise* (7a), or Tárrega, *Capricho árabe* (7b) | bachata | **open** | 130, 14.8 s, A minor or D minor. See [the arrow](#the-arrow-three-samples-of-bachata) |
| W2 | Tchaikovsky, *Waltz of the Flowers* | rumba flamenca | accepted | 130, 14.8 s. 3/4 becomes 3+3+2 |
| W3 | Mozart, *Canzonetta sull'aria* | Irish jig, 6/8 | accepted | 168, 12.9 s. Two voices answer each other; the last beat is the postmark |
| W4 | Verdi, *Libiamo* from *La traviata* | fast Caribbean zouk | accepted | E flat major, 140, 13.7 s. Two bars of 3/8 become one of 4/4. The first phrase goes straight into the end of the second |

**Out:** Chopin's Étude op. 10 no. 3 as salsa ("neither salsa romántica nor Chopin"), Ravel's *Pavane* ("boring"), Mozart's *Voi che sapete* ("is not a bachata"), Mendelssohn's *Wedding March* (does not
fit its arrangement), *Greensleeves* as UK garage, and the first bachata on *Für Elise* ("I do not hear a bachata, but I hear Für Elise").

Reserve: Fauré, *Après un rêve*; Chopin, Nocturne op. 9 no. 2; Debussy, *La fille aux cheveux de lin*; Schumann, *Träumerei*; Satie, *Gymnopédie* no. 1.

The samples stay below the limits of the preview tool: at most 29 of 32 voices, a peak of 0.95 and 1.8 dB between the two sound styles. The wins pass the sheet rules of `cargo xtask mst check`.

**To watch in the full pieces.** The lead of this work cannot hear the samples; this is what the notes say.

- **G7** uses the tune of 1896, which is not the one the world knows. Somebody who expects that one will not recognize it at once.
- **G5** has many short repeated notes, and the sounds have no slide and no breath, which neo-soul lives on.
- **G1** sings Schubert's notes about twice as fast as he did. That makes it a dance, and takes away some of the longing.

## What makes the hard styles

The lists were made before the sheets; the last column is what a program counted in the finished sheets. Positions are eighths of a bar: 1 is beat one, 4 is the "and" of beat two, 7 is beat four.

**Salsa romántica** (G1)

| Feature | Source | In the sheet |
|---|---|---|
| Piano montuno, a pattern of two bars that fits the clave, half on and half off the beat | [Piano With Jonny](https://pianowithjonny.com/piano-lessons/piano-montunos-the-complete-guide/) | every bar but the last: 1 3 4 6 8, then 2 4 6 8 |
| Most salsa is in the clave 2-3 | [the same](https://pianowithjonny.com/piano-lessons/piano-montunos-the-complete-guide/) | 3 5, then 1 4 7 |
| The bass (tumbao) accents the "and" of two and beat four; beat four is tied over, so beat one is hardly struck | [the same](https://pianowithjonny.com/piano-lessons/piano-montunos-the-complete-guide/) | 19 of 20 bars begin on a tied note |
| The player of the bongo takes the cowbell when the refrain begins | [Wikipedia, *Bongo drum*](https://en.wikipedia.org/wiki/Bongo_drum) | the bell plays in the refrain only |
| Short brass figures that repeat and answer (*moñas*) | [Wikipedia, *Guajeo*](https://en.wikipedia.org/wiki/Guajeo) | between the phrases and in the last bars |
| Congas with open strokes at the end of the bar | general practice, no source opened | 7 8 in 17 bars |

No source was found for what sets *romántica* apart from other salsa. The sample takes it from the word: a singing voice in front, and no shouting.

**Liquid drum and bass** (G2)

| Feature | Source | In the sheet |
|---|---|---|
| Two-step: kick on one, snare on two and four, the second kick an eighth before the second snare | [MusicRadar](https://www.musicradar.com/how-to/how-to-program-6-different-jungle-and-drum-n-bass-grooves) | kick 1 6, snare 3 7 |
| About 170 to 174 beats | [MusicRadar](https://www.musicradar.com/how-to/how-to-program-6-different-jungle-and-drum-n-bass-grooves), [Mixed In Key](https://mixedinkey.com/captain-plugins/wiki/how-to-make-drum-and-bass-the-complete-guide/) | 174 |
| Smooth long chords, deep bass, soft keys, a hand in jazz and house | [Wikipedia](https://en.wikipedia.org/wiki/Liquid_drum_and_bass) | long chords throughout, bass from G sharp 1, broken chords in triplets under the tune |

**Bachata** (W1)

The pattern was compared with the written grids of [Latin Beat Machine](https://latinbeatmachine.ru/bachata), which give every player for each of the three parts of a song. Positions here are eighths of a bar.

| Player | Verse (*derecho*) | Chorus (*majao*) | In the sheets |
|---|---|---|---|
| [Requinto](https://latinbeatmachine.ru/bachata/requinto), the lead guitar | broken chord up and down in eighths | short answers in double stops | as written in the groove; in 7a and 7b it has the tune |
| [Second guitar](https://latinbeatmachine.ru/bachata/segunda) | bass note on 1, 5 and 7, chord on the others | the same | as written; it leaves out notes that rub against the tune |
| [Bass](https://latinbeatmachine.ru/bachata/bass) | root 1, fifth 4, root 5, fifth 7 | root 1, fifth 4, root 8 | as written |
| [Bongo](https://latinbeatmachine.ru/bachata/bongos) | all eight, small drum on the beats, large drum on 7 | 1 3 5, large drum on 7 | as written, with a few light strokes added in the chorus |
| [Güira](https://latinbeatmachine.ru/bachata/guira) | all eight, short | four long strokes | as written; a long stroke is drawn as four sixteenths |
| Kick drum | none | none | only in the last hit |

[A player's lesson for the güira](https://aprendaguira.com.br/en/blog/guira-in-bachata) says the same: eighths in the verse, four quarters in the chorus, and an entrance from the last eighth into beat one, which opens the samples.

## The arrow: three samples of bachata

The owner did not hear a bachata in the sample of the second round. Each player was measured alone, as loudness to the ear below the whole mix (default sounds):

| | Second round | Third round |
|---|---|---|
| Who carries the tune | a synthetic lead, 4 dB below the mix, in even eighths on the beat | the requinto, 2 to 3 dB below, off the beat and in thirds |
| Güira | with the bongo's low drum and the kick 21 dB below, so hardly there | 10 to 11 dB below, as present as the other players |
| Chords | keyboard on beats two and four, 19 dB below, against a kick on one and three | second guitar after the written pattern, no keyboard, no kick |
| Harmony | changes every half bar | one chord a bar |
| Groove | six bars with breaks | seven bars without a break, after 0.9 s of drums |

So the straight tune and the missing güira hid the style most; the keyboard was quiet and did less.

| Sample | What it is | Length |
|---|---|---|
| 7-groove | bachata alone, no tune: A minor, G, F, E, then a chorus riff and a run into the hit | 12.9 s |
| 7a | *Für Elise*, bars 1 to 13 of the print, moved off the beat. Its second part goes C, G, A minor, one chord a bar, by itself. At the end the first motif runs in sixteenths and its A falls on beat four | 14.8 s |
| 7b | *Capricho árabe* by Tárrega, a serenade written for the guitar, in D minor. His opening run has twelve sixteenths, so it fills three beats and lands on beat four | 14.8 s |

**Judged by the notes** the groove is a bachata: every player does what the written pattern says. What the notes cannot promise is the sound. Our guitar is a short, soft tone without slides or bends, and our güira is
filtered noise. 7b is the stronger of the two tunes, because it was made for a guitar and keeps its own rhythm; 7a is the better known one.

**If the groove does not convince,** no tune will save it, and the arrow should change its style. The proposal is then a **cha-cha-chá**: its sign is a rhythm and not a sound, three quick steps and a landing, and güiro, bell and
short piano chords are within reach of the synthesis.

## The origin of the melodies

The terms of protection are those of [Carnival's document](../carnival/preparation.md#copyright-terms-used-here): every author whose year of death is known died before 1956, and only the melody is taken,
never the words. The harmony, bass, rhythm and form are ours.

| Piece | Author | Authors of the words | Opened and read |
|---|---|---|---|
| G1 | Franz Schubert, 1797–1828; printed after his death | Ludwig Rellstab, [1799–1860](https://oxfordsong.org/poet/rellstab-ludwig) | [Haslinger, Vienna, about 1840](https://archive.org/details/schwanengesangin01schu), pages 28 and 29 |
| G2 | Frédéric Chopin, 1810–1849; printed in 1855 | none | [Durand, Paris, 1915](https://archive.org/details/jbc.bj.uj.edu.pl.NDIGMUZ031206), plate 9700, bars 5–12 and 43–46; the catalogue names another edition, the pages say Durand |
| G3 | Georges Bizet, 1838–1875, after Sebastián Yradier, 1809–1865, *El arreglito*, 1863; first played on 3 March 1875 | Meilhac, died 1897; Halévy, died 1908 | [vocal score, Paris, Choudens](https://archive.org/details/carmenopraen4act00bize), pages 45–47 |
| G4 | Pyotr Ilyich Tchaikovsky, 1840–1893; printed in 1871 | none | [four hands, edited by Louis Oesterle, Schirmer, 1909](https://archive.org/details/imslp-and-juliet-overture-fantasia-tchaikovsky-pyotr), page 131 |
| G5 | traditional, author unknown, CA and FR; printed in 1865 | traditional | [Ernest Gagnon, *Chansons populaires du Canada*, Québec, 1865](https://archive.org/details/chansonspopulair00gagn), page 2 |
| G6 | traditional, author unknown, PL; printed in 1873 | traditional | [Oskar Kolberg, *Lud*, VI, *Krakowskie* II, 1873](https://archive.org/details/dzieawszystkievo0000unse_j2i4), no. 724, from Zabierzów, all eight bars |
| G7 | traditional, author unknown, KR; printed in 1896 | traditional | [Homer Hulbert, "Korean Vocal Music", *The Korean Repository* III, Seoul, February 1896](https://archive.org/details/thetrilingualpress_thekoreanrepository_v3_1896), page 51 |
| G8 | traditional, author unknown, GB; named in 1580 | traditional | [William Chappell, *Popular Music of the Olden Time*, 1859](https://archive.org/details/popularmusicofol00chap), page 230, "oldest copy" |
| M1 | Erik Satie, 1866–1925 | Henry Pacory, born 1873, **year of death unknown** | [scan of an old engraving for piano](https://archive.org/details/imslp-te-veux-satie-erik), page 1; **its title page is missing**, see below |
| M2 | Franz Liszt, 1811–1886; printed in 1850 | Freiligrath, died 1876 | [Kunkel, St. Louis, 1895](https://archive.org/details/b10335377), bars 1–6 and 10–12 |
| W1 | Ludwig van Beethoven, 1770–1827; printed in 1867 | none | [first print: Ludwig Nohl, *Neue Briefe Beethovens*, 1867](https://archive.org/details/neuebriefebeeth00beetgoog), page 28, bars 1–13 |
| W1, 7b | Francisco Tárrega, [1852–1909](https://en.wikipedia.org/wiki/Francisco_T%C3%A1rrega); composed in 1892 by [IMSLP](https://imslp.org/wiki/Capricho_%C3%A1rabe_(T%C3%A1rrega%2C_Francisco)) | none | [old print, plate 2087, price 2.50 pesetas](https://archive.org/details/b33384228), page 1; the catalogue names Orfeo Tracio, Madrid, and gives no year |
| W2 | Pyotr Ilyich Tchaikovsky; 1892 | none | [Schirmer, 1922](https://archive.org/details/nutcrackersuiteo00tcha), page 34 |
| W3 | Wolfgang Amadeus Mozart, 1756–1791; 1786 | Da Ponte, died 1838 | [Peters, about 1910](https://archive.org/details/diehochzeitdesfi00moza), no. 20, the voices from "Che soave zeffiretto" |
| W4 | Giuseppe Verdi, 1813–1901; 1853 | Francesco Maria Piave, [1810–1876](https://en.wikipedia.org/wiki/Francesco_Maria_Piave) | [Escudier, Paris, about 1860](https://archive.org/details/31761034914499), no. 2, pages 21 and 22 |

- ***Je te veux*.** The owner keeps the piece and accepts that the year of death of Henry Pacory is unknown (2027-01-02). A second search changed nothing: the
  [French national library](https://data.bnf.fr/en/ark:/12148/cb16405772p) and [MusicBrainz](https://musicbrainz.org/artist/6ab43f0d-f8ab-424a-be72-d2219b1924af/relationships) leave it open, and one
  [message in a forum](https://www.geneanet.org/forum/viewtopic.php?p=2164599) says 1942 without a record. Nothing else that was found gives a year. The risk that stays: in the EU a song made by a composer and a poet
  together is free 70 years after the **later** death, so the freedom of this melody cannot be proven. The note of the entry says "year of death unknown" and names no year.
  The scan has a typed heading in place of its title page, so neither the publisher nor the year can be read from it; the catalogue of the archive says 1902. A search on 2027-01-02 found no other old print online.
  PR 7, which brings the piece, needs one with a title page.
- ***Arirang*.** Hulbert wrote down the older form of the song. The one that is sung today comes from the [film of 1926](https://en.wikipedia.org/wiki/Arirang), where Na Woon-gyu arranged it. The set uses Hulbert's
  tune; the title and the texts must not promise the other one.
- **The red apple.** Kolberg's song tells of a girl in an orchard and has the verse of the apple "cut crosswise". It is a *krakowiak* in 2/4. The tune most people sing today is a *kujawiak*; no old
  print of that one was found, the oldest songbook found is of about 1947. The owner accepts Kolberg's tune (2027-01-02); the title must not promise the other one.
- **The Habanera** names two people: Bizet took a song of Yradier for a folk tune ([Wikipedia](https://en.wikipedia.org/wiki/Habanera_(aria))).

An entry of `assets/audio/credits.toml` then looks like this. `arrangement` is the field that [step e0](#steps-b-to-h) adds:

```toml
[[piece]]
id = "valentine_1"
origin = "composer"
arrangement = "salsa romántica"
work = "Ständchen, D 957 no. 4"
composer = { name = "Franz Schubert", born = 1797, died = 1828 }
sources = [
  { use = "melody", title = "Haslinger, Vienna, about 1840, pages 28 and 29", url = "https://archive.org/details/schwanengesangin01schu" },
]

[[piece]]
id = "valentine_7"
origin = "folk-tune"
arrangement = "lo-fi"
work = "Arirang"
country = "KR"
first_print = { year = 1896 }
note = "Author unknown. The older form of the song, not the one of the film of 1926."
sources = [
  { use = "melody", title = "Homer Hulbert, The Korean Repository III, February 1896, page 51", url = "https://archive.org/details/thetrilingualpress_thekoreanrepository_v3_1896" },
]
```

**For card P11-06:** its list of what the credits window shows for a melody does not name `arrangement`. It needs one line: the window says that the piece is our arrangement, and in which style.

## What the synthesis can and cannot do

| Wanted for a close, warm sound | Today | Way |
|---|---|---|
| A voice that breathes | no vibrato, no slide, no breath | tune in the middle register, rests between phrases, a loudness for each note |
| A band that leans back | no swing, one tempo for the whole piece | notes that come an eighth or a sixteenth early or late, triplets |
| A room | no echo, no reverb, mono | soft repeats, long quiet chords |
| Saxophone, Spanish guitar, fiddle, flute, claps | fourteen roles and five drum hits | `lead`, `pluck`, `answer` and a soft snare; the ear accepts them through rhythm and register |
| Few instruments | at least four roles in every bar of a chorus or verse | quiet pads and a bass count as roles; a true solo is possible only in the intro and outro |

Nothing here needs new code. What it does well: soft electric chords, music-box bells, a plucked guitar, deep bass, silence.

## The four wins

Every win belongs to one picture of the season. The styles are decided; the drawings are not made yet. The rules of P9-82 hold: 41 × 9 cells, at most 4 seconds, the last frame stands at once with
reduced motion, Unicode and ASCII.

| Win | Style | Character | What the music does |
|---|---|---|---|
| Arrow | bachata | a flirt | the arrow trembles on the string, flies in a fast run of the guitar and hits on beat four |
| Rose | rumba flamenca, Spain | passion | every bar adds a clap or a guitar, as every petal opens |
| Letter | Irish jig, 6/8 | light and joyful | flute and fiddle answer each other; the postmark is the last strong beat |
| Heart | fast Caribbean zouk | the big finale | the heart beats alone, then the drums take its beat over |

Rumba flamenca and the jig are living traditions: no caricature in the drawing, the title or the sound.

## The heart and the suit

The Unicode drawings made with O-232 use the sign `♥` itself: the heart is `♥♥`, the arrow `→♥`, the letter `□♥`. That is the sign of the suit. In ASCII the suit is the letter `h`, so nothing collides.

**The rule** (decided): no drawing of the season contains the sign of the suit, in no way of drawing. The only exception is the small heart under each letter on the card back. A test can check it. It has four more sides:

- **Shape:** in the font the season's heart is a pair, a large heart and a small one over two cells; the suit is one heart in one cell.
- **Place:** the pictures stand beside the logo, in the question of the menu and in the settings, never on the table.
- **Color:** the accent of the theme, never the red of the cards.
- **Size in the wins:** hearts are built from blocks and at least three cells wide.

| Picture | oXySol font | Unicode today | Unicode, decided | ASCII |
|---|---|---|---|---|
| Heart | pair of hearts | `♥♥` | `<3` | `<3` |
| Arrow | arrow with a heart tip | `→♥` | `»►` | `->` |
| Rose | rose | `¤/` | `¤/` | `@/` |
| Letter | sealed envelope | `□♥` | `□•` | `[]` |

Both versions were drawn in the game beside the card preview of the settings: in the font, in Unicode and in ASCII, and in the font and in Unicode also in monochrome. The new ones cannot be taken for a
card in any of them, because they differ by shape and not by color.

**The card back of today is the weak place.** Its font tile is a dense pattern of single upright hearts, close to the shape of the suit. [A back with letters](#the-themes-and-the-card-back) takes its place.

## The themes and the card back

**Decided.** Both themes and the tile were tried in the game with stand-ins for the season, in the font, in Unicode and in ASCII. The idea is the gifts of the day: flowers, chocolates and a letter.

| | Light: Rose Garden | Dark: Chocolate Box |
|---|---|---|
| Room | blush | dark chocolate |
| Table | raspberry | cocoa |
| Accent | deep rose | pink ribbon |
| Focus | leaf green | pale pink |
| Card back | sage green with dark green letters | pink with dark letters |

- **Contrast:** every text pair reaches 4.5 or more and every graphic pair 3 or more, measured with the rules of the themes. The modes for color vision, 256 colors and 16 colors were not looked at yet; the tests
  of PR 2 cover them.
- **The names** are working names.
- **The tile, two versions:** (a) a letter with a small heart under it; (b) letters only, staggered like bricks, each with a round seal. At the size of a cell (a) is clear and (b) blurs. **(a) is chosen.** Its
  heart is a small ornament in the color of the back and always under a letter; the owner allows it as an exception to the rule above.
- **A seal in the shape of a heart** does not survive in one cell: in a first trial the letters looked like little faces. The large drawing has it, but the game shows that one only in the preview of the settings.
- **In Unicode and ASCII** the back is a pattern of dots or of `&`. A letter cannot be drawn in one cell there.

## The pictures that exist

| What | State |
|---|---|
| heart, arrow, rose, letter | drawn and in both fonts (U+E420 to U+E427); three Unicode drawings change as above |
| card back, tile and motif | drawn and in both fonts (U+E42B to U+E42F); the tile changes; only a `style.toml` is missing |
| two themes, a tile with letters | agreed, not in the repository yet |
| four wins | nothing is drawn yet |

A new Unicode drawing needs no new font. A new tile needs `cargo xtask fonts`; its code point stays.

## Steps b to h

| PR | Content | Who | After |
|---|---|---|---|
| 1 (e0) | the field `arrangement` in `credits.toml`, its rule in the test and in the README, filled for every old melody | helper: entries; lead: check | — |
| 2 (c) | two themes and their names in sixteen languages | lead: colors; helper: lists, tests, texts | — |
| 3 (d) | the card back with letters, the Unicode drawings without the suit, the test of the rule | lead: tile; helper: the rest | — |
| 4 (e) | the genre, opened with one piece; the build refuses a genre without a piece | lead: sheet; helper: code, texts | 1 |
| 5, 6 (e) | seven more pieces | lead | 4 |
| 7 (f) | two menu pieces | lead | 4 |
| 8, 9 (g) | the family of wins, two wins in each; the arrow is in the second one | lead | 4; 9 also needs the answer about the arrow |
| 10 (b) | the entry in the list with its texts, and the test of its place after Carnival | helper: entry, texts; lead: check | 2, 3, 4, 8 |
| 11 (h) | site, pictures, documents, size | helper: site; lead: final check | all |

- **PR 1** changes only `assets/audio/credits.toml`, `assets/audio/README.md` and `xtask/src/mst/tests/credits.rs`. The field is required for every origin but `own` and refused for `own`.
- **The entry comes late**, as for Carnival: it names the themes, the back, the genre and the wins, and no player sees half a season.
- **The helper** is DeepSeek V4.1 Flash, one at a time, from step b on.
- **Size:** about 300 to 350 KiB more, by the 342 KiB of Carnival with the same number of parts.
- **Shared files:** `locales/*/{settings,common,audio}.toml`, `theme/mod.rs`, `audio/genres.rs`, `src/audio/sample.rs`, `celebration.rs`, `celebration/family.rs`, `settings/seasons.rs`, `ui-inventory.md`, `tui.md`.
- **Added to the card's list of files** (orchestrator, 2027-01-02): `docs/tech/seasons/**`, `src/audio/**`, `xtask/src/**`, `assets/fonts/**`, `README.md` and `tests/e2e/**`.

## Questions for the owner

1. **The arrow:** does `7-groove` sound like bachata?
   - If yes: *Für Elise* (7a) or *Capricho árabe* (7b)? Recommendation: 7b, because it is guitar music. 7a if the tune has to be known by everybody.
   - If no: another style. Recommendation: a cha-cha-chá.

Not a question but still missing: an old print of *Je te veux* with its title page, see [the origin of the melodies](#the-origin-of-the-melodies).

## Decisions

The owner decided on 2027-01-02:

1. **Not a copy of Carnival:** romantic classics and folk songs in contemporary styles, a warm and close sound, themes and a card back of its own.
2. **The menu pieces** are city pop and smooth jazz.
3. **The wins** belong to the four pictures, in these styles: arrow, bachata; rose, rumba flamenca; letter, Irish jig; heart, fast Caribbean zouk. A melody may still change if its origin cannot be shown or
   it does not work in the style; the style does not.
4. **From the first ten samples** these stay as they are: Bizet, the red apple with Kolberg's tune, Liszt, Satie, the rose and the letter. In the heart the arrangement stays and the melody changed.
5. **Satie stays** although the year of death of the poet is unknown.
6. **The origin is told:** every entry of `credits.toml` names the original author or the country, and says that the arrangement is ours.
7. **From the second round** these are accepted: Schubert, Chopin, Tchaikovsky, *À la claire fontaine*, *Arirang* with the tune of 1896, *Greensleeves* as slow R&B, and Verdi for the heart. The arrow is done again.
8. **The two themes,** light and dark, as shown.
9. **The card back** has letters with small hearts. The small heart is an exception to the rule of the suit, on the back only.
10. **The Unicode drawings** lose the sign `♥`: `<3` for the heart, `»►` for the arrow, `□•` for the letter.
