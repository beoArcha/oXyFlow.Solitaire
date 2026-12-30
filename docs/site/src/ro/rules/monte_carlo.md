# Monte Carlo

## Scop

Elimină toate cele 52 de cărți în perechi. Monte Carlo elimină perechi de același rang; Monte Carlo 13 elimină perechi care însumează 13 și un rege singur. Nestor elimină perechi de același rang care nu trebuie să fie vecine.

## Așezare

- Monte Carlo și Monte Carlo 13: douăzeci și cinci de cărți cu fața în sus formează o grilă 5x5. Restul de 27 de cărți așteaptă cu fața în jos în pachet.
- Monte Carlo și Monte Carlo 13: perechile eliminate se adună în grămada de eliminate de lângă grilă. Nu există grămadă de cărți întoarse, iar pachetul are o singură tură.
- Nestor are altă masă: opt coloane de câte șase cărți cu fața în sus, fără rang repetat într-o coloană, iar deasupra patru cărți de rezervă. Nu există pachet.

## Mutări

- În Monte Carlo, alege o carte vecină de același rang pentru a le elimina pe amândouă. În Monte Carlo 13, alege o carte vecină astfel încât valorile să însumeze 13; un rege se elimină singur cu o singură alegere. Cărțile se ating pe orizontală, pe verticală și pe diagonală la colț.
- Monte Carlo și Monte Carlo 13: oricând după ce ai eliminat cel puțin o pereche, apasă s sau dă clic pe pachet ori pe butonul Compactează pentru a compacta cărțile.
- Monte Carlo și Monte Carlo 13: compactarea mută cărțile rămase în ordinea citirii (de la stânga la dreapta, rând cu rând) și umple locurile goale de la final din pachet.
- Monte Carlo și Monte Carlo 13: după ce pachetul se golește poți compacta în continuare cărțile rămase ca să le apropii, până elimini toate cele 52 sau nu mai există perechi vecine.
- În Nestor, alege oricare două cărți libere de același rang: ultima carte a unei coloane sau o carte de rezervă. Nu trebuie să fie vecine și nu e nimic de compactat.

## Comenzi

- **Stânga/Dreapta/Sus/Jos** — Mută cursorul. Sus și Jos aleg și o carte într-o coloană.
- **Enter / Spațiu** — Alege o carte, apoi o carte vecină pentru a elimina perechea. În Nestor cărțile nu trebuie să fie vecine.
- **Esc** — Anulează cărțile ridicate sau părăsește jocul.
- **s** — Monte Carlo și Monte Carlo 13: compactează cărțile în ordinea citirii și completează grila din pachet.
- **a** — Trimite cărțile de sub cursor la cea mai bună destinație.
- **u / Ctrl+Z** — Ia înapoi ultima mutare.
- **h** — Evidențiază o mutare pe care o poți face.
- **w** — Întreabă solverul dacă mâna, și jocul de aici, pot fi câștigate cu toate cărțile cunoscute.

Cu mouse-ul: clic pe o carte, apoi pe una care face pereche cu ea; dublu clic elimină perechea când există o singură opțiune, iar în Monte Carlo 13 un rege pleacă dintr-un clic. Monte Carlo și Monte Carlo 13: dă clic pe pachet sau pe butonul Compactează ca să compactezi cărțile.

## Sfaturi

- Înainte să compactezi, verifică dacă eliminarea încă unei perechi va aduce altă pereche alături după deplasare.
- În Monte Carlo, când se ating trei cărți de același rang, alege perechea care lasă a treia carte lângă alta de același rang după compactare.
- Blocat? Apasă h pentru un indiciu, sau u pentru a anula o mutare.
- În Monte Carlo 13, un rege pleacă întotdeauna imediat. Dacă o carte are două vecine care dau 13 cu ea, gândește-te ce eliminare apropie cel mai bine după compactare.
- În Nestor, începe cu perechile care descoperă cele mai lungi coloane și păstrează cărțile de rezervă pentru un rang blocat.

## Opțiuni ale regulilor

- **Compactare cărți (Monte Carlo, Monte Carlo 13)**
  - Automat — Monte Carlo și Monte Carlo 13: cărțile se compactează automat imediat după ce elimini fiecare pereche. Monte Carlo și Monte Carlo 13: după ce pachetul se golește, cărțile se compactează în continuare automat după fiecare pereche, până elimini toate cele 52 sau nu mai există perechi vecine.
- **Cărți de rezervă (Nestor)**
  - Doar ultima — Nestor are altă masă: opt coloane de câte șase cărți cu fața în sus, fără rang repetat într-o coloană, iar deasupra patru cărți de rezervă în rând (doar ultima rămasă este liberă). Nu există pachet. În Nestor, alege oricare două cărți libere de același rang: ultima carte a unei coloane sau ultima carte de rezervă rămasă. Nu trebuie să fie vecine și nu e nimic de compactat.
