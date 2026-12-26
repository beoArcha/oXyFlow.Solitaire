# Întrebări și răspunsuri

## Instalare, actualizare și dezinstalare

### Cum instalez, actualizez sau dezinstalez jocul?

Pe [pagina de descărcare](install.md) găsești pașii pentru Windows, Mac și Linux.

### Windows sau macOS mă avertizează despre fișier. Este sigur?

Avertismentul apare pentru că fișierul nu este semnat: un certificat costă bani, iar jocul este gratuit. Ca să verifici că
fișierul tău este cel pe care l-am publicat, compară-l cu lista de sume de control de pe [pagina de
descărcare](install.md#good-to-know).
Tot [codul sursă](https://github.com/beoArcha/oXyFlow.Solitaire) este public.

### De ce nu este sunet pe Linux?

Versiunea fără instalare nu are sunet. Instalează în schimb pachetul `.deb` sau `.rpm`. Nu există sunet nici printr-o
conexiune la distanță (SSH).

### Jocul are nevoie de internet?

Nu. Nu se conectează niciodată la nimic și nu are reclame și nici cont.

## Fereastra

### Jocul spune „Terminalul e prea mic”

Jocul are nevoie de 100 de coloane și 30 de rânduri. Mărește fereastra sau micșorează textul cu
<kbd>Ctrl</kbd>+<kbd>-</kbd> (pe
Mac <kbd>Command</kbd>+<kbd>-</kbd>).

### Văd pătrate sau semne de întrebare în loc de semnele cărților

Fontului tău îi lipsesc aceste semne. În Setări, Aspect, pune **Simboluri** pe **ASCII** sau pornește jocul cu `oxysol
--ascii`. Atunci
folosește doar litere și semne simple.

### Culorile arată greșit

În Setări, Aspect, pune **Adâncime culoare** pe 256 culori sau 16 culori. Jocul funcționează și cu 16 culori. Nu l-am testat
într-un terminal fără nicio culoare.

### Cum schimb limba?

Dă clic pe steagul din colțul stâng de sus al meniului principal sau folosește Setările. Limba se schimbă imediat.

## Mâini {#deals}

### Cum joc din nou aceeași mână sau cum o trimit cuiva?

Fiecare mână are un număr, **sămânța**. Apasă `c` în timpul jocului ca să o copiezi. Persoana căreia îi trimiți mâna alege
**Joc nou din sămânță** în meniul principal, alege același joc și scrie numărul. Atunci cărțile sunt aceleași pe orice
computer.
Dacă ai schimbat regulile în Setări, și ea trebuie să le schimbe la fel.

Ca să joci din nou una dintre mâinile tale mai vechi, alege **Joc nou din sămânță** și apoi **Semințe jucate**, sau
găsește-o în
Statistici.

### Ce înseamnă „câștigabilă”?

Jocul a găsit o cale de a câștiga mâna, mutare cu mutare. Știe fiecare carte, chiar și pe cele cu fața în jos, așa că o mână
câștigabilă poate fi totuși grea pentru cineva care nu le vede.

### Cum primesc doar mâini câștigabile?

Apasă `w` în lista de jocuri sau pornește **Doar mâini câștigabile** în Setări, Reguli. În timpul jocului, `w` spune dacă
această mână se putea câștiga de la început și dacă mai poți câștiga acum.

### De ce spune uneori „nedecis”?

Unele mâini sunt prea greu de verificat într-un timp rezonabil. „Nedecis” înseamnă că răspunsul nu se cunoaște, nu că
mâna este pierdută. Pentru La Belle Lucie nu există
astfel de verificare.

### Indiciile trișează?

Nu, decât dacă le permiți. Un indiciu (`h`) știe doar ce poți vedea. **Indiciile pot folosi** din Setări, Joc îi
permit să știe
fiecare carte sau doar regulile. Tasta `b` arată o mutare câștigătoare și se uită întotdeauna la cărțile întoarse.

## Datele tale

### Unde sunt jocurile și setările mele? {#files}

Într-un singur folder pe computerul tău:

- **Windows:** `%APPDATA%\oXyFlow\oXySol\data`
- **Mac:** `~/Library/Application Support/oXyFlow.oXySol`
- **Linux:** `~/.local/share/oxysol`
- **Fără instalare, pe orice sistem:** folderul `data` de lângă joc

### Cum îmi mut jocurile pe alt computer?

Închide jocul pe ambele computere, apoi copiază tot folderul.

### Cum îmi șterg statisticile?

Alege **Șterge istoricul și statisticile** în Setări, Sistem. Un joc neterminat se păstrează.
