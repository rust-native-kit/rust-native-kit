<!-- english: 43b4a4539559 -->
# Spielstände

%%code 1%%

Jede Datei hat eine Prüfsumme, und die vorherige bleibt als Backup erhalten. Fällt beim Schreiben der Strom aus, liefert `load` die ältere Datei und vermerkt das in `source`.

`SaveWriter` schreibt in einem eigenen Thread. So bringt auch ein großer Spielstand das Spiel nicht ins Stocken.

## Das Format später ändern

%%code 2%%

Teste das mit einer Datei aus der Version, die deine Spieler gerade haben.

## Zeit, in der niemand spielt

`Away` sagt dir, wie lange das Spiel geschlossen war, bis zu einer Obergrenze, die du festlegst. So wächst die Farm weiter oder der Laden verdient Geld. Wurde die Uhr zurückgestellt, kommt null heraus.

%%code 3%%
