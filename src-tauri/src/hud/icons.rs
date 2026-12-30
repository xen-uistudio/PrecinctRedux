//! Die Waffenbilder des modernen HUDs: die der Waffenauswahl aus febmp.bin. Das Spiel selbst zeigt
//! in Missionen nur drei feste Symbole, eines je Waffenplatz, gleich welche Waffe dort sitzt.

use crate::{game, mem::*};

/// Die Bilder liegen als 5x3 Felder dieser Größe auf einer Texturebene, mit schwarzem Rand.
const CELL: usize = 48;
const WIDTH: usize = 45;
const HEIGHT: usize = 42;

/// Waffennummern in der Reihenfolge der Bildtabelle des Spiels (je Platz fünf, dann eine Null).
const ORDER: [u8; 15] = [0, 2, 1, 3, 5, 16, 18, 19, 20, 21, 32, 34, 33, 35, 36];
static TABLE: Addr = Addr::new(0x487b80);
static mut FOUND: [bool; 15] = [false; 15];

fn number(d: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?) as usize)
}

/// Alle Bilder als 256x256 RGBA; was fehlt, bleibt leer.
pub unsafe fn page() -> Vec<u32> {
    let mut page = vec![0; 256 * 256];
    let d = std::fs::read(game::dir().join("febmp.bin")).unwrap_or_default();
    for k in 0..ORDER.len() {
        let n: i32 = rd(TABLE.at() + 4 * (k + k / 5)); // zählt ab 1
        FOUND[k] = n >= 1 && picture(&d, n as usize - 1, k % 5 * CELL + 1, k / 5 * CELL + 3, &mut page).is_some();
    }
    let found = FOUND.iter().filter(|f| **f).count();
    if found < ORDER.len() { log!("Waffenbilder: {found} von {}", ORDER.len()); }
    page
}

/// febmp.bin: Anzahl, dann ganze BMP-Dateien hintereinander.
fn picture(d: &[u8], n: usize, x0: usize, y0: usize, page: &mut [u32]) -> Option<()> {
    if n >= number(d, 0)? { return None; }
    let mut at = 4;
    for _ in 0..n { at += number(d, at + 2)?; }
    if number(d, at + 18)? != WIDTH || number(d, at + 22)? != HEIGHT || *d.get(at + 28)? != 16 { return None; }
    let from = at + number(d, at + 10)?;
    d.get(from..from + HEIGHT * (WIDTH * 2 + 2))?;
    // ohne den blauen Rahmen; BMP-Zeilen von unten nach oben, auf 4 Byte aufgefüllt
    for y in 1..HEIGHT - 1 {
        for x in 1..WIDTH - 1 {
            let i = from + (HEIGHT - 1 - y) * (WIDTH * 2 + 2) + x * 2;
            let v = u16::from_le_bytes([d[i], d[i + 1]]) as u32;
            let e5 = |c: u32| (c & 31) << 3 | (c & 31) >> 2;
            // schwarz ist durchsichtig
            if v != 0 { page[(y0 + y) * 256 + x0 + x] = e5(v >> 10) | e5(v >> 5) << 8 | e5(v) << 16 | 0xff000000; }
        }
    }
    Some(())
}

/// Die Ecke des Bildes einer Waffe auf der Ebene, 45x45.
pub unsafe fn find(weapon: u8) -> Option<(f32, f32)> {
    let k = ORDER.iter().position(|&w| w == weapon).filter(|&k| FOUND[k])?;
    Some(((k % 5 * CELL + 1) as f32, (k / 5 * CELL + 1) as f32))
}
