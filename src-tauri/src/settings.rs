//! Unsere eigenen Einstellungen, in registry.txt gespeichert.

use crate::{mem::Addr, registry, window};

/// Das Häkchen "Filter" des Spiels; das Spiel selbst speichert es nie.
static FILTERING: Addr = Addr::new(0x48c154);

/// Name in registry.txt und Vorgabe.
pub const ALL: [(&str, u32); 9] = [("MouseSpeed", 100), ("Brightness", 100), ("Filtering", 1), ("Supersampling", 1), ("PerspectiveTextures", 1), ("SmoothMotion", 1), ("ModernHud", 1), ("ModernMenu", 1), (FORMAT, 0)];
/// Bildformat, Nummer in window::FORMATS; ohne Eintrag das des Bildschirms.
pub const FORMAT: &str = "PictureFormat";

/// In Prozent.
pub static mut MOUSE_SPEED: i32 = 100;
pub static mut BRIGHTNESS: i32 = 100;
/// In doppelter Auflösung zeichnen und verkleinern.
pub static mut DOUBLE: bool = true;
/// Zwischenbilder bis zur Bildrate des Bildschirms.
pub static mut SMOOTH: bool = true;
/// Unser HUD statt dem des Spiels.
pub static mut MODERN_HUD: bool = true;
/// Unser Startmenü statt dem des Spiels.
pub static mut MODERN_MENU: bool = true;
/// Texturen perspektivisch richtig statt verzerrt wie im Original.
pub static mut PERSPECTIVE: bool = true;

pub fn get(i: usize) -> u32 {
    registry::number(registry::OWN, ALL[i].0).unwrap_or_else(|| if ALL[i].0 == FORMAT { window::suits_screen() as u32 } else { ALL[i].1 })
}

pub unsafe fn filter() -> bool {
    FILTERING.rd::<u8>() != 0
}
pub unsafe fn set_filter(on: bool) {
    FILTERING.wr(on as u8);
}

pub unsafe fn load() {
    MOUSE_SPEED = get(0).clamp(1, 1000) as i32;
    BRIGHTNESS = get(1).clamp(10, 1000) as i32;
    set_filter(get(2) != 0);
    DOUBLE = get(3) != 0;
    PERSPECTIVE = get(4) != 0;
    SMOOTH = get(5) != 0;
    MODERN_HUD = get(6) != 0;
    MODERN_MENU = get(7) != 0;
    window::set_format(get(8) as usize);
}

pub unsafe fn save() {
    let now = [MOUSE_SPEED as u32, BRIGHTNESS as u32, filter() as u32, DOUBLE as u32, PERSPECTIVE as u32, SMOOTH as u32, MODERN_HUD as u32, MODERN_MENU as u32, window::format() as u32];
    for (a, v) in ALL.iter().zip(now) {
        registry::set_number(registry::OWN, a.0, v);
    }
    registry::save();
}
