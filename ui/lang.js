'use strict';
// Die Sprache der Oberfläche: Deutsch steht in index.html und main.js, Englisch hier. Was aus dem
// Programm kommt (Tasten, Fehler, Fassungen), übersetzt src/lang.rs.
const ENGLISH = {
  'Start': 'Home', 'Einstellungen': 'Settings', 'Steuerung': 'Controls', 'Spielen': 'Play', 'Bereiche': 'Sections', 'Sprache': 'Language',
  'Spielfassung': 'Game version', 'Spieldaten importieren': 'Import game data', 'Import': 'Import',
  'Vorhandenen Ordner ohne Import benutzen': 'Use an existing folder without importing',
  'Aus einem CD-Abbild (ISO, BIN), einer ZIP oder einem Ordner von Future Cop: L.A.P.D. (1998). Du kannst die Datei auch hierher ziehen.': 'From a CD image (ISO, BIN), a ZIP or a folder of Future Cop: L.A.P.D. (1998). You can also drop the file here.',
  'Inoffizielles Fanprojekt, keine Verbindung zu Electronic Arts. „Future Cop: L.A.P.D.“ samt Namen und Markenrechten gehört Electronic Arts Inc. oder den jeweiligen Rechteinhabern. Keine Gewähr.': 'Unofficial fan project, not affiliated with Electronic Arts. “Future Cop: L.A.P.D.”, including its name and trademarks, belongs to Electronic Arts Inc. or their respective owners. No warranty.',
  'Datei wählen': 'Choose file', 'Ordner wählen': 'Choose folder',
  'Maus und Bild': 'Mouse and picture', 'Lautstärke': 'Volume', 'Aussehen': 'Appearance', 'Grafik': 'Graphics',
  'Mausempfindlichkeit': 'Mouse sensitivity', 'Helligkeit in Missionen': 'Mission brightness', 'Soundeffekte': 'Sound effects', 'Musik': 'Music', 'Videos': 'Videos',
  'Modernes Startmenü': 'Modern start menu', 'Modernes HUD': 'Modern HUD', 'Flüssige Bewegung': 'Smooth motion',
  'Bildformat': 'Picture format', 'Texturen glätten': 'Smooth textures', 'Texturen entzerren': 'Correct perspective', 'Doppelte Auflösung': 'Double resolution',
  'Standardbelegung': 'Default keys', 'Standardbelegung geladen.': 'Default keys loaded.', 'Bewegung': 'Movement', 'Waffen und Ziel': 'Weapons and targeting', 'Aktionen und Ansicht': 'Actions and view',
  'Klick ändert eine Taste, Rechtsklick löscht sie.': 'Click changes a key, right-click clears it.',
  'Drücken …': 'Press …', 'Taste oder Maustaste drücken, Esc bricht ab.': 'Press a key or mouse button, Esc cancels.', 'Taste': 'Key', 'zweite Taste': 'second key',
  'Noch keine Spieldaten vorhanden': 'No game data yet', 'Bereit für den Einsatz': 'Ready for duty', 'Spieldaten fehlen noch': 'Game data missing', 'Import läuft': 'Importing',
  'Spiel wird gestartet …': 'Starting the game …', 'Loslassen, um die Spieldaten zu importieren': 'Drop to import the game data',
};
let language = 'de';
const tr = text => language === 'en' ? ENGLISH[text] ?? text : text;

// die festen Texte der Seite mit ihrem deutschen Wortlaut
const FIXED = [];
for (const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_ALL); walk.nextNode();) {
  const n = walk.currentNode;
  if (n.nodeType === Node.TEXT_NODE && ENGLISH[n.data.trim()]) { const text = n.data.trim(); FIXED.push(() => { n.data = tr(text); }); }
  if (n.ariaLabel && ENGLISH[n.ariaLabel]) { const text = n.ariaLabel; FIXED.push(() => { n.ariaLabel = tr(text); }); }
}
function speak(code) {
  language = code;
  document.documentElement.lang = code;
  for (const f of FIXED) f();
}
