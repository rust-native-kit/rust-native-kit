<!-- english: 7118c683ecca -->
# Drucken und Bilder in der Zwischenablage

Das Paket `rnkit-output` zeigt unter iOS und Android das Druckfenster, legt Bilder in die Zwischenablage, liest sie von dort und macht ein Bild der App. Für Text in der Zwischenablage hat das Kit [`device::clipboard`](./device.md).

%%code 1%%

Andere Systeme antworten mit `OutputError::Unsupported`.

## Drucken

%%code 2%%

`path` ist ein PDF auf dem Gerät. Drucker, Seiten und Zahl der Kopien wählt man im Fenster des Systems. Unter Android lässt sich die Datei dort auch speichern.

Behalte die Datei, bis `print` antwortet. Das geschieht, wenn das Fenster geschlossen ist und niemand mehr daraus liest. Ob wirklich gedruckt wurde, erfährst du nicht, denn das verraten die Systeme nicht.

## Bilder in der Zwischenablage

%%code 3%%

`copy_picture` nimmt eine PNG-Datei. Die Zahl sagt, wie viele Pixel eine Einheit des Bildschirms hat. Mit 2.0 zeigt eine andere App unter iOS das Bild in halber Pixelgröße und damit scharf.

`copied_picture` macht aus dem, was eine andere App dort abgelegt hat, ein PNG. `own` sagt dir, dass es von deiner eigenen App stammt. Dann kannst du statt des Bildes das Original einfügen. Bevor iOS ein Bild einer anderen App herausgibt, fragt es nach. Android verkleinert Bilder mit mehr als 4096 Pixeln Kantenlänge.

Unter Android lesen andere Apps ein kopiertes Bild über einen Content Provider, den das Paket der App hinzufügt. Er gibt nur dieses eine Bild heraus.

## Ein Bild vom Bildschirm

`screen_picture().await` zeigt, was im Fenster der App gerade zu sehen ist, ohne die Leisten und Fenster des Systems darüber. Ein Video oder eine geschützte View kann darin schwarz sein.
