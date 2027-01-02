<!-- english: 66a9e9a6812d -->
# Android-Bindings

Das Android SDK, AndroidX und Material, aufrufbar aus Rust.

`tools/rnkit-codegen` erzeugt `platforms/android/rnkit-android-sdk` aus `android.jar`. Die gemeinsame Basis aus API 37.0 und API 36 bindet 99.485 von 99.559 Deklarationen. Die übrigen 74 sind geschützte Member finaler Klassen, die keine Klasse erreicht. [`api.tsv`](../../platforms/android/rnkit-android-sdk/api.tsv) nennt zu jeder Deklaration den Rust-Namen oder den Grund, warum sie keinen hat, und hält diese Namen für spätere SDK-Versionen fest. Die 2.319 Deklarationen, die nur eine abgeleitete Klasse erreicht, sind gekennzeichnet: geschützte Member und die Konstruktoren abstrakter Klassen.

Benutz die Spalte `since` mit `rnkit_android_sdk::with_api(env, 30, || manager.get_current_window_metrics())`. Vor dem Aufruf der Closure wird `SDK_INT` geprüft, auf älteren Geräten kommt `UnsupportedApi { required, actual }` zurück. Klassensuche und Konstruktion gehören in die Closure. Berechtigungen, optionale Funktionen und SDK-Erweiterungen prüfst du weiterhin getrennt. Direkte SDK-Aufrufe setzen voraus, dass es den Member gibt.

Mit dem Feature `android-os` liest `api_version(env)` einmal Haupt- und Nebenversion des SDK. Unter 36 kommen die Hauptversion und null zurück. Für APIs aus 36.1 nimmst du `with_api_range(env, (36, 1).., || ...)`. Verzeichnet das SDK eine Entfernung, nennt die Spalte `removed` die Obergrenze, die selbst nicht mehr dazugehört. So bleiben die älteren Bindungen von FingerprintManager für `(23, 0)..(37, 0)` erhalten. Die Tabelle enthält Deklarationen aus beiden JARs. Ein Gerät unterstützt manchmal nur einen Teil davon.

Lokale Interface-Listener, die du in Android-Factories oder Konfigurations-Closures installierst, gehören zu dieser View. Wird das Steuerelement entfernt oder die Activity getrennt, sind sie ungültig. Ein gelöster Listener liefert den Java-Standardwert seines Rückgabetyps. Gemeinsame Proxys, Arbeit außerhalb dieser Closures und der logische Screen haben ihre eigene Lebensdauer. `Subclass::state` liefert jetzt einen Guard, der sich zum Wert dereferenzieren lässt. Für Identitätsvergleiche leihst du `&*guard` aus. Implementierungen für JNI-Argumente müssen den unsafe-Vertrag von `Arg` einhalten. Temporäre lokale Referenzen dürfen ihren JNI-Frame nicht verlassen.


- Jedes Java-Paket mit Funktionen ist ein Cargo-Feature. Mit 297 bleibt das Crate unter den 300 Features, die crates.io annimmt. Typen kompilieren immer, Member mit ihrem Feature. Die drei Pakete, die nur Konstanten enthalten, `android.telephony.ims.stub`, `dalvik.annotation.optimization` und `javax.xml`, haben kein Feature, und ihre Konstanten kompilieren immer.
- Eine Referenz ist das JNI-Handle selbst: `&TextView` hat keinen Wrapper und keinen Referenzzähler. Soll sie den aktuellen nativen Aufruf überdauern, nimm `global()`.
- Rückgaben mit `@NonNull` sind `&T`, alle anderen `Option<&T>`. Deklarierte Exceptions werden zu einem `Result`. Andere laufen per Unwinding bis zur Grenze durch und werden in Java erneut geworfen. Mit `catch` fängst du sie vorher ab.
- Jedes der 1.099 Interfaces hat einen `_Impl`-Trait mit `implement` und `implement_local`. Die 477 mit nur einer abstrakten Methode nehmen über `from_fn` und `from_fn_local` auch eine Closure. Die Aufrufe laufen über eine kleine eingebettete Klasse und `java.lang.reflect.Proxy`. Eine App schreibt also kein Java.
- Mit dem Feature `extend` kann Rust jede der 2.114 Klassen erweitern, die nicht final sind und einen Konstruktor haben. Die Bindung schreibt die Klasse erst, wenn die App sie verlangt, unter Android als dex-Datei und auf einer Desktop-VM als Klassendatei, und Java lädt sie aus dem Speicher. Auch dafür ist kein Java nötig.

%%code 1%%

- `class` hat für jede Methode, die eine abgeleitete Klasse überschreiben kann, eine Funktion, insgesamt 20.521. Sie steht jeweils bei der Klasse, die die Methode zuerst deklariert. Der Rumpf bekommt den Rust-Wert, das Objekt und die Argumente. `this.above()` ist das `super` aus Java, und über `this.protected()` erreichst du die geschützten Member. Die Konstruktoren der Oberklasse behalten ihre Namen und nehmen den Rust-Wert als zusätzliches Argument.
- Ein Rumpf fängt nichts ein, weil Java eine einfache Funktion aufruft. Was er braucht, steckt im Rust-Wert. Fängt er doch etwas ein, kompiliert er nicht.
- Java gibt den Rust-Wert frei, nachdem es das Objekt eingesammelt hat. `extend` nimmt einen Wert, den jeder Thread benutzen darf. `extend_local` hält ihn auf dem Thread, der das Objekt erzeugt hat.
- Hat eine Klasse dazwischen eine Methode final gemacht, kann sie keinen Rumpf bekommen. Das ist ein Typfehler, kein Fehler auf dem Gerät.
- Die Klasse kann Interfaces haben, die ihre Oberklasse nicht hat. `class.implement::<Checkable>()` liefert die Funktionen für die Methoden von `android.widget.Checkable`. So kann eine Liste eine in Rust geschriebene Zeile abhaken, und ein Adapter aus Rust ist `Filterable`.
- Fehlt einer Methode der Rumpf, wird die Klasse beim Definieren mit dem Namen der Methode abgelehnt: bei einer abstrakten Methode einer Oberklasse oder einer Methode eines ergänzten Interface ohne Standardrumpf. Diese Methoden listet der Generator aus der öffentlichen API auf, und das Gerät sagt, ob eine Oberklasse sie schon beantwortet.

%%code 2%%

Die Komponenten des Manifests, also Activity, Service, Receiver und Provider, erzeugt Android selbst anhand ihres Namens. Eine Klasse, die Rust erst zur Laufzeit schreibt, hat keinen Namen, den Android laden könnte. Deshalb muss Android nachfragen: Das Manifest nennt die einzige Java-Klasse dieses Repositorys als Factory der Komponenten. Sie lädt die Rust-Bibliothek und fragt zuerst dort.

%%code 3%%

%%code 4%%

- `rust_native::android::activity` ist die Activity eines Kit-Screens. Sie behält den Zustand des Screens, wenn Android die Activity ersetzt, etwa nach einer Drehung.
- [`Components.java`](../../platforms/android/rnkit-android-sdk/java/dev/rnkit/Components.java) ist für jede App gleich. Nimm ihren Ordner in die Java-Quellen des Hosts auf. Ein Name, den Rust nicht aufführt, bleibt eine Klasse der App. Kotlin- und Rust-Komponenten können also im selben Manifest stehen.
- Die Factory gibt es ab API-Level 28. Auf den Levels 26 und 27 starten Namen nicht, auf die nur Rust antwortet.
- Eine View, die eine Layoutdatei nennt, und das `Application`-Objekt entstehen weiterhin aus Klassen der App.

%%code 5%%

Der dritte Befehl führt die Bindings für `java.*` auf einer Java-VM des Build-Rechners mit `-Xcheck:jni` aus, auch die von Rust erweiterten Klassen und das Makro `components!`. Ohne JDK melden die Tests das und gelten als bestanden. Der letzte Befehl erzeugt das Crate noch einmal und vergleicht es mit dem im Repository. Zweimal erzeugen ergibt dieselben Bytes, und die Namen sind auch ohne die Tabelle eines früheren Laufs dieselben.

## AndroidX und Material

Das optionale Crate [rnkit-android-libraries](../../platforms/android/rnkit-android-libraries) benutzt dieselben JNI-Handles wie die Plattform. Schalte das Cargo-Feature des Pakets ein, das du aufrufst, etwa `androidx-core-graphics` oder `com-google-android-material-color`. Das passende AAR muss im Android-Host vorhanden sein. Der Debug-Zähler vergleicht mit `androidx.core:core:1.18.0` und `com.google.android.material:material:1.13.0` erzeugte Rust-Aufrufe mit solchen aus Kotlin. Sein Debug-Manifest wählt die Komponenten-Factory von RNKit. Beide APKs enthalten für das Verlaufsbeispiel AndroidX RecyclerView 1.3.2. Die optionalen Prüfungen der Material-Bindings laufen nur im Debug-APK.

Der Generator liest jedes enthaltene `classes.jar`, prüft die eingebettete Artefaktversion, lässt synthetische und eingeschränkte Besitzer weg, geht umgebende Klassen durch und hält die Level aus `@RequiresApi` fest. Die festgelegten Sichtbarkeitsregeln schließen auch verborgene Java-Deklarationen und interne Kotlin-Einstiege aus, die in diesen beiden Releases vorkommen. Prüf die Regeln gegen die neuen Quellarchive, bevor du eine der Abhängigkeiten aktualisierst. [LibraryVisibility.java](../../tools/rnkit-codegen/scripts/LibraryVisibility.java) listet Java-Deklarationen mit `@hide` auf, ohne die Bibliothek auszuführen.

Die [Bibliothekstabelle](../../platforms/android/rnkit-android-libraries/api.tsv) enthält 615 Typen (341 aus Core und 274 aus Material), 7.129 Member, die aufrufbar oder nur für Unterklassen erreichbar sind, 107 Interface-Implementierungen und 198 Klassen mit Rust-Unterklassen. Die 83 Paket-Features lassen sich einzeln einschalten. Mit `androidx-core` oder `material` nimmst du eine ganze Gruppe, mit `extend` und dem besitzenden Paket überschreibst du eine Methode. Ein eigenständiger JNI-Host muss vor dem ersten Callback `activity.register_class_loader()` aufrufen. Die Activity des Kits installiert ihren Loader selbst.

- Ist die Basis einer konkreten Klasse nur teilweise bekannt, lassen sich nur die Methoden überschreiben, die die Klasse selbst deklariert. Das betrifft die 55 Zeilen mit `declared`. Abstrakte Basisklassen mit unvollständigem Vertrag und Signaturen mit verborgenen Klassen sind nicht verfügbar; den Grund nennt jede ungelöste Zeile. Von einer finalen Klasse oder einer ohne aufrufbaren Konstruktor kannst du über diese API nicht ableiten.
- Die [aufgelöste Abhängigkeitshierarchie](../../tools/rnkit-codegen/src/android/libraries/references.tsv) liefert 62 Referenztypen und erhält Umwandlungen wie MaterialButton zu Button zu View. Methoden von Drittanbietern bindet sie nicht.
- Der Debug-Host für Android vergleicht das [ABI-Verzeichnis](../../platforms/android/rnkit-android-libraries/abi.tsv) mit den Klassen im installierten APK. Auf dem Telefon-Emulator mit API 36 und dem Tablet-Emulator mit 36.1 löste der Test alle 7.129 Member-Deskriptoren auf und prüfte 829 Zuweisungsbeziehungen. Eigene Ausführungstests decken Textrichtung, Farben, einen Material-Button mit überschriebener Methode aus Rust, einen typgelöschten Slider-Callback mit geprüftem Downcast und einen AndroidX-Pool mit Aufruf der Oberklasse ab. Im Release-APK fehlt das Verzeichnis.
- Aktualisierst du Abhängigkeiten des Hosts, erzeug den Referenz-Schnappschuss aus dem tatsächlichen Laufzeit-Classpath von Gradle neu. Sieh dir den Unterschied an, bevor du die eingecheckte Datei ersetzt. Die Classpath-Datei enthält lokale Pfade und liegt unter `target`.

%%code 6%%

%%code 7%%

## Ein Screen in einer anderen App

`rust_native::android::open(root, 0, view)` setzt einen Kit-Screen in ein `FrameLayout` einer App, die nicht mit dem Kit gemacht ist, etwa mit Expo oder Kotlin. Zurück kommt ein Schlüssel. Gib die Zurück-Taste an `system_back(env, key)` weiter; das sagt dir, ob der Screen noch zurückgehen konnte. Verschwindet die View, ruf `close(env, key)` auf.

Kopier auch die Kotlin-Dateien, die das Kit seinen eigenen Apps hinzufügt. Um eine Datei auszuwählen oder nach einer Berechtigung zu fragen, braucht es eine Antwort von der Activity, und die gehört hier der anderen App. Das Kit fügt dafür `dev.rnkit.RnkitResults` hinzu, ein Fragment ohne View, und bekommt die Antwort dort. Die Activity braucht keinen eigenen Code.

Braucht ein Paket etwas vom System, liest es das mit `rust_native::android::with_context(|context| ...)`. Bevor der erste Screen offen ist und auf jedem anderen als dem UI-Thread kommt `None` zurück.

## Native Abhängigkeiten und Speicher

`rnkit check` und `rnkit build` stellen für jede Android-ABI den C-Compiler, den C++-Compiler, den Archiver und ranlib des gewählten NDK ein. Dasselbe gilt für native Builds während `rnkit dev`. Explizit gesetzte Werkzeuge bleiben erhalten. Ein reines `cargo check` außerhalb der CLI benutzt die Umgebung, die du vorgibst. Siehe die [Android-NDK-Anleitung für andere Build-Systeme](https://developer.android.com/ndk/guides/other_build_systems).

Der Android-Host liefert den Application Context und nimmt die Erweiterung `RnkitSecrets.kt` automatisch auf. Benutz den [Gerätespeicher](../guide/device.md#native-storage) aus dem gemeinsamen Rust-Code.

Haben bestehende Installationen noch einen älteren Datenbankschlüssel, schalte die Übernahme nur ein, wenn die alte App AES-GCM aus dem Android Keystore mit 128-Bit-Tag benutzt und Chiffretext und IV getrennt in Base64 in SharedPreferences gespeichert hat.

%%code 8%%

`store.database_key(slot, true)` übernimmt den Wert nur, wenn die vorhandene Datenbank im neuen Speicher noch keinen Schlüssel hat. Fehlt der alte Schlüssel oder ist er nicht lesbar, kommt ein Fehler zurück. Die ursprüngliche Einstellung bleibt unverändert. Neue Datenbanken, normale Aufrufe von `get` und `set` und andere Betriebssysteme ignorieren die Option.
