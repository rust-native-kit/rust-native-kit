<!-- english: dd96ae4ce283 -->
# Ein eigener Editor

Das Paket `rnkit-editor` bringt die Tastatur zu Text, den deine App selbst zeichnet, etwa auf einer Seite mit eigenen Schriften, einer Folie oder in einer Zelle. Darf das System den Text zeichnen, nimm [`text_field` und `text_area`](./text-input.md).

%%code 1%%

## Tippen

%%code 2%%

`Typed` ist ein Text samt Auswahl, von `from` bis `to`. Die Einfügemarke steht bei `to`. Positionen zählen in UTF-16-Einheiten, wie bei den Tastaturen beider Systeme.

- Die Closure liefert den Text, an dem die Tastatur arbeitet. `None` blendet die Tastatur aus.
- `on_type` erfährt jede Änderung, Buchstabe für Buchstabe. Solange `composing` true ist, setzt die Tastatur noch ein koreanisches Zeichen oder ein japanisches Wort zusammen. Zeichne es wie jeden anderen Text.
- Nach einer Änderung gilt, was die Closure liefert. Will eine App gerade Anführungszeichen in typografische umwandeln, gibt sie einfach den anderen Text zurück.

Die View selbst zeigt nichts an. Setz sie an die Einfügemarke, eine Zeile hoch: Daneben platziert das System seine Vorschläge und die Liste einer japanischen Tastatur.

## Ein langes Dokument

Gib nur den Absatz mit der Einfügemarke weiter, nicht das ganze Dokument. Für das Drumherum helfen zwei Aufrufe:

- `change(old, new, caret)` sagt, was ersetzt wurde: von wo bis wo und wodurch. Wende das auf das Dokument an.
- `on_delete_at_start` meldet die Löschtaste, wenn vor der Einfügemarke nichts mehr steht. Häng den Absatz dann an den vorherigen an.

## Die Tastatur

`on_keyboard` sagt, wie viel vom Fenster die Tastatur verdeckt, damit die Seite die Einfügemarke darüber holen kann. Man kann die Tastatur auch schließen und weiterlesen. Tippt jemand danach wieder auf den Text, änderst du die Zahl von `recall`, und sie kommt zurück.

Andere Systeme zeigen an dieser Stelle einen Textbereich. Das reicht, um ein Dokument auf deinem Computer zu testen.
