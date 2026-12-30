//! Unsere Menüs im Spielfenster. Die Fläche liegt als Kindfenster über dem Spielbild und wächst mit.

use crate::{canvas::Canvas, native::*, *};

pub struct Button { pub x: i32, pub y: i32, pub w: i32, pub h: i32, pub text: String }

pub fn button(x: i32, y: i32, w: i32, h: i32, text: &str) -> Button {
    Button { x, y, w, h, text: text.into() }
}

/// Wie es nach einer Eingabe weitergeht.
pub enum Go { Stay, Push(Box<dyn Page>), Pop, Close }

/// Die Knöpfe einer Seite; sie lösen beim Loslassen aus.
#[derive(Default)]
pub struct Buttons { pub all: Vec<Button>, pub hot: Option<usize>, pressed: Option<usize> }

impl Buttons {
    pub fn new(all: Vec<Button>, hot: Option<usize>) -> Self {
        Buttons { all, hot, pressed: None }
    }
    fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.all.iter().position(|b| x >= b.x && x < b.x + b.w && y >= b.y && y < b.y + b.h)
    }
    /// Sagt, ob sich die Auswahl geändert hat.
    pub fn hover(&mut self, x: i32, y: i32) -> bool {
        let before = self.hot;
        self.hot = self.at(x, y).or(before);
        self.hot != before
    }
    pub fn press(&mut self, button: u8, x: i32, y: i32) {
        self.pressed = if button == 1 { self.at(x, y) } else { None };
        self.hot = self.pressed.or(self.hot);
    }
    pub fn release(&mut self, x: i32, y: i32) -> Option<usize> {
        self.pressed.take().filter(|&i| self.at(x, y) == Some(i))
    }
    /// Hoch und runter wählen einen Knopf.
    pub fn arrows(&mut self, key: u8) -> bool {
        let n = self.all.len();
        if !matches!(key, 0x26 | 0x28) || n == 0 { return false; }
        self.hot = Some(self.hot.map_or(0, |h| (h + if key == 0x28 { 1 } else { n - 1 }) % n));
        true
    }
    pub fn draw(&self, c: &Canvas, size: i32) {
        for (i, b) in self.all.iter().enumerate() { c.pill(b, self.hot == Some(i), size); }
    }
}

/// Eine Seite unserer Menüs, in 640x480 gedacht.
pub trait Page {
    fn buttons(&mut self) -> &mut Buttons;
    fn draw(&mut self, c: &Canvas);
    /// Ein Knopf wurde ausgelöst.
    fn act(&mut self, i: usize) -> Go;
    /// Esc.
    fn back(&mut self) -> Go { Go::Pop }
    /// Maus bewegt; sagt, ob neu zu zeichnen ist.
    fn moved(&mut self, x: i32, y: i32) -> bool { self.buttons().hover(x, y) }
    /// Mausknopf nach seinem Tastencode.
    fn down(&mut self, button: u8, x: i32, y: i32) -> Go { self.buttons().press(button, x, y); Go::Stay }
    fn up(&mut self, x: i32, y: i32) -> Go {
        match self.buttons().release(x, y) { Some(i) => self.act(i), None => Go::Stay }
    }
    /// Taste gedrückt. Some: erledigt, das Loslassen zählt nicht mehr.
    fn key(&mut self, key: u8) -> Option<Go> { self.buttons().arrows(key).then_some(Go::Stay) }
    /// Eingetippter Buchstabe.
    fn typed(&mut self, _c: char) {}
}

static mut CLASS: bool = false;
pub static mut HWND: H = 0;
static mut DOWN: u8 = 0;
static mut PAGES: Vec<Box<dyn Page>> = vec![];

/// Der Hintergrund: das letzte Bild der Mission oder das Hauptmenü. Unterste Zeile zuerst.
struct Frame { px: Vec<u32>, w: i32, h: i32, dark: Vec<u32>, dark_for: i32 }
static mut FRAME: Frame = Frame { px: vec![], w: 0, h: 0, dark: vec![], dark_for: 0 };
/// Der fertig gezeichnete Hintergrund, mit Breite, Höhe, Helligkeit (0: unser eigener).
static mut BASE: Option<((i32, i32, i32), Canvas)> = None;

/// Ein Menü ist offen: die eigenen Eingaben des Spielfensters ruhen.
pub unsafe fn open() -> bool {
    HWND != 0
}

pub unsafe fn capture(px: Vec<u32>, w: i32, h: i32) {
    FRAME = Frame { px, w, h, dark: vec![], dark_for: 0 };
    BASE = None;
}

impl Frame {
    /// Abgedunkelt, mit dieser Helligkeit.
    fn dark(&mut self, bright: i32) -> &[u32] {
        if bright != self.dark_for {
            self.dark_for = bright;
            let t: [u32; 256] = std::array::from_fn(|i| ((i as f64 / 255.0).powf(100.0 / bright as f64) * 80.0) as u32);
            let c = |p: u32, s: u32| t[(p >> s & 255) as usize] << s;
            self.dark = self.px.iter().map(|&p| c(p, 16) | c(p, 8) | c(p, 0)).collect();
        }
        &self.dark
    }
}

/// Zeigt eine Seite und kehrt zurück, wenn alle geschlossen sind.
pub unsafe fn run(page: Box<dyn Page>) {
    if HWND != 0 { return; }
    let name = wide("PrecinctReduxMenue");
    if !CLASS {
        let c = WndClass { style: 0, proc_: proc_ as usize, a: 0, b: 0, inst: 0, icon: 0, cursor: LoadCursorW(0, 32512), back: 0, menu: std::ptr::null(), name: name.as_ptr() };
        CLASS = RegisterClassW(&c) != 0;
    }
    if !mouse::paused() { ddraw::snapshot(); }
    let p = window::picture();
    // Das Esc, das hierher geführt hat, soll nicht gleich wieder schließen
    let mut m = Msg::default();
    while PeekMessageW(&mut m, 0, 0x100, 0x109, 1) != 0 {}
    DOWN = 0;
    PAGES.push(page);
    HWND = CreateWindowExW(0, name.as_ptr(), wide("").as_ptr(), 0x54000000, p.l, p.t, p.w(), p.h(), game::WINDOW, 0, 0, 0);
    if HWND == 0 {
        log!("Menü lässt sich nicht öffnen");
        PAGES.clear();
        return;
    }
    SetFocus(HWND);
    while !PAGES.is_empty() {
        if GetMessageW(&mut m, 0, 0, 0) <= 0 {
            PostQuitMessage(m.w as i32);
            PAGES.clear();
            break;
        }
        TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    DestroyWindow(std::mem::take(&mut HWND));
    BASE = None;
    SetFocus(game::WINDOW);
    if !mouse::paused() { ddraw::repaint(); }
}

/// Das Spielfenster hat eine neue Größe.
pub unsafe fn resized() {
    if !open() { return; }
    let p = window::picture();
    MoveWindow(HWND, p.l, p.t, p.w(), p.h(), 1);
    InvalidateRect(HWND, 0, 0);
}

pub unsafe fn focus() {
    if open() { SetFocus(HWND); }
}

unsafe extern "system" fn proc_(hwnd: H, msg: u32, w: usize, l: isize) -> isize {
    match msg {
        0x14 => return 1,
        0x0f => { draw(hwnd); return 0; }
        // vor dem Zugriff auf die Seite: Windows ruft uns dabei sofort wieder auf
        0x201 => { SetCapture(hwnd); }
        0x202 => { ReleaseCapture(); }
        _ => {}
    }
    if hwnd != HWND { return DefWindowProcW(hwnd, msg, w, l); }
    let c = client(hwnd);
    let (x, y) = window::units(l as i16 as i32, (l >> 16) as i16 as i32, c.r, c.b);
    let Some(page) = PAGES.last_mut() else { return DefWindowProcW(hwnd, msg, w, l) };
    let go = match msg {
        0x100 | 0x104 => { // Taste gedrückt; Wiederholungen zählen nicht
            if l >> 30 & 1 != 0 { return 0; }
            match page.key(w as u8) {
                Some(go) => { DOWN = 0; go }
                None if msg == 0x104 && w == 0x73 => { PostMessageW(window::top(), 0x10, 0, 0); Go::Stay } // Alt+F4
                None => { DOWN = w as u8; Go::Stay }
            }
        }
        0x101 | 0x105 if w as u8 == DOWN => {
            DOWN = 0;
            match page.buttons().hot {
                _ if w == 0x1b => page.back(),
                Some(i) if w == 0x0d => page.act(i),
                _ => Go::Stay,
            }
        }
        0x101 | 0x105 => return 0,
        0x102 => { page.typed(char::from_u32(w as u32).unwrap_or('\0')); Go::Stay }
        0x106 => return 0,
        0x10 => Go::Close,
        0x200 => { if !page.moved(x, y) { return 0; } Go::Stay }
        0x201 => page.down(1, x, y),
        0x204 => page.down(2, x, y),
        0x207 => page.down(4, x, y),
        0x20b => page.down(if w >> 16 & 1 != 0 { 5 } else { 6 }, x, y),
        0x202 => page.up(x, y),
        _ => return DefWindowProcW(hwnd, msg, w, l),
    };
    match go {
        Go::Stay => {}
        Go::Push(p) => PAGES.push(p),
        Go::Pop => { PAGES.pop(); }
        Go::Close => PAGES.clear(),
    }
    InvalidateRect(hwnd, 0, 0);
    0
}

unsafe fn draw(hwnd: H) {
    let mut ps: Paint = std::mem::zeroed();
    let screen = BeginPaint(hwnd, &mut ps);
    let r = client(hwnd);
    if let Some(page) = PAGES.last_mut().filter(|_| r.r > 0 && r.b > 0) {
        let c = Canvas::new(screen, r.r, r.b);
        let bright = if mouse::paused() { settings::BRIGHTNESS } else if settings::MODERN_MENU { 0 } else { 100 };
        let key = (r.r, r.b, bright);
        if BASE.as_ref().is_none_or(|b| b.0 != key) {
            let b = Canvas::new(screen, r.r, r.b);
            let f = &mut FRAME;
            let (w, h) = (f.w, f.h);
            if bright == 0 { b.backdrop(); } else if w > 0 { b.picture(f.dark(bright), w, h); }
            BASE = Some((key, b));
        }
        if let Some((_, b)) = BASE.as_ref() { c.copy(b); }
        page.draw(&c);
        c.show(screen, 0, 0);
    }
    EndPaint(hwnd, &ps);
}
