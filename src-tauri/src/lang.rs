//! Die Sprache unserer Oberfläche: Deutsch steht im Code, Englisch hier. Sprache, Stimmen und
//! Texte des Spiels selbst gehören zur Spielfassung und bleiben davon unberührt.

use crate::registry;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// In registry.txt, für das Spiel ohne Launcher: 0 Deutsch, 1 Englisch.
const SETTING: &str = "Language";
static ENGLISH: AtomicBool = AtomicBool::new(false);

#[link(name = "kernel32")]
extern "system" { fn GetUserDefaultUILanguage() -> u16; }

pub fn code() -> &'static str {
    if ENGLISH.load(Relaxed) { "en" } else { "de" }
}

/// "de" oder "en"; alles andere: wie Windows.
pub fn choose(code: &str) {
    let english = match code.trim() { "de" => false, "en" => true, _ => unsafe { GetUserDefaultUILanguage() & 0x3ff != 7 } };
    ENGLISH.store(english, Relaxed);
}

/// Aus registry.txt des geöffneten Spielordners.
pub fn load() {
    choose(match registry::number(registry::OWN, SETTING) { Some(0) => "de", Some(_) => "en", None => "" });
}
pub fn store() {
    registry::set_number(registry::OWN, SETTING, ENGLISH.load(Relaxed) as u32);
    registry::save();
}

/// Der Text in der gewählten Sprache.
pub fn tr(de: &str) -> &str {
    if !ENGLISH.load(Relaxed) { return de; }
    TEXTS.iter().find(|t| t.0 == de).map_or(de, |t| t.1)
}

const TEXTS: &[(&str, &str)] = &[
    // Startmenü
    ("Neues Spiel", "New game"), ("Spiel laden", "Load game"), ("Spiel speichern", "Save game"), ("Netzwerk einrichten", "Host network game"),
    ("Netzwerk beitreten", "Join network game"), ("Einstellungen", "Settings"), ("Hilfe", "Help"), ("Beenden", "Quit"),
    ("Bildformat", "Picture format"), ("Verbrecherjagd", "Crime War"), ("Revierkampf", "Precinct Assault"), ("1 Spieler", "1 player"), ("2 Spieler", "2 players"),
    ("Ihr Auftrag", "Briefing"), ("EINSATZ WIRD GELADEN", "LOADING MISSION"), ("Einsatz", "Mission"), ("geschafft", "completed"),
    ("Gegner", "Opponent"), ("Spieler 1", "Player 1"), ("Spieler 2", "Player 2"), ("Stufe", "Level"), ("Profi", "Expert"), ("Leicht", "Easy"),
    ("Ausrüstung", "Loadout"), ("Schwierigkeit", "Difficulty"), ("Feuerrate", "Fire rate"), ("Schaden", "Damage"), ("Unbekannt", "Unknown"),
    // Waffen, wie in der US-Fassung
    ("Automatikkanone", "Mini Gun"), ("Flammenwerfer", "Flame Thrower"), ("Elektrokanone", "Electric Gun"), ("Schutzschild", "Riot Shield"),
    ("Hellfire-Rakete", "Hellfire"), ("Strahlenkanone", "Beam Cannon"), ("Schnellrakete", "Ant Missile"), ("Fusionstorpedo", "Fusion Torpedo"), ("Roboterhund", "Robo Dog"),
    ("Mörser", "Mortar"), ("Plasmafackel", "Plasma Flare"), ("Minen", "Mine"), ("Schockwelle", "Shockwave"), ("Granaten", "Grenade"),
    ("Leichte Waffe", "Light weapon"), ("Schwere Waffe", "Heavy weapon"), ("Spezialwaffe", "Special weapon"), ("Gewehr", "Light weapon"), ("Waffe", "Weapon"),
    // Pause und Cheats
    ("Weiterspielen", "Resume"), ("Steuerung", "Controls"), ("Mission abbrechen", "Abort mission"), ("PAUSE", "PAUSED"),
    ("Mission wirklich abbrechen?", "Really abort the mission?"), ("Nein", "No"), ("Ja", "Yes"), ("Zurück", "Back"),
    ("Unsterblichkeit", "Invincibility"), ("Unendlich Munition", "Unlimited ammo"), ("Ein", "On"), ("Aus", "Off"),
    // Einstellungen
    ("Mausempfindlichkeit", "Mouse sensitivity"), ("Helligkeit in Missionen", "Mission brightness"), ("Soundeffekte", "Sound effects"), ("Musik", "Music"),
    ("Texturen glätten", "Smooth textures"), ("Texturen entzerren", "Correct perspective"), ("Flüssige Bewegung", "Smooth motion"), ("Doppelte Auflösung", "Double resolution"),
    ("Startmenü", "Start menu"),
    // Laden und Speichern
    ("Laden", "Load"), ("Überschreiben", "Overwrite"), ("Speichern", "Save"), ("Spiel", "Game"), ("Dieser Platz ist leer", "This slot is empty"),
    ("Bitte einen Namen eingeben", "Please enter a name"), ("Speichern ist fehlgeschlagen", "Saving failed"), ("gespeichert", "saved"),
    ("Geschaffte Einsätze der Verbrecherjagd rechts im Feld", "Completed Crime War missions shown on the right"), ("leer", "empty"),
    ("Platz wählen, Doppelklick lädt sofort", "Pick a slot, double-click to load right away"), ("Platz wählen und Namen eintippen", "Pick a slot and type a name"),
    // Tasten
    ("Standard", "Defaults"), ("Abbrechen", "Cancel"), ("Taste", "Key"), ("Zweite Taste", "Second key"), ("war bisher:", "was bound to:"),
    ("Standardbelegung geladen, OK speichert sie", "Defaults loaded, OK saves them"), ("Taste drücken …", "Press a key …"),
    ("Maus nach links", "Mouse left"), ("Maus nach rechts", "Mouse right"),
    ("Taste oder Maustaste drücken, Esc bricht ab", "Press a key or mouse button, Esc cancels"), ("Klick ändert eine Taste, Rechtsklick löscht sie", "Click changes a key, right-click clears it"),
    ("Vorwärts", "Forward"), ("Rückwärts", "Backward"), ("Seitwärts links", "Strafe left"), ("Seitwärts rechts", "Strafe right"),
    ("Nach links drehen", "Turn left"), ("Nach rechts drehen", "Turn right"), ("Springen", "Jump"), ("Aktion", "Action"), ("Ziel wechseln", "Switch target"),
    ("Karte", "Map"), ("Kamera", "Camera"), ("Verwandeln", "Transform"),
    ("Linke Maustaste", "Left mouse button"), ("Rechte Maustaste", "Right mouse button"), ("Mittlere Maustaste", "Middle mouse button"), ("Maustaste 4", "Mouse button 4"), ("Maustaste 5", "Mouse button 5"),
    ("Rücktaste", "Backspace"), ("Eingabe", "Enter"), ("Umschalt", "Shift"), ("Strg", "Ctrl"), ("Feststelltaste", "Caps Lock"), ("Leertaste", "Space"),
    ("Bild auf", "Page Up"), ("Bild ab", "Page Down"), ("Ende", "End"), ("Pos1", "Home"), ("Links", "Left"), ("Hoch", "Up"), ("Rechts", "Right"), ("Runter", "Down"),
    ("Einfg", "Insert"), ("Entf", "Delete"), ("Linke Windows-Taste", "Left Windows key"), ("Rechte Windows-Taste", "Right Windows key"), ("Menütaste", "Menu key"),
    ("Ziffernblock", "Numpad"), ("Num", "Num Lock"), ("Rollen", "Scroll Lock"),
    // Launcher
    ("Deutsch", "German"), ("Französisch", "French"), ("(eigener Ordner)", "(own folder)"),
    ("Importiere die Spieldaten von deiner CD, aus einem Abbild oder einem Ordner.", "Import the game data from your CD, an image or a folder."),
    ("CD-Abbild oder ZIP wählen", "Choose a CD image or ZIP"), ("CD-Abbild oder ZIP", "CD image or ZIP"), ("Alle Dateien", "All files"),
    ("Ordner mit den Spieldaten wählen", "Choose the folder with the game data"), ("Ordner mit FCopLAPD.exe wählen", "Choose the folder with FCopLAPD.exe"),
    ("Der Ordner für die Spieldaten ist nicht erreichbar.", "The folder for the game data is not accessible."), ("Es läuft schon ein Import.", "An import is already running."),
    ("Diese Aktion gibt es nicht", "There is no such action"), ("Kein Spielordner gewählt", "No game folder selected"),
    ("Das Spiel wurde unerwartet beendet. Näheres steht in precinctredux.log im Spielordner.", "The game ended unexpectedly. Details are in precinctredux.log in the game folder."),
    // Fehler
    ("Der Import ist fehlgeschlagen:", "The import failed:"), ("Die Spieldaten sind unvollständig. Es fehlt:", "The game data is incomplete. Missing:"),
    ("Darin ist kein Future Cop: L.A.P.D. zu finden (FCopLAPD.exe und febmp.bin fehlen).", "No Future Cop: L.A.P.D. found in there (FCopLAPD.exe and febmp.bin are missing)."),
    ("FCopLAPD.exe fehlt.", "FCopLAPD.exe is missing."), ("Diese Fassung von FCopLAPD.exe wird nicht unterstützt.", "This version of FCopLAPD.exe is not supported."),
    ("FCopLAPD.exe wurde in diesem Ordner nicht gefunden.", "FCopLAPD.exe was not found in this folder."),
    ("Der Spielprozess ließ sich nicht starten: der Speicher bei 0x400000 ist belegt. Ein Neustart von Windows hilft.", "The game process could not be started: the memory at 0x400000 is in use. Restarting Windows helps."),
    ("Interner Fehler:", "Internal error:"), ("Der Launcher lässt sich nicht öffnen:", "The launcher cannot be opened:"),
    ("Die Datei ist beschädigt oder unvollständig.", "The file is damaged or incomplete."), ("Die Datei ist leer.", "The file is empty."),
    ("Das ist kein lesbares CD-Abbild und keine ZIP-Datei.", "This is not a readable CD image or ZIP file."), ("In der CUE-Datei steht kein Abbild.", "The CUE file does not name an image."),
    ("In diesem Ordner liegen zu viele Dateien. Wähle den Ordner des Spiels selbst.", "There are too many files in this folder. Choose the folder of the game itself."),
    ("Das Abbild ist beschädigt.", "The image is damaged."), ("Die ZIP-Datei ist beschädigt oder unvollständig.", "The ZIP file is damaged or incomplete."), ("Die ZIP-Datei ist beschädigt.", "The ZIP file is damaged."),
    ("ZIP-Dateien über 4 GB werden nicht unterstützt.", "ZIP files over 4 GB are not supported."), ("Die ZIP-Datei enthält zu viele Dateien.", "The ZIP file contains too many files."),
    ("Die ZIP-Datei ist mit einem Passwort geschützt.", "The ZIP file is password protected."), ("Die ZIP-Datei benutzt ein Packverfahren, das nicht unterstützt wird.", "The ZIP file uses an unsupported compression method."),
];
