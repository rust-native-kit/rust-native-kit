<!-- english: 0aa1e6ce4e42 -->
# Animation

Bewegte Eigenschaften, gestaffelte Übergänge und Unterbrechungen.

Eine View kann sich bewegen, überblenden, drehen oder skalieren, ohne dass sich ihre gemessene Box ändert. Binde nur die Kanäle, die du brauchst. Horizontale und vertikale Offsets sind logische Einheiten, positiv nach rechts und unten. Die Drehung ist in Grad angegeben, die Deckkraft wird auf 0 bis 1 begrenzt.

%%code 1%%

- Deklarier die Anfangswerte vor dem Einhängen. Für spätere Änderungen gilt die letzte passende `.animation(rule)`. `animate(rule, || ...)` überschreibt die passenden Kanäle für einen synchronen Batch. Ein neues oder neu verbundenes Steuerelement bekommt gleich die Endwerte.
- Übergibst du ein `Animatable` direkt an einen Modifier, lässt es sich bei Bedarf abtasten. `get()` liest das angeforderte Ziel, `current()` den aktuellen Stand der zuletzt angehängten nativen View, oder das Ziel, wenn keine da ist. `stop()` hält zusätzlich die gezeigte Position fest. Für eine Ziehbewegung merkst du dir den zurückgegebenen Ursprung und nimmst `snap_to(origin + delta)`. Ein `animate_to` wird am Ende des Ausdrucks wirksam oder explizit mit `start()`.
- Eine Zeitleiste besitzt die Felder, auf die ihre Handles verweisen. Aufeinanderfolgende Clips desselben Werts müssen aneinander anschließen. Eine parallele Gruppe endet nach der längsten Summe aus Verzögerung und Dauer. Zum Steuern gibt es `play()`, `pause()`, `resume()` und `reverse()`. `progress(fraction)` springt an eine Stelle und hält an, `cancel()` friert ein, ohne `on_finish` auszulösen. Den bisherigen Fortschritt liest du mit `position()`. Schreibst du von Hand, hat das Vorrang vor dem entsprechenden Kanal der Zeitleiste. Mit dem Screen endet auch ihr Timer.
- Zwischen den Grenzen interpoliert der Host. Eine Wiederholung setzt zuerst in einem eigenen UI-Durchlauf die Startwerte. Die Timer der Stufen folgen den Nenndauern. Genaues Easing, Federphysik, Planung des Compositors und Loslassgeschwindigkeit unterscheiden sich je nach Host. Das Springen wertet eine deterministische Rust-Kurve aus. Bei reduzierter Bewegung gelten die Zielwerte sofort, ebenso die Zeitleisten in einem eigenen Renderer ohne Animationsuhr.

Probier [motion](../../examples/counter/src/motion.rs), [dock](../../examples/counter/src/dock.rs) und [reveal](../../examples/counter/src/reveal.rs) in den von Rust verwalteten Hosts aus oder im Web mit den Fragmenten `#motion`, `#dock` und `#reveal`. Die alternativen Befehls-Renderer in Kotlin und C# implementieren die Hooks für native Bewegung nicht.

## Timing und der Wechsel von Views

Mit `Animation::bezier(0.3, 1.5, 0.5, 1.0).duration_ms(700)` darf eine Skalierung über das Ziel hinausgehen und sich dann setzen. Die horizontalen Kontrollpunkte müssen in 0..=1 liegen. Für einen Test oder zum Springen wertet `sample(fraction)` die normalisierte Kurve aus. Ein Clip der Zeitleiste nimmt dieselbe Regel mit `.using(rule)`. Eigenschaften, die sich gleichzeitig bewegen, bekommen in `Timeline::together` getrennte Kanäle.

Soll ein Button erst fertig eingedrückt sein, bevor er einen Dialog öffnet, nimm `rust_native::press_motion(button("Open"), 0.96, 120, open)`. Ein schneller Tipp wartet den Rest dieser Zeit ab, langes Halten verzögert nichts. Löst jemand während des Eindrückens mehrmals aus, zählt das einmal. Wird ohne Auslösen abgebrochen, wird auch nichts aufgerufen. Bei Tastatur und reduzierter Bewegung entfällt die Wartezeit.

`switch_view(key, build).transition(Transition::fade())` animiert den Austausch mit dem nativen Seitenübergang. Beim ersten Einhängen, bei gleichem Schlüssel und bei reduzierter Bewegung entfällt er. Zustand, der den Wechsel überleben soll, gehört oberhalb dieser Region.

Tauschst du unter iOS oder Android eine Seite erneut aus, unterbricht das den vorherigen Wechsel. Unter iOS kann auch eine einfache Bedingung ein fokussiertes Eingabefeld entfernen. Der Host schließt das neue Layout dann rund um das Verschwinden der Tastatur ab. Selektor und bleibende Kopfzeile gehören außerhalb des wechselnden Zweigs. Teste beide Richtungen mit den [Unterbrechungstests](../transition-testing.md).

Der native Übergang kann an den Grenzen der wechselnden Region abschneiden. Soll eine Seite von Rand zu Rand gleiten und der Text trotzdem eingerückt sein, gib `switch_view` die volle Breite und setz das horizontale Padding in jede bewegte Seite. So läuft der Text beim Hinausgleiten über den Rand hinweg. Ein äußerer Rand würde den Viewport verengen und könnte Text und Button-Kanten während der Bewegung abschneiden.
