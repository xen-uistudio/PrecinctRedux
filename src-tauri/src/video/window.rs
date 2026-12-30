//! Das Spielfenster: frei vergrößerbar, immer im eingestellten Bildformat. Das Spiel selbst sieht
//! immer 640x480, die 4:3-Fläche in der Mitte; Bild und Mauskoordinaten werden hier umgerechnet.

use crate::{native::*, *};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

pub const W: i32 = 640;
pub const H_: i32 = 480;
const PREFERENCES: usize = 101;
const SAVE_GAME: usize = 163;
const PAUSE_BAR: usize = 166;
pub const WIDTH_SETTING: &str = "WindowWidth";

static mut ORIGINAL: usize = 0;
/// Das Fenster des Launchers, in dem wir liegen; 0: wir haben ein eigenes.
pub static mut HOST: H = 0;

unsafe fn is_main(hwnd: H) -> bool {
    hwnd != 0 && hwnd == game::WINDOW
}

/// Das Fenster mit Rahmen und Titel.
pub unsafe fn top() -> H {
    GetAncestor(game::WINDOW, 2)
}

/// Arbeitet der Benutzer gerade mit uns?
pub unsafe fn front() -> bool {
    GetForegroundWindow() == top()
}

/// Die Bildformate zur Auswahl.
pub const FORMATS: [(&str, i32, i32); 3] = [("4:3", 4, 3), ("16:10", 16, 10), ("16:9", 16, 9)];
static FORMAT: AtomicUsize = AtomicUsize::new(0);

pub fn format() -> usize {
    FORMAT.load(Relaxed)
}
/// Wahr: es hat sich geändert.
pub fn set_format(i: usize) -> bool {
    let i = i.min(FORMATS.len() - 1);
    FORMAT.swap(i, Relaxed) != i
}
pub fn ratio() -> (i32, i32) {
    let (_, w, h) = FORMATS[format()];
    (w, h)
}
/// Das Format, das dem Bildschirm am nächsten kommt.
pub fn suits_screen() -> usize {
    let (w, h) = unsafe { (GetSystemMetrics(0), GetSystemMetrics(1).max(1)) };
    match w * 100 / h { 0..147 => 0, 147..169 => 1, _ => 2 }
}

/// Das größte Bild im eingestellten Format in der Mitte des Fensters.
pub unsafe fn picture() -> Rect {
    fit(client(game::WINDOW), ratio())
}

/// Darin die 4:3-Fläche des Spiels.
pub unsafe fn middle() -> Rect {
    if format() == 0 { picture() } else { fit(picture(), (W, H_)) }
}

/// Das größte Rechteck mit diesem Seitenverhältnis in der Mitte eines anderen.
pub fn fit(c: Rect, (rw, rh): (i32, i32)) -> Rect {
    let (w, h) = (c.w().min(c.h() * rw / rh).max(1), c.h().min(c.w() * rh / rw).max(1));
    let (x, y) = (c.l + (c.w() - w) / 2, c.t + (c.h() - h) / 2);
    Rect { l: x, t: y, r: x + w, b: y + h }
}

/// Ein Punkt in einer Fläche dieser Größe in den Angaben unserer Menüs: 640x480 in der Mitte, daneben
/// geht es mit negativen Zahlen und über 640 weiter.
pub fn units(x: i32, y: i32, w: i32, h: i32) -> (i32, i32) {
    let h = h.max(1);
    ((x - (w - h * W / H_) / 2) * H_ / h, y * H_ / h)
}

/// Ein Punkt des 640x480-Bildes in Fensterkoordinaten.
pub unsafe fn to_real(x: i32, y: i32) -> Point {
    let p = middle();
    Point { x: p.l + (x * 2 + 1) * p.w() / (W * 2), y: p.t + (y * 2 + 1) * p.h() / (H_ * 2) }
}

unsafe fn to_game(l: isize) -> isize {
    let p = middle();
    let x = ((l as i16 as i32 - p.l) * W / p.w()).clamp(0, W - 1);
    let y = (((l >> 16) as i16 as i32 - p.t) * H_ / p.h()).clamp(0, H_ - 1);
    (y << 16 | x) as isize
}

/// Wie viel der Rahmen in Breite und Höhe ausmacht.
pub unsafe fn frame(hwnd: H) -> (i32, i32) {
    let mut o = Rect::default();
    GetWindowRect(hwnd, &mut o);
    let c = client(hwnd);
    (o.w() - c.r, o.h() - c.b)
}

unsafe extern "system" fn proc_(hwnd: H, msg: u32, w: usize, mut l: isize) -> isize {
    match msg {
        0x214 => { // WM_SIZING
            keep_ratio(frame(hwnd), w, &mut *(l as *mut Rect));
            return 1;
        }
        0x24 => { // WM_GETMINMAXINFO
            let f = frame(hwnd);
            let p = l as *mut i32;
            *p.add(6) = H_ / 2 * ratio().0 / ratio().1 + f.0;
            *p.add(7) = H_ / 2 + f.1;
            return 0;
        }
        0x14 => { // WM_ERASEBKGND
            bars(w, if main_menu::on() { picture() } else { middle() });
            return 1;
        }
        0x05 if w != 1 => { // WM_SIZE, nicht verkleinert
            let r = CallWindowProcA(ORIGINAL, hwnd, msg, w, l);
            arrange();
            return r;
        }
        host::TAKE_KEYS => { SetFocus(hwnd); return 0; }
        0x07 if overlay::open() => { // Tastatur gehört dem Menü
            overlay::focus();
            return 0;
        }
        0x100..=0x109 | 0x200..=0x20d if overlay::open() => return 0,
        0x112 if w & 0xfff0 == 0xf100 => return 0, // Alt ist eine Spieltaste, kein Weg ins Fenstermenü
        0x232 => { // WM_EXITSIZEMOVE
            registry::set_number(registry::OWN, WIDTH_SETTING, client(hwnd).r as u32);
            registry::save();
        }
        0x0f => main_menu::forget(), // WM_PAINT: das Spiel zeichnet sein Menü neu
        0x200..=0x209 | 0x20b..=0x20d if main_menu::on() => {
            l = main_menu::mouse(msg, l);
            // das Spiel klickt, wo die Maus zuletzt war; dort kann bei uns inzwischen etwas anderes liegen
            if matches!(msg, 0x201 | 0x203) { CallWindowProcA(ORIGINAL, hwnd, 0x200, 0, l); }
        }
        0x200..=0x209 | 0x20b..=0x20d => l = to_game(l), // Maus, ohne Mausrad
        _ => {}
    }
    CallWindowProcA(ORIGINAL, hwnd, msg, w, l)
}

/// Alles im Fenster an seinen Platz.
unsafe fn arrange() {
    glide::resized();
    ddraw::repaint();
    overlay::resized();
    movie::resized();
    // zuletzt: wo eben noch ein Bild war, kann jetzt Rand sein
    let dc = GetDC(game::WINDOW);
    bars(dc, picture());
    ReleaseDC(game::WINDOW, dc);
}

/// Im Spiel wurde ein anderes Bildformat gewählt.
pub unsafe fn change_format(i: usize) {
    if !set_format(i) { return; }
    if HOST != 0 { PostMessageW(HOST, host::SHAPE, i, 0); } else { reshape(top()); }
    arrange();
}

/// Gibt einem Fenster das eingestellte Format, bei gleicher Höhe; maximiert bleibt es, wie es ist.
pub unsafe fn reshape(hwnd: H) {
    if IsZoomed(hwnd) == 0 { place(hwnd, client(hwnd).b * ratio().0 / ratio().1); }
}

pub fn keep_ratio(frame: (i32, i32), edge: usize, r: &mut Rect) {
    // 1 links, 2 rechts, 3 oben, 4 oben links, 5 oben rechts, 6 unten, 7 unten links, 8 unten rechts
    let (rw, rh) = ratio();
    if edge == 3 || edge == 6 {
        r.r = r.l + (r.h() - frame.1) * rw / rh + frame.0;
        return;
    }
    let h = (r.w() - frame.0) * rh / rw + frame.1;
    if edge == 4 || edge == 5 { r.t = r.b - h } else { r.b = r.t + h }
}

/// Schwarz um das Bild herum.
pub unsafe fn bars(dc: H, p: Rect) {
    let c = client(game::WINDOW);
    for b in [Rect { b: p.t, ..c }, Rect { t: p.b, ..c }, Rect { r: p.l, ..c }, Rect { l: p.r, ..c }] {
        if b.w() > 0 && b.h() > 0 { FillRect(dc, &b, GetStockObject(4)); }
    }
}

/// Alles schwarz, bis auf Kindfenster.
pub unsafe fn black() {
    let dc = GetDC(game::WINDOW);
    FillRect(dc, &client(game::WINDOW), GetStockObject(4));
    ReleaseDC(game::WINDOW, dc);
}

unsafe fn work_area() -> Rect {
    let mut a = Rect::default();
    SystemParametersInfoA(0x30, 0, &mut a, 0);
    a
}

/// Setzt die Breite des Bildes (0: passend zum Bildschirm), das Fenster in die Mitte des Bildschirms.
pub unsafe fn place(hwnd: H, width: i32) {
    let (rw, rh) = ratio();
    let width = if width > 0 { width } else { work_area().h() * 3 / 4 * rw / rh };
    let (a, f) = (work_area(), frame(hwnd));
    let width = width.min((a.w() - f.0).min((a.h() - f.1) * rw / rh)).max(W / 2);
    let (w, h) = (width + f.0, width * rh / rw + f.1);
    SetWindowPos(hwnd, 0, a.l + (a.w() - w) / 2, a.t + (a.h() - h) / 2, w, h, 0x14);
}

/// Für Tests: maximiert.
pub unsafe fn maximize() {
    SendMessageA(game::WINDOW, 0x112 /* WM_SYSCOMMAND */, 0xf030, 0);
}

/// Für Tests: zieht am rechten Rand wie mit der Maus.
pub unsafe fn drag(width: i32) {
    let hwnd = game::WINDOW;
    let mut r = Rect::default();
    GetWindowRect(hwnd, &mut r);
    r.r = r.l + width + frame(hwnd).0;
    SendMessageA(hwnd, 0x214, 2, &raw mut r as isize);
    SetWindowPos(hwnd, 0, r.l, r.t, r.w(), r.h(), 0x14);
    SendMessageA(hwnd, 0x232, 0, 0);
    let c = client(hwnd);
    log!("Fenster innen {}x{}", c.r, c.b);
}

// ---- Importe des Spiels ------------------------------------------------------------------------

pub unsafe extern "system" fn create(ex: u32, cls: *const u8, name: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: H) -> H {
    let clip = if parent == 0 { 0x02000000 /* Kindfenster aussparen */ } else { 0 };
    if HOST != 0 && parent == 0 && game::WINDOW == 0 { return inside(cls, name, style, inst, p); }
    let hwnd = CreateWindowExA(ex, cls, name, style | clip, x, y, w, h, parent, menu, inst, p);
    if hwnd == 0 || parent != 0 || game::WINDOW != 0 { return hwnd; }
    game::WINDOW = hwnd;
    ORIGINAL = SetWindowLongA(hwnd, -4, proc_ as usize as isize) as usize;
    let width = registry::number(registry::OWN, WIDTH_SETTING).unwrap_or(0);
    place(hwnd, width as i32);
    hwnd
}

/// Das Hauptfenster als Kind im Fenster des Launchers, ohne eigenen Rahmen.
unsafe fn inside(cls: *const u8, name: *const u8, style: u32, inst: H, p: H) -> H {
    let c = client(HOST);
    // WS_CHILD | WS_CLIPSIBLINGS | WS_CLIPCHILDREN, sichtbar wie gewünscht
    let hwnd = CreateWindowExA(0, cls, name, 0x46000000 | style & 0x10000000, 0, 0, c.r, c.b, HOST, 0, inst, p);
    if hwnd == 0 {
        log!("Kein Platz im Fenster des Launchers ({})", GetLastError());
        return 0;
    }
    game::WINDOW = hwnd;
    ORIGINAL = SetWindowLongA(hwnd, -4, proc_ as usize as isize) as usize;
    PostMessageW(HOST, host::READY, hwnd, 0);
    // das bekommt sonst nur ein oberstes Fenster
    PostMessageW(hwnd, 0x1c, 1, 0);
    PostMessageW(hwnd, 0x06, 1, 0);
    hwnd
}

/// Das Spiel vergleicht mit seinem Fenster.
pub unsafe extern "system" fn active() -> H {
    let a = GetActiveWindow();
    if a != 0 && a == top() { game::WINDOW } else { a }
}

pub unsafe extern "system" fn iconic(hwnd: H) -> i32 {
    IsIconic(if is_main(hwnd) { top() } else { hwnd })
}

/// Größe und Platz gehören dem Benutzer, nicht dem Spiel.
pub unsafe extern "system" fn set_pos(hwnd: H, after: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32 {
    if is_main(hwnd) { 1 } else { SetWindowPos(hwnd, after, x, y, w, h, flags) }
}

/// Das Spiel nähme dem Fenster den Rahmen.
pub unsafe extern "system" fn set_long(hwnd: H, index: i32, value: isize) -> isize {
    if is_main(hwnd) && index == -16 { GetWindowLongA(hwnd, index) } else { SetWindowLongA(hwnd, index, value) }
}

pub unsafe extern "system" fn client_rect(hwnd: H, r: *mut Rect) -> i32 {
    if !is_main(hwnd) { return GetClientRect(hwnd, r); }
    *r = Rect { l: 0, t: 0, r: W, b: H_ };
    1
}

pub unsafe extern "system" fn to_screen(hwnd: H, p: *mut Point) -> i32 {
    if is_main(hwnd) { 1 } else { ClientToScreen(hwnd, p) }
}

pub unsafe extern "system" fn cursor_pos(x: i32, y: i32) -> i32 {
    let mut p = to_real(x, y);
    ClientToScreen(game::WINDOW, &mut p);
    SetCursorPos(p.x, p.y)
}

/// Zeichnet das Spiel selbst ins Fenster, rechnet Windows von 640x480 um.
pub unsafe extern "system" fn dc(hwnd: H) -> H {
    if is_main(hwnd) { scaled_dc() } else { GetDC(hwnd) }
}

pub unsafe fn scaled_dc() -> H {
    let dc = GetDC(game::WINDOW);
    let p = middle();
    SetMapMode(dc, 8);
    SetWindowExtEx(dc, W, H_, 0);
    SetViewportExtEx(dc, p.w(), p.h(), 0);
    SetViewportOrgEx(dc, p.l, p.t, 0);
    dc
}

/// Drei Dialoge des Spiels ersetzen wir. Die übrigen kennen keine hohen Punktdichten: Windows vergrößert sie.
pub unsafe extern "system" fn dialog(inst: H, template: usize, parent: H, f: usize, p: isize) -> isize {
    ClipCursor(std::ptr::null());
    if matches!(template, PREFERENCES | SAVE_GAME | PAUSE_BAR) {
        let before = SetThreadDpiAwarenessContext(-4);
        match template {
            PAUSE_BAR => pause_menu::show(),
            SAVE_GAME => save_page::show(),
            _ => overlay::run(Box::new(settings_page::SettingsPage::new())),
        }
        SetThreadDpiAwarenessContext(before);
        return 2; // wie Abbrechen: das Spiel behält seine eigene Tabelle
    }
    let old = SetThreadDpiAwarenessContext(-5);
    let r = DialogBoxParamA(inst, template, parent, f, p);
    SetThreadDpiAwarenessContext(old);
    r
}
