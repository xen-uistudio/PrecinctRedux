//! Tastenbelegung mit zwei Plätzen je Aktion (virtuelle Tastencodes, 0 = frei). In der Tabelle des
//! Spiels stehen nur Platzhalter; fragt es einen ab, sehen wir hier nach. Gespeichert in registry.txt.

use crate::{imports, lang::tr, mem::*, native::*, registry};

/// Die Aktionen in der Reihenfolge der Belegungstabelle des Spiels; Verwandeln kommt von uns dazu.
pub const COUNT: usize = 15;
const NAMES: [&str; COUNT] = ["Forward", "Back", "TurnRight", "TurnLeft", "Light", "Use", "Special", "Jump", "Map", "Camera", "Left", "Right", "Heavy", "Target", "Transform"];
pub const TURN_RIGHT: usize = 2;
pub const TURN_LEFT: usize = 3;
const USE: usize = 5;
const LEFT: usize = 10;
const RIGHT: usize = 11;
const TARGET: usize = 13;
const TRANSFORM: usize = 14;
const PLACEHOLDER: i32 = 0x100;

/// Reihenfolge und Text in den Menüs.
pub const ROWS: [(usize, &str); COUNT] = [
    (0, "Vorwärts"), (1, "Rückwärts"), (LEFT, "Seitwärts links"), (RIGHT, "Seitwärts rechts"),
    (TURN_LEFT, "Nach links drehen"), (TURN_RIGHT, "Nach rechts drehen"),
    (4, "Leichte Waffe"), (12, "Schwere Waffe"), (6, "Spezialwaffe"), (7, "Springen"),
    (USE, "Aktion"), (TARGET, "Ziel wechseln"), (8, "Karte"), (9, "Kamera"), (TRANSFORM, "Verwandeln"),
];

pub type Keys = [[u8; 2]; COUNT];

pub const DEFAULTS: Keys = [
    [b'W', 0], [b'S', 0], [0, 0], [0, 0], [0x20, 1], [b'E', 0], [0x11, 4], [b'Z', 0], [b'M', 0], [0x09, 0],
    [b'A', 0x25], [b'D', 0x27], [0x12, 2], [b'Q', 0], [b'C', 0],
];

static TABLE: Addr = Addr::new(0x511c20);
static PLAYERS: Addr = Addr::new(0x511fd0);
pub static mut KEYS: Keys = DEFAULTS;
static mut PULSE: i64 = 0;
static mut WAS_DOWN: bool = false;
static mut CHANGING: bool = false;

/// Die Belegung aus registry.txt.
pub fn stored() -> Keys {
    std::array::from_fn(|i| registry::number(registry::OWN, &format!("Key{}", NAMES[i])).map_or(DEFAULTS[i], |v| [v as u8, (v >> 8) as u8]))
}

pub fn store(keys: &Keys) {
    for (name, k) in NAMES.iter().zip(keys) {
        registry::set_number(registry::OWN, &format!("Key{name}"), k[0] as u32 | (k[1] as u32) << 8);
    }
    registry::save();
}

pub unsafe fn load() {
    KEYS = stored();
}

/// Trägt die Platzhalter für Spieler 1 ein.
pub unsafe fn install() {
    for i in 0..TRANSFORM {
        wr(TABLE.at() + 8 * i, [0, PLACEHOLDER + i as i32]); // 0: Tastatur
    }
}

/// Beantwortet die Tastenabfrage des Spiels.
pub unsafe fn down(key: i32) -> bool {
    let a = key - PLACEHOLDER;
    if !(0..TRANSFORM as i32).contains(&a) { return imports::key_down(key); }
    let a = a as usize;
    if a == USE { transform(); } // wird im selben Durchgang vor "Ziel wechseln" gefragt
    // die große Karte verschiebt das Spiel mit den Drehtasten: dort zählt auch seitwärts
    if (a == TURN_LEFT && pressed(LEFT) || a == TURN_RIGHT && pressed(RIGHT)) && map_open() { return true; }
    pressed(a) || CHANGING && (a == USE || a == TARGET)
}

unsafe fn map_open() -> bool {
    let actor: usize = PLAYERS.rd();
    actor != 0 && rd::<u8>(rd::<usize>(actor + 0xac) + 0x310) != 0
}

unsafe fn pressed(a: usize) -> bool {
    KEYS[a].iter().any(|&k| k != 0 && imports::key_down(k as i32))
}

/// Das Spiel verwandelt den Roboter, solange Aktion und Ziel wechseln zusammen gehalten sind, beim
/// Halten also immer hin und her. Ein Druck auf unsere Taste hält beide nur, bis es losgeht.
unsafe fn transform() {
    let down = pressed(TRANSFORM);
    if down && !WAS_DOWN { PULSE = now_ms() + 500; }
    WAS_DOWN = down;
    let actor: usize = PLAYERS.rd();
    if actor == 0 || rd::<i8>(rd::<usize>(actor + 0xac) + 0xc0) != 0 { PULSE = 0; }
    CHANGING = now_ms() < PULSE;
}

pub fn name(key: u8) -> String {
    match key {
        0 => "–", 1 => tr("Linke Maustaste"), 2 => tr("Rechte Maustaste"), 4 => tr("Mittlere Maustaste"), 5 => tr("Maustaste 4"), 6 => tr("Maustaste 5"),
        0x08 => tr("Rücktaste"), 0x09 => "Tab", 0x0d => tr("Eingabe"), 0x10 => tr("Umschalt"), 0x11 => tr("Strg"), 0x12 => "Alt",
        0x13 => "Pause", 0x14 => tr("Feststelltaste"), 0x20 => tr("Leertaste"), 0x21 => tr("Bild auf"), 0x22 => tr("Bild ab"),
        0x23 => tr("Ende"), 0x24 => tr("Pos1"), 0x25 => tr("Links"), 0x26 => tr("Hoch"), 0x27 => tr("Rechts"), 0x28 => tr("Runter"),
        0x2d => tr("Einfg"), 0x2e => tr("Entf"), 0x5b => tr("Linke Windows-Taste"), 0x5c => tr("Rechte Windows-Taste"), 0x5d => tr("Menütaste"),
        0x6a => return format!("{} *", tr("Ziffernblock")), 0x6b => return format!("{} +", tr("Ziffernblock")), 0x6d => return format!("{} -", tr("Ziffernblock")), 0x6e => return format!("{} ,", tr("Ziffernblock")), 0x6f => return format!("{} /", tr("Ziffernblock")),
        0x90 => tr("Num"), 0x91 => tr("Rollen"),
        b'0'..=b'9' | b'A'..=b'Z' => return (key as char).into(),
        0x60..=0x69 => return format!("{} {}", tr("Ziffernblock"), key - 0x60),
        0x70..=0x87 => return format!("F{}", key - 0x6f),
        // Satzzeichen und Umlaute liegen je nach Tastatur anders
        _ => return match unsafe { MapVirtualKeyW(key as u32, 2) } {
            c @ 33..=0xffff => char::from_u32(c).unwrap_or('?').into(),
            _ => format!("{} {key}", tr("Taste")),
        },
    }.into()
}

/// Der Hinweis, dass die Taste bisher etwas anderes tat.
pub fn was(key: u8, before: &str) -> String {
    format!("{} {} {}", name(key), tr("war bisher:"), tr(before))
}

/// Belegt einen Platz. Eine Taste gehört immer nur zu einer Aktion; liefert, was sie vorher war.
pub fn assign(keys: &mut Keys, action: usize, slot: usize, key: u8) -> Option<&'static str> {
    let mut before = None;
    for (other, text) in ROWS {
        for k in keys[other].iter_mut().filter(|k| **k == key) {
            *k = 0;
            if other != action { before = Some(text); }
        }
    }
    keys[action][slot] = key;
    before
}
