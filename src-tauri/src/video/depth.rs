//! Die Tiefe der Eckpunkte. Das Spiel projiziert selbst und gibt Glide nur Bildpunkte, Texturen
//! verzerren sich deshalb in der Schräge. Hier merken wir uns beim Projizieren die Tiefe zu jedem
//! Bildpunkt (in 2560x1920 Einheiten), Glide sucht sie beim Zeichnen wieder heraus.
//! Verfahren nach src/platform/ao.rs von future_rust_cop (MIT).

use crate::{image::at, mem::*, settings, wide};

const SIZE: usize = 1 << 16;
const MOST: usize = SIZE / 2;

#[derive(Clone, Copy)]
struct Slot { key: i32, frame: i32, z: i16, z2: i16 }

static mut SLOTS: [Slot; SIZE] = [Slot { key: 0, frame: 0, z: 0, z2: 0 }; SIZE];
static mut FRAME: i32 = 1;
static mut COUNT: usize = 0;
static mut OBJECT: Option<unsafe extern "C" fn(*mut i16, *const u8, i32)> = None;
static mut GROUND: Option<unsafe extern "C" fn(*mut i16, i32, i32, i32)> = None;

/// Für den Test: Dreiecke mit und ohne bekannte Tiefe.
pub static mut HITS: i32 = 0;
pub static mut MISSES: i32 = 0;

pub unsafe fn install() {
    let (o, g) = (at(0x457340), at(0x453740));
    // push ebp; mov ebp, esp; dann sub esp, 8 bzw. mov ecx, [ebp+14h]
    if rd::<[u8; 6]>(o) != [0x55, 0x8b, 0xec, 0x83, 0xec, 0x08] || rd::<[u8; 6]>(g) != [0x55, 0x8b, 0xec, 0x8b, 0x4d, 0x14] {
        log!("Projektion nicht erkannt: Texturen bleiben verzerrt");
        return;
    }
    OBJECT = Some(std::mem::transmute::<usize, _>(detour(o, object as usize)));
    GROUND = Some(std::mem::transmute::<usize, _>(detour(g, ground as usize)));
}

/// Punkte eines Modells, an Ort und Stelle projiziert: x, y, z und 2 Byte Rest. Vermerk 1: vor der Nahebene.
unsafe extern "C" fn object(points: *mut i16, flags: *const u8, n: i32) {
    if wide::k() != 1.0 {
        for i in 0..n.max(0) as usize { let x = points.add(4 * i); *x = wide::narrow(*x as i32) as i16; }
    }
    OBJECT.unwrap()(points, flags, n);
    if !settings::PERSPECTIVE { return; }
    for i in 0..n.max(0) as usize {
        if *flags.add(i) != 1 { let p = points.add(4 * i); note(*p, *p.add(1), *p.add(2)); }
    }
}

/// Ein Punkt des Geländes.
unsafe extern "C" fn ground(to: *mut i16, x: i32, y: i32, z: i32) {
    GROUND.unwrap()(to, wide::narrow(x), y, z);
    if settings::PERSPECTIVE { note(*to, *to.add(1), *to.add(2)); }
}

fn key(x: i32, y: i32) -> i32 {
    x << 16 | y & 0xffff
}
fn first(key: i32) -> usize {
    ((key as u32).wrapping_mul(2654435761) >> 16) as usize
}

unsafe fn note(x: i16, y: i16, z: i16) {
    if z <= 0 || COUNT >= MOST { return; }
    let key = key(x as i32, y as i32);
    let mut i = first(key);
    loop {
        let s = &mut SLOTS[i];
        if s.frame != FRAME {
            *s = Slot { key, frame: FRAME, z, z2: 0 };
            COUNT += 1;
            return;
        }
        if s.key == key {
            if s.z != z && s.z2 == 0 { s.z2 = z; }
            return;
        }
        i = (i + 1) % SIZE;
    }
}

unsafe fn get(p: (f32, f32)) -> (i16, i16) {
    let key = key(p.0.round_ties_even() as i32, p.1.round_ties_even() as i32);
    let mut i = first(key);
    loop {
        let s = SLOTS[i];
        if s.frame != FRAME { return (0, 0); }
        if s.key == key { return (s.z, s.z2); }
        i = (i + 1) % SIZE;
    }
}

/// 1/Tiefe der drei Ecken, die nächste ist 1. Fehlt eine (an der Nahebene geschnitten, Anzeige,
/// Sprites), bleibt das ganze Dreieck wie im Original: alle 1.
pub unsafe fn find(p: [(f32, f32); 3]) -> [f32; 3] {
    let [(mut a, a2), (mut b, b2), (mut c, c2)] = p.map(|p| get(p));
    if a == 0 || b == 0 || c == 0 {
        MISSES += 1;
        return [1.0; 3];
    }
    HITS += 1;
    // liegen zwei Punkte auf derselben Stelle, gilt der, der zu den anderen Ecken passt
    let nearer = |a: i16, b: i16, to: i16| if (a as i32 - to as i32).abs() <= (b as i32 - to as i32).abs() { a } else { b };
    if a2 != 0 { a = nearer(a, a2, if b2 == 0 { b } else { c }); }
    if b2 != 0 { b = nearer(b, b2, if c2 == 0 { c } else { a }); }
    if c2 != 0 { c = nearer(c, c2, a); }
    let near = a.min(b).min(c) as f32;
    [near / a as f32, near / b as f32, near / c as f32]
}

/// Nach jedem gezeigten Bild.
pub unsafe fn clear() {
    FRAME += 1;
    COUNT = 0;
}
