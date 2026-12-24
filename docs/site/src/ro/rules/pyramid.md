# Piramidă

## Scop

Elimină cărți formând perechi de două cărți ale căror valori însumează 13. Un rege valorează 13 singur.

## Așezare

- 28 de cărți formează o piramidă de șapte rânduri. O carte este liberă doar când ambele cărți care o acoperă au dispărut.
- Celelalte 24 de cărți formează pachetul. Cărțile trase din el ajung pe grămadă.
- Valori: as 1, valet 11, damă 12, rege 13, orice altă carte are numărul ei.
- Relaxat permite 3 ture prin pachet și se câștigă când piramida este goală. Clasic permite 1 tură și se câștigă când toate cele 52 de cărți sunt eliminate.

## Mutări

- Cărțile libere sunt cărțile descoperite ale piramidei, cartea de sus a pachetului și cartea de sus a grămezii.
- Alege o carte liberă, apoi o a doua carte liberă astfel încât valorile lor să însumeze 13. Ambele cărți sunt eliminate.
- Un rege liber se elimină singur: doar alege-l.
- Când nu mai există perechi, trage din pachet.

## Comenzi

- **Stânga/Dreapta/Sus/Jos** — Mută cursorul. Sus și Jos aleg și o carte într-o coloană.
- **Enter / Spațiu** — Alege o carte liberă, apoi o a doua carte liberă pentru a elimina perechea.
- **Esc** — Anulează cărțile ridicate sau părăsește jocul.
- **s** — Trage o carte din pachet.
- **a** — Trimite cărțile de sub cursor la cea mai bună destinație.
- **e** — Trimite cartea de sus a grămezii la cea mai bună destinație de oriunde, fără a muta cursorul.
- **u / Ctrl+Z** — Ia înapoi ultima mutare.
- **h** — Evidențiază o mutare pe care o poți face.
- **w** — Întreabă solverul dacă mâna, și jocul de aici, pot fi câștigate cu toate cărțile cunoscute.

Cu mouse-ul: clic pe o carte, apoi clic pe destinația ei; dublu clic trimite o carte la cea mai bună destinație; clic pe pachet ca să tragi. Dacă cartea aleasă formează o pereche cu cartea de sus a pachetului, acel clic le elimină pe amândouă.

## Sfaturi

- Eliberează mai întâi rândurile de jos, ca mai multe cărți din piramidă să devină libere.
- Înainte să elimini o carte, verifică dacă partenerul ei nu e necesar pentru altă pereche.
- Apasă h ca să vezi o pereche sau o tragere disponibilă.
