//! Das eine Fenster der Anwendung. Es gehört dem Launcher; das Spiel läuft in seinem eigenen Prozess
//! und legt sein Fenster als Kind hinein. Hier: Seitenverhältnis, Größe, Tastatur, Schließen.

use crate::{native::*, window};
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering::Relaxed};

/// Vom Spiel: sein Fenster (w) ist da. 0: es ist wieder weg.
pub const READY: u32 = 0xbff0;
/// Ans Spiel: nimm die Tastatur.
pub const TAKE_KEYS: u32 = 0xbff1;
/// Vom Spiel: das Bildformat ist jetzt w.
pub const SHAPE: u32 = 0xbff2;

static HOST: AtomicUsize = AtomicUsize::new(0);
static GAME: AtomicUsize = AtomicUsize::new(0);
static CLOSING: AtomicBool = AtomicBool::new(false);
static WIDTH: AtomicI32 = AtomicI32::new(0);

#[link(name = "comctl32")]
extern "system" {
    fn SetWindowSubclass(hwnd: H, f: usize, id: usize, data: usize) -> i32;
    fn DefSubclassProc(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
}

/// Übernimmt das Fenster und stellt die gemerkte Größe wieder her ("Breite" oder "Breite max").
pub fn adopt(hwnd: H, saved: &str) {
    let mut parts = saved.split_whitespace();
    let width = parts.next().and_then(|w| w.parse().ok()).unwrap_or(0);
    unsafe {
        window::place(hwnd, width);
        WIDTH.store(client(hwnd).r, Relaxed);
        SetWindowSubclass(hwnd, proc_ as usize, 1, 0);
        ShowWindow(hwnd, if parts.next().is_some() { 3 } else { 5 });
    }
    HOST.store(hwnd, Relaxed);
}

/// Das Fenster bekommt dieses Bildformat.
pub fn shape(format: usize) {
    if window::set_format(format) && handle() != 0 { unsafe { window::reshape(handle()) } }
}

/// Die Größe zum Merken.
pub fn size() -> String {
    let max = unsafe { IsZoomed(HOST.load(Relaxed)) } != 0;
    format!("{}{}", WIDTH.load(Relaxed), if max { " max" } else { "" })
}

pub fn handle() -> H {
    HOST.load(Relaxed)
}

/// Das Spiel ist zu Ende. Wahr: weil das ganze Programm geschlossen werden soll.
pub fn ended() -> bool {
    unsafe { PostMessageW(handle(), READY, 0, 0) };
    GAME.store(0, Relaxed);
    CLOSING.swap(false, Relaxed)
}

/// Zeigt die Weboberfläche nur ohne Spiel: Windows zeichnet sie sonst immer darüber, gleich wie die Fenster liegen.
unsafe fn surface(hwnd: H, game: H) {
    let mut child = GetWindow(hwnd, 5);
    while child != 0 {
        if child != game { ShowWindow(child, if game == 0 { 8 } else { 0 }); }
        child = GetWindow(child, 2);
    }
}

unsafe fn fit(hwnd: H, game: H) {
    let c = client(hwnd);
    // nicht warten: das Spiel hat seinen eigenen Takt
    if c.r > 0 && c.b > 0 { SetWindowPos(game, 0, 0, 0, c.r, c.b, 0x4010 /* ASYNC | NOACTIVATE */); }
}

unsafe extern "system" fn proc_(hwnd: H, msg: u32, w: usize, l: isize, _id: usize, _data: usize) -> isize {
    let game = GAME.load(Relaxed);
    match msg {
        READY => {
            GAME.store(w, Relaxed);
            surface(hwnd, w);
            if w == 0 {
                // die Oberfläche bekommt die Tastatur zurück, aber nur, wenn wir vorne sind
                if GetForegroundWindow() == hwnd {
                    SetFocus(0);
                    SetFocus(hwnd);
                }
                return 0;
            }
            fit(hwnd, w);
            PostMessageW(w, TAKE_KEYS, 0, 0);
            return 0;
        }
        SHAPE => { shape(w); return 0; }
        0x214 => { // WM_SIZING
            window::keep_ratio(window::frame(hwnd), w, &mut *(l as *mut Rect));
            return 1;
        }
        0x05 => { // WM_SIZE
            if w == 0 { WIDTH.store(l as u16 as i32, Relaxed); }
            if game != 0 { fit(hwnd, game); }
        }
        0x07 if game != 0 => { // WM_SETFOCUS: sonst nähme es die Oberfläche
            PostMessageW(game, TAKE_KEYS, 0, 0);
            return 0;
        }
        // WM_ACTIVATE und WM_ACTIVATEAPP bekommt nur das oberste Fenster
        0x06 | 0x1c if game != 0 => { PostMessageW(game, msg, w, l); }
        0x10 if game != 0 => { // WM_CLOSE: zuerst das Spiel, das speichert dabei
            CLOSING.store(true, Relaxed);
            PostMessageW(game, 0x10, 0, 0);
            return 0;
        }
        0x112 if game != 0 && w & 0xfff0 == 0xf100 => return 0, // Alt ist eine Spieltaste
        _ => {}
    }
    DefSubclassProc(hwnd, msg, w, l)
}
