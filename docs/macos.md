# macOS und Linux: Umbauplan

Unter Windows läuft der 32-Bit-Code des Spiels direkt. Auf Macs mit Apple-Chip geht das nicht.
Dort übersetzt `translator/` ihn beim Start in Code für den eigenen Prozessor. Launcher, Menüs,
HUD, Radar, Clips, Mausbedienung, Zoom und Cheats bleiben unsere. Die Windows-Version bleibt, wie sie ist.

`translator/` stammt aus [future_rust_cop](https://github.com/RadiatorTwo/future_rust_cop) (MIT),
Stand 72757f2.

## Geprüft

| Prüfung | Ergebnis |
|---|---|
| Deutsche und US-EXE unter 64-Bit-Windows übersetzen | je 2176 Funktionen in etwa 2 s, danach aus dem Zwischenspeicher in etwa 0,2 s |
| `random` des Spiels gegen dieselbe Rechnung in Rust | 1000 Werte gleich, beide Versionen |
| Aufrufstelle zur Laufzeit umlenken und das Original rufen | Test `redirect` besteht (künstlicher Code) |
| Prüfung durch den Compiler für Apple-Chip und Linux (`cargo check`) | ohne Fehler; dort noch nie gelaufen |

Nicht geprüft: das Spiel selbst über den Übersetzer, die französische Version.
In der deutschen Version bleibt ein Befehl bei 0x402805 unübersetzt. Dort liegt eine Sprungtabelle, kein Code.

## Wie unsere Eingriffe übertragen werden

| Heute (Windows, 32 Bit) | Mit Übersetzer |
|---|---|
| `rd`/`wr` an einer Adresse | dieselbe Adresse im Adressraum des Spiels (`Memory`) |
| `redirect` (Aufrufstellen) | gleich; die Stellen werden `Smc::find` vorher genannt |
| `detour` (ganze Funktionen) | `hooks` und `call_original` |
| `func!` (Funktion des Spiels rufen) | Argumente auf den Stapel des Spiels, dann `rt::run` |
| `extern "C"`/`"system"`-Funktionen, die das Spiel ruft | Nummer statt Adresse, Argumente vom Stapel des Spiels |
| eigener Maschinencode in `cheats.rs` | als `hooks` neu |
| Zeiger auf unsere Daten, die das Spiel bekommt | müssen im Adressraum des Spiels liegen |

## Stufen

Bis einschließlich Stufe 5 lässt sich alles als 64-Bit-Programm unter Windows testen.

1. **Zugriffsschicht**: `mem.rs` für beide Wege, damit HUD, Cheats, Zoom usw. nur einmal existieren.
2. **Spiel startet**: Speicher, Dateien, Threads, Registry, Fenster (aus future_rust_cop: `kernel32`,
   `user32`, `advapi32`, `window`, zusammen etwa 4500 Zeilen als Vorlage).
3. **Bild**: unser `glide`, `ddraw`, `gl` auf 64 Bit und ein Fenster, das es auf allen Systemen gibt (etwa 1300 eigene Zeilen).
4. **Ton, Eingabe, Videos**: `dsound`, Teile von `dinput`, `dshow` und der MPEG-Decoder als Vorlage (etwa 3000 bis 4000 Zeilen).
5. **Unsere Erweiterungen**: HUD, Radar, Clips, Zoom, Cheats, Menüs. Die Menüs zeichnet heute GDI+, das gibt es nur unter Windows.
6. **Launcher und Paket**: Tauri läuft auf dem Mac. Offen ist, wie das Spiel dort im Launcher-Fenster
   erscheint: Unter Windows ist es ein Kindfenster eines anderen Prozesses, das gibt es auf dem Mac so nicht.
   Ziel bleibt, dass nie zwei Fenster zu sehen sind. App und DMG baut GitHub Actions.

## Vor der ersten Veröffentlichung

- Lizenzen von Cranelift und den übrigen neuen Bibliotheken in `third_party/rust-crates.txt` ergänzen,
  beim MPEG-Decoder auch pl_mpeg und kjmp2 nennen.
- Auf einem echten Mac spielen. GitHub Actions kann bauen und die Tests ausführen, aber nicht spielen.

## Auf dem Mac weitermachen

Stand: Der Übersetzer ist da, von den Stufen oben ist noch keine begonnen. Auf dem Mac baut bisher nur
`translator/`; `src-tauri/` gibt es noch nur für Windows.

Nötig sind die Xcode Command Line Tools (`xcode-select --install`) und Rust (<https://rustup.rs>).

```sh
git clone -b macos https://github.com/xen-uistudio/PrecinctRedux.git
cd PrecinctRedux/translator
cargo test --release
cargo run --release --example probe -- /pfad/zu/FCopLAPD.exe
```

Die Spieldateien sind nicht im Repository. Den Ordner `game_files` vom Windows-PC kopieren (in das
Hauptverzeichnis, Git übergeht ihn) und nie committen.

Zuerst klären:

1. Bestehen die Tests und `probe` auf dem Apple-Chip? Das ist der erste echte Lauf dort.
2. Danach Stufe 1. Die Windows-Version darf dabei nicht kaputtgehen; bauen und testen lässt sie sich nur unter Windows.

Regeln: Originaldateien des Spiels nie verändern oder ausliefern. Oberfläche deutsch und englisch.
Alles soll sich wie ein einziges Programm anfühlen.
