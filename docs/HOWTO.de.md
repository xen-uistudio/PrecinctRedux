# So spielst du Precinct Redux

[English](HOWTO.md) · **Deutsch** · [Zurück zur README](../README.de.md)

Vom Herunterladen bis zum ersten Einsatz. Du brauchst Windows und deine eigene Kopie von *Future Cop: L.A.P.D.* (1998);
Precinct Redux enthält keine Spieldateien.

1. [Herunterladen und starten](#1-herunterladen-und-starten)
2. [Spiel importieren](#2-spiel-importieren)
3. [Einstellungen und Steuerung](#3-einstellungen-und-steuerung)
4. [Einsatz starten](#4-einsatz-starten)
5. [Im Einsatz](#5-im-einsatz)
6. [Pausenmenü und Cheats](#6-pausenmenü-und-cheats)
7. [Speichern und laden](#7-speichern-und-laden)
8. [Wenn etwas nicht klappt](#8-wenn-etwas-nicht-klappt)

## 1. Herunterladen und starten

1. Lade das ZIP aus dem [neuesten Release](https://github.com/xen-uistudio/PrecinctRedux/releases/latest).
2. Entpacke es in einen Ordner deiner Wahl.
3. Starte `PrecinctRedux.exe`.

Die EXE ist nicht signiert, Windows kann beim ersten Start warnen. Installieren musst du nichts. Der Launcher benutzt
WebView2, das zu Windows 11 gehört.

## 2. Spiel importieren

![Der Launcher vor dem Import](images/de/launcher-import.jpg)

Rechts oben wechselst du zwischen Deutsch und Englisch. Danach hast du die Wahl:

- **Datei wählen**: ein CD-Abbild (`iso`, `bin`, `cue`, `img`) oder eine ZIP
- **Ordner wählen**: ein Ordner mit dem Spiel, zum Beispiel auf deiner CD
- **Ziehen**: Datei oder Ordner mit der Maus auf das Fenster ziehen

Der Launcher kopiert die nötigen Dateien, dein Original bleibt unverändert. Geprüft sind die deutsche und die US-Fassung,
die französische wird erkannt, ist aber nicht getestet.

![Der Launcher ist bereit](images/de/launcher-ready.jpg)

Steht dort „Bereit für den Einsatz“, klicke auf **Spielen**. Hast du mehrere Fassungen importiert, wählst du sie unter
„Spielfassung“ aus. Jede hat eigene Spielstände.

## 3. Einstellungen und Steuerung

![Einstellungen im Launcher](images/de/launcher-settings.jpg)

Die Vorgaben passen für den Anfang. Diese Punkte lohnen einen Blick:

| Einstellung | Wirkung |
|---|---|
| Mausempfindlichkeit | wie schnell du dich drehst |
| Helligkeit in Missionen | höher stellen, wenn dir die Einsätze zu dunkel sind |
| Bildformat | 16:9, 16:10 oder 4:3; im Breitbild siehst du mehr von der Welt |
| Modernes HUD, modernes Startmenü | ausschalten für das Aussehen des Originals |
| Doppelte Auflösung | glattere Kanten; ausschalten, wenn das Spiel langsam läuft |

![Tastenbelegung im Launcher](images/de/launcher-controls.jpg)

Jede Aktion kann zwei Tasten oder Maustasten haben. Klicke auf ein Feld und drücke die neue Taste; ein Rechtsklick löscht
sie. „Standardbelegung“ stellt alles zurück.

| Taste | Wirkung |
|---|---|
| Maus links / rechts | drehen |
| W / S | vorwärts, zurück |
| A / D | seitwärts |
| Linke Maustaste oder Leertaste | leichte Waffe |
| Rechte Maustaste oder Alt | schwere Waffe |
| Mittlere Maustaste oder Strg | Spezialwaffe |
| Q | Ziel wechseln |
| Z | springen |
| E | Aktion |
| C | verwandeln |
| M | Karte |
| Tab | Kamera |
| Mausrad | herauszoomen |
| Esc | Pause |

## 4. Einsatz starten

Die Videos am Anfang überspringst du mit der Leertaste. Danach erscheint das Startmenü:

![Das Startmenü](images/de/menu.jpg)

1. **Spielart:** „Verbrecherjagd“ ist die Kampagne mit acht Einsätzen. Im „Revierkampf“ trittst du gegen Sky Captain oder
   einen zweiten Spieler an.
2. **Ausrüstung:** Mit den Pfeilen wählst du leichte Waffe, schwere Waffe und Spezialwaffe. Die Balken zeigen Feuerrate und
   Schaden.
3. **Schwierigkeit:** Leicht, Normal oder Profi.
4. **Ihr Auftrag** sagt dir, was zu tun ist, **START** bringt dich hin.

Bei „2 Spieler“ wählt jeder seine eigenen Waffen und seine Schwierigkeit:

![Zwei Spieler](images/de/two-players.jpg)

Deine Tastenbelegung gilt für Spieler 1. Spiele im Netzwerk funktionieren noch nicht.

## 5. Im Einsatz

![Im Einsatz](images/de/mission.jpg)

- **Links oben:** das Radar. Der weiße Pfeil in der Mitte bist du, rote Punkte sind Gegner.
- **Links unten:** deine Lebensenergie, darunter die Munition deiner drei Waffen.
- **Rechts unten:** kurze Meldungen während des Einsatzes.

**C** verwandelt den Roboter in ein Fahrzeug und zurück:

![Beim Verwandeln](images/transform.jpg)

**M** öffnet die Karte. Der weiße Pfeil bist du, rote Zeichen sind Gegner:

![Die Karte](images/map.jpg)

## 6. Pausenmenü und Cheats

![Das Pausenmenü](images/de/pause.jpg)

**Esc** hält den Einsatz an. Auch hier änderst du Steuerung und Einstellungen, alles wirkt sofort. „Mission abbrechen“ führt
zurück ins Startmenü.

![Cheats](images/de/cheats.jpg)

Unter „Cheats“ schaltest du Unsterblichkeit und unendlich Munition ein und wechselst mitten im Einsatz die Waffen. Cheats
gelten, bis du das Spiel beendest.

## 7. Speichern und laden

Gespeichert wird im Startmenü, nicht während eines Einsatzes: **Spiel speichern** wählen, einen der 20 Plätze aussuchen,
einen Namen eintippen und bestätigen. **Spiel laden** holt den Stand zurück, ein Doppelklick lädt sofort.

## 8. Wenn etwas nicht klappt

- **Der Import findet kein Spiel:** In der Quelle müssen `FCopLAPD.exe` und `febmp.bin` liegen.
- **Der Einsatz startet nicht und das Ladebild bleibt stehen:** Achte darauf, dass das Spiel nur einmal läuft, schließe das
  Fenster und starte neu.
- **Das Spiel läuft langsam:** „Doppelte Auflösung“ ausschalten oder das Fenster verkleinern.
- **Etwas anderes:** Öffne ein [Issue](https://github.com/xen-uistudio/PrecinctRedux/issues) und hänge
  `precinctredux.log` an. Die Datei liegt im Spielordner, den der Launcher unter „Spielfassung“ anzeigt. Bitte nie Spieldateien
  anhängen.

---

*Future Cop: L.A.P.D.* samt Namen, Marken und der auf diesen Bildern sichtbaren Grafik gehört Electronic Arts Inc. oder den
jeweiligen Rechteinhabern. Die Bilder zeigen nur die Bedienung von Precinct Redux und fallen nicht unter dessen Lizenz. Das hier ist ein inoffizielles
Fanprojekt, siehe [Haftungsausschluss](../README.de.md#haftungsausschluss-und-rechte-am-original).
