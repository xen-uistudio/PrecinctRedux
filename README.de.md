# Precinct Redux

[English](README.md) · **Deutsch**

> [!IMPORTANT]
> **Inoffizielles Fanprojekt.** *Future Cop: L.A.P.D.* samt Namen und Markenrechten gehört **Electronic Arts Inc.**
> Precinct Redux steht in keiner Verbindung zu Electronic Arts, wird von Electronic Arts weder unterstützt noch
> gebilligt und enthält keine Dateien des Originalspiels. Siehe [Haftungsausschluss](#haftungsausschluss-und-rechte-am-original).

Inoffizielle Modernisierung von *Future Cop: L.A.P.D.* (1998): mit Maus und Tastatur unter Windows, in Rust mit
einem Tauri-Launcher. Bis Version 0.3.0 hieß das Projekt FutureCop.
Eine einzige EXE von rund 4 MB, ohne .NET oder andere Laufzeit; der Launcher nutzt WebView2, das zu
Windows 11 gehört.

**Die Idee:** das Spiel so weit wie möglich modernisieren, ohne die Originaldateien auf der Festplatte zu
ändern oder mitzuliefern. Steuerung, Menüs, HUD und Grafik werden beim Spielen im Speicher
verbessert; auf die Festplatte kommen nur Spielstände, Einstellungen und ein Log. Eine eigene Kopie des
Spiels ist nötig.

## Dank an future_rust_cop

Ohne [future_rust_cop](https://github.com/RadiatorTwo/future_rust_cop) von **RadiatorTwo** gäbe es dieses
Projekt nicht. Das Wissen über Adressen und Aufbau des Spiels stammt von dort, und Teile unseres Codes
bauen darauf auf (MIT, siehe `third_party`).

**Du suchst das Original-Erlebnis?** Wer das originale Gameplay möchte oder mit Controller spielen will,
für den ist [future_rust_cop](https://github.com/RadiatorTwo/future_rust_cop) die erste Anlaufstelle. Es läuft
auch unter Linux und macOS. Precinct Redux ist für alle, die eine modernisierte Fassung mit Maus und Tastatur
möchten.

## Haftungsausschluss und Rechte am Original

**Rechte.** *Future Cop: L.A.P.D.* ist 1998 bei **Electronic Arts** erschienen. Alle Rechte am Original, darunter der Name
„Future Cop: L.A.P.D.“, Marken, Logos, Urheberrecht, Grafik, Ton, Musik, Videos und Programmcode, liegen bei Electronic Arts
Inc. oder den jeweiligen Rechteinhabern. Dieses Projekt erhebt darauf keinerlei Anspruch. Der Name des Originals steht hier
nur, um zu sagen, mit welchem Spiel Precinct Redux funktioniert.

**Keine Verbindung.** Precinct Redux ist ein inoffizielles Fanprojekt. Es steht in keiner Verbindung zu Electronic Arts und wird
von Electronic Arts weder unterstützt noch gebilligt oder gefördert. Dasselbe gilt für das Los Angeles Police Department und
die Stadt Los Angeles. Alle übrigen Namen und Marken gehören ihren Inhabern.

**Keine Spielinhalte.** Weder dieses Repository noch die Releases enthalten Dateien des Originalspiels. Nötig ist eine eigene,
rechtmäßig erworbene Kopie. Bitte hier nicht nach Spieldateien fragen und keine weitergeben.

**Keine Gewähr.** Das Programm wird so bereitgestellt, wie es ist, ohne jede Gewährleistung, und die Nutzung erfolgt auf eigene
Gefahr. Soweit gesetzlich zulässig, haftet der Autor nicht für Schäden, etwa verlorene Spielstände. Es gelten die Abschnitte 15
bis 17 der [GPLv3](LICENSE).

**Für Rechteinhaber.** Wenn etwas hier deine Rechte verletzt, eröffne bitte ein
[Issue](https://github.com/xen-uistudio/PrecinctRedux/issues). Wir kümmern uns zeitnah darum.

## Hoffnung auf ein Release bei GOG

Wir hoffen, dass *Future Cop: L.A.P.D.* eines Tages offiziell bei [GOG](https://www.gog.com) neu
erscheint, damit jeder das Spiel wieder einfach und legal kaufen kann. Dann möchten wir auch diese
Fassung hier unterstützen. Das ist nur ein Wunsch: Das Projekt steht in keiner Verbindung zu GOG, und
von solchen Plänen ist uns nichts bekannt.

## Spieldateien

Das Programm enthält keine Spieldateien. Der Launcher importiert sie aus einer eigenen Kopie des
Spiels: CD-Abbild (ISO 9660 oder UDF, `iso`, `bin`, `cue`, `img`), ZIP (auch mit einem Abbild darin)
oder Ordner, über die Knöpfe oder mit der Maus ins Fenster gezogen. US, Deutsch und Französisch werden
erkannt; geprüft sind Deutsch und US.

Jede Fassung liegt danach in `%LOCALAPPDATA%\precinctredux.launcher\spiele\<Fassung>` mit eigenen
Spielständen. Ein erneuter Import ersetzt nur die Spieldateien. Ohne Import geht es mit einem
Ordner `game_files\FCopLAPD` neben dem Programm (Videos in `game_files\Video`) oder einem im Launcher
gewählten Ordner.

## Herunterladen und spielen

![Precinct Redux im Einsatz](docs/images/de/mission.jpg)

**Neu hier?** Die [bebilderte Anleitung](docs/HOWTO.de.md) führt dich vom Herunterladen bis zum ersten Einsatz.

1. Das ZIP aus den [Releases](https://github.com/xen-uistudio/PrecinctRedux/releases) laden und entpacken.
2. `PrecinctRedux.exe` starten.
3. Im Launcher das eigene CD-Abbild, eine ZIP oder den Spielordner importieren und auf „Spielen“ klicken.

Bisher gibt es das Programm nur für Windows. Die EXE ist nicht signiert, Windows kann beim ersten
Start warnen.

## Bauen und starten

Nötig sind Rust und die C++-Buildtools von Visual Studio (x86); npm oder tauri-cli braucht es nicht.

    rustup target add i686-pc-windows-msvc
    cd src-tauri
    cargo build --release
    target\i686-pc-windows-msvc\release\PrecinctRedux.exe

Ohne Angaben öffnet sich der Launcher: Import, Fassung, Sprache (Deutsch oder
Englisch; anfangs wie Windows, gemerkt in `sprache.txt`), Einstellungen, Tastenbelegung, Spielen. Das
Spiel läuft im selben Fenster; „Beenden“ im Spiel führt zurück zum Launcher, das X schließt alles.
`PrecinctRedux.exe --play` oder `PrecinctRedux.exe <Spielordner>` startet das Spiel direkt in einem eigenen
Fenster, `PrecinctRedux.exe --import <Quelle> <Zielordner>` importiert ohne Oberfläche.
Gesucht wird `game_files\FCopLAPD` neben der EXE und in allen Ordnern darüber.

## Steuerung

| Taste | Wirkung |
|---|---|
| Maus links / rechts | drehen |
| W / S | vorwärts, zurück |
| A / D oder Pfeil links / rechts | seitwärts, so schnell wie vorwärts |
| Leertaste oder linke Maustaste | leichte Waffe |
| Alt oder rechte Maustaste | schwere Waffe |
| Strg oder mittlere Maustaste | Spezialwaffe |
| Z | springen |
| E | Aktion |
| Q | Ziel wechseln |
| M | Karte |
| Tab | Kamera |
| Mausrad | herauszoomen |
| C | verwandeln |
| Esc | Pause |

Esc öffnet das Pausenmenü im Spielbild (Weiterspielen, Steuerung, Einstellungen, Cheats,
Mission abbrechen). Dieselben Einstellungen stehen im Startmenü unter Einstellungen,
dort auch die Steuerung, und im Launcher. Die Tastenbelegung steht in `registry.txt` (`Key...`) und
gilt für Spieler 1.

Das Bildformat ist 16:9, 16:10 oder 4:3 („Bildformat“ in den Einstellungen, anfangs das, das am besten zum
Bildschirm passt). Im Breitbild sieht man an den Seiten mehr von der Welt, nichts wird verzerrt, und die
Anzeigen rücken an die Ränder. Das Fenster lässt sich beliebig ziehen und maximieren und behält das gewählte
Format. Missionen werden in der Auflösung des Fensters gezeichnet. Der Launcher merkt sich die Größe in `fenster.txt`, ein direkt
gestartetes Spiel in `registry.txt` (`WindowWidth`).

## Wie es funktioniert

Der originale 32-Bit-Code des Spiels läuft direkt in einem eigenen Prozess, den die EXE
von sich selbst startet. Wir legen die EXE an ihre
feste Adresse 0x400000 und verbinden ihre Importe: das meiste geht an Windows, der Rest an uns.

| Ordner | Inhalt |
| --- | --- |
| `ui` | Oberfläche des Launchers (HTML, CSS, JavaScript ohne Bauschritt); `lang.js` hat die englischen Texte |
| `src-tauri` | das Programm in Rust, Einstellungen von Tauri, Adresstabellen der Spielfassungen in `data` |
| `third_party` | Lizenzen von future_rust_cop und den Rust-Bibliotheken |
| `game_files` | deine eigenen Spieldateien, falls du ohne Import arbeitest; nie im Repository |

In `src-tauri/src`:

| Ordner oder Datei | Aufgabe |
| --- | --- |
| `main.rs` | Aufruf: Launcher oder Spielprozess |
| `launcher/` | Launcher (`mod.rs`), Abbilder, ZIP und Ordner lesen (`archive`), Spieldateien auswählen und ablegen (`import`), das gemeinsame Fenster (`host`), Spielprozess starten und dessen Speicher reservieren (`start`) |
| `runtime/` | der Spielprozess (`game`), EXE laden und Version erkennen (`image`), Adressen und Umleitungen (`mem`), Importe und Ersatzfunktionen (`imports`), Windows-Aufrufe (`native`), `registry.txt` (`registry`), Log (`log`), Abhilfe gegen Abstürze des Originals (`repair`) |
| `video/` | Menüs und Ladebilder (`ddraw`), 3dfx Glide auf OpenGL 3.3 (`glide`, `gl`, `shaders`), Fenstergröße und Bildformat (`window`), Breitbild (`wide`), Videos über DirectShow (`movie`), entzerrte Texturen (`depth`, `walker`), Zwischenbilder bei gleichbleibend 37,5 Logikschritten je Sekunde (`smooth`) |
| `hud/` | modernes HUD (`mod.rs`), Radar, Waffensymbole (`icons`), hochgerechnete Einblendungen (`film`) |
| `input/` | Mausdrehung, Tastenbelegung (`controls`), Tempo seitwärts (`strafe`), Mausrad (`zoom`) |
| `menu/` | Menüfläche (`overlay`) und Zeichnen mit GDI+ (`canvas`), Startmenü, Pausenmenü und die einzelnen Seiten; Spielstände in `save.cfg`, Format des Originals |
| `cheats.rs`, `settings.rs`, `lang.rs` | Cheats, Einstellungen, englische Texte (Deutsch steht im Code) |
| `testing.rs` | Bilder und Eingaben für automatische Prüfungen |

Prüfen: `FC_TRACE=1` (alle Windows-Aufrufe), `FC_SHOT=Ordner` (Bilder), `FC_INPUT` (Eingaben,
siehe `testing.rs`), `FC_CORE` (Prozessorkern), `FC_DATA` (Datenordner des Launchers), `PrecinctRedux.exe --check-start`. Das Log ist `precinctredux.log` im Spielordner.

## Offen

1. Randloses Vollbild
2. Netzwerkspiel (DirectPlay)
3. Französische Fassung prüfen; unsere Menüs gibt es nur auf Deutsch und Englisch

## Lizenz

Precinct Redux gibt es unter zwei Lizenzen, siehe [LICENSING.md](LICENSING.md) (englisch):

- **[GPLv3](LICENSE)** für alle, kostenlos: benutzen, ändern, weitergeben. Wer eine Fassung weitergibt, muss auch ihren
  Quellcode unter der GPLv3 bereitstellen.
- **[Kommerzielle Lizenz](COMMERCIAL.md#kommerzielle-lizenz)** nach Vereinbarung, zum Beispiel für eine Veröffentlichung ohne Quellcode auf Steam oder GOG.

Beide gelten nicht für das Originalspiel, dessen Rechte bei Electronic Arts liegen: Seine Dateien, auch `FCopLAPD.exe`
und CD-Abbilder, gehören nicht in dieses Repository und nicht in ein Release. Wer die fertige EXE weitergibt, legt
`LICENSE`, `LICENSING.md` und den Ordner `third_party` mit den Lizenzen von future_rust_cop und der benutzten
Rust-Bibliotheken dazu und nennt, wo der Quellcode steht. Für Beiträge gilt [CONTRIBUTING.md](CONTRIBUTING.md).
