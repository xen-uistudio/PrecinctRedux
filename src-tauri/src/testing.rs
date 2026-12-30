//! Hilfen zum Prüfen ohne Hand an der Maus. FC_SHOT=Ordner speichert Bilder, FC_INPUT schickt
//! Eingaben nur an das Spielfenster: "3000:click 320,200;5000:key 13;9000:turn 300;9500:hold 87"
//! (ms ab Start; hold 0 lässt los, size 1200 zieht das Fenster auf diese Breite).

use crate::{native::*, *};
use std::{path::PathBuf, sync::atomic::{AtomicI32, Ordering::Relaxed}, thread::sleep, time::Duration};

pub static mut ACTIVE: bool = false;
static mut SHOTS: Option<PathBuf> = None;
static mut LAST: i64 = 0;
static mut LAST_REPORT: i64 = 0;
static mut N: i32 = 0;
/// Die in der Mission gehaltenen Tasten (hold 69,81 hält zwei).
static HELD: [AtomicI32; 2] = [AtomicI32::new(0), AtomicI32::new(0)];

pub fn held(key: i32) -> bool {
    HELD.iter().any(|h| h.load(Relaxed) == key)
}

/// Speichert den Inhalt eines Fensters, so wie es auf dem Bildschirm steht.
pub unsafe fn save_window(kind: &str, hwnd: H) {
    let r = client(hwnd);
    let mut bits = std::ptr::null_mut();
    let dc = CreateCompatibleDC(0);
    let bmp = CreateDIBSection(dc, bitmap_info(r.r, -r.b).as_ptr(), 0, &mut bits, 0, 0);
    let old = SelectObject(dc, bmp);
    PrintWindow(hwnd, dc, 3 /* nur innen, vollständig */);
    if bmp != 0 { save(kind, std::slice::from_raw_parts(bits, (r.r * r.b) as usize), r.r, r.b, false); }
    SelectObject(dc, old);
    DeleteObject(bmp);
    DeleteDC(dc);
}

unsafe fn top() -> H {
    if overlay::HWND != 0 { return overlay::HWND; }
    let popup = GetLastActivePopup(window::top());
    if popup == window::top() { game::WINDOW } else { popup }
}

const UP: isize = 0xc0000001u32 as isize;

pub unsafe fn start() {
    SHOTS = env("FC_SHOT").map(Into::into);
    let Some(script) = env("FC_INPUT") else { return };
    ACTIVE = true;
    std::thread::spawn(move || unsafe {
        let t0 = now_ms();
        for step in script.split(';').filter(|s| !s.is_empty()) {
            let p: Vec<&str> = step.split([':', ' ', ',']).collect();
            let n = |i: usize| p.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            let wait = t0 + n(0) as i64 - now_ms();
            if wait > 0 { sleep(Duration::from_millis(wait as u64)); }
            log!("Test: {step}");
            run(p.get(1).copied().unwrap_or(""), n(2), n(3), n(4));
        }
    });
}

unsafe fn run(what: &str, a: i32, b: i32, c: i32) {
    let main = game::WINDOW;
    let pause = |ms| sleep(Duration::from_millis(ms));
    match what {
        "click" => {
            let at = window::to_real(a, b);
            let at = (at.y << 16 | at.x) as isize;
            for (msg, w) in [(0x200, 0), (0x201, 1), (0x202, 0)] { PostMessageA(main, msg, w, at); pause(100); }
        }
        "key" => { PostMessageA(main, 0x100, a as usize, 1); pause(80); PostMessageA(main, 0x101, a as usize, UP); }
        "popup" => save_window("dialog", top()),
        // im obersten Dialog: Knopf nach Nummer, Mausknopf (Nachricht, x, y in 640x480), Taste
        "cmd" => { PostMessageA(top(), 0x111, a as usize, 0); }
        "mouse" => {
            let r = client(top());
            PostMessageA(top(), a as u32, 0, ((c * r.b / 480) << 16 | (r.r - r.b * 4 / 3) / 2 + b * r.b / 480) as isize);
        }
        "press" => { PostMessageA(top(), 0x100, a as usize, 1); PostMessageA(top(), 0x101, a as usize, UP); }
        "close" => { PostMessageA(main, 0x10, 0, 0); }
        "char" => { PostMessageA(top(), 0x102, a as usize, 0); }
        "window" => save_window("fenster", main),
        "max" => window::maximize(),
        "size" => window::drag(a),
        "hold" => { HELD[0].store(a, Relaxed); HELD[1].store(b, Relaxed); }
        "hurt" => cheats::HURT.store(a, Relaxed),
        "ammo" => cheats::DRAIN.store(a, Relaxed),
        "extra" => cheats::BONUS.store(a, Relaxed),
        "weapon" => cheats::CHOOSE.store(a, Relaxed),
        "menu" => dump_menu(),
        "unlock" => { let p = image::at(0x511e00); mem::wr(p + 2, 7u8); mem::wr(p + 7, [9u8; 6]); }
        "wheel" => zoom::wheel(a),
        "turn" => mouse::turn(a),
        _ => log!("Test: unbekannt"),
    }
}

/// Im Test einmal je Sekunde: Lage des Roboters ins Log.
pub unsafe fn report_due() -> bool {
    if !ACTIVE || now_ms() - LAST_REPORT < 1000 { return false; }
    LAST_REPORT = now_ms();
    true
}

/// Ist ein neues Bild fällig (alle 700 ms, höchstens 60)?
pub unsafe fn due() -> bool {
    if SHOTS.is_none() || N >= 60 || now_ms() - LAST < 700 { return false; }
    LAST = now_ms();
    true
}

/// Speichert 32-Bit-Pixel (BGRA) als BMP.
pub unsafe fn save(kind: &str, px: &[u32], w: i32, h: i32, bottom_up: bool) {
    let Some(dir) = SHOTS.as_ref() else { return };
    let name = format!("{N:02}-{kind}.bmp");
    N += 1;
    let mut o = b"BM".to_vec();
    for v in [54 + w * h * 4, 0, 54, 40, w, if bottom_up { h } else { -h }, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] { o.extend(v.to_le_bytes()); }
    o.extend(px.iter().flat_map(|p| p.to_le_bytes()));
    match std::fs::write(dir.join(&name), o) {
        Ok(()) => log!("Bild {name}"),
        Err(e) => log!("Bild {name} nicht gespeichert: {e}"),
    }
}

/// Schreibt Zustand und Bedienelemente des Startmenüs ins Log.
unsafe fn dump_menu() {
    use crate::mem::*;
    let (progress, menu) = (image::at(0x511e00), rd::<usize>(image::at(0x511e44)));
    log!("Menü {:x} Stand {:02x?}", menu, slice::<u8>(progress, 0x30));
    for k in 0..4 {
        let panel: usize = rd(menu + 4 * k);
        if panel == 0 { continue; }
        for i in 0..rd::<usize>(panel + 0x10).min(60) {
            let e = rd::<usize>(panel + 0xc) + 0x2c * i;
            log!("  {k}.{i} {:x?}", rd::<[u32; 11]>(e));
        }
    }
}
