//! DirectDraw für Menüs und Ladebilder: Flächen im Arbeitsspeicher, 16 Bit (555) wie es das Spiel
//! erwartet. Die Hauptfläche ist der ganze Desktop; das Spielfenster liegt für das Spiel in dessen
//! Ecke oben links. Aufbau nach src/platform/ddraw.rs von future_rust_cop (MIT).

use crate::{native::*, *};
use std::{collections::BTreeMap, sync::OnceLock};

const INVALID: i32 = 0x80070057u32 as i32;
const GENERIC: i32 = 0x80004005u32 as i32;
const NO_INTERFACE: i32 = 0x80004002u32 as i32;
const PRIMARY: u32 = 0x200;
const VIDEO_MEMORY: u32 = 0x4000;

struct Surface {
    w: i32, h: i32, pitch: i32, bpp: i32, refs: i32,
    pixels: Vec<u64>,
    caps: u32, back: usize, palette: usize, clipper: usize,
    key: Option<(u32, u32)>,
}

static mut SURFACES: BTreeMap<usize, Surface> = BTreeMap::new();
static mut PALETTES: BTreeMap<usize, [u32; 256]> = BTreeMap::new();
static mut MODE: Option<(i32, i32, i32)> = None;
static mut SCREEN: usize = 0;
static mut DIRTY: i64 = 0;

/// Sperre, die derselbe Thread mehrmals nehmen darf.
struct Gate;
static mut SECTION: [usize; 8] = [0; 8];
static READY: OnceLock<()> = OnceLock::new();
fn lock() -> Gate {
    unsafe {
        let s = &raw mut SECTION as *mut _;
        READY.get_or_init(|| InitializeCriticalSection(s));
        EnterCriticalSection(s);
    }
    Gate
}
impl Drop for Gate {
    fn drop(&mut self) {
        unsafe { LeaveCriticalSection(&raw mut SECTION as *mut _) }
    }
}

// ---- COM-Objekte -------------------------------------------------------------------------------

/// Ein Objekt ist nur ein Zeiger auf seine Funktionstabelle; seine Adresse ist der Name.
fn object(table: usize) -> usize {
    Box::leak(Box::new([table, 0, 0, 0])).as_ptr() as usize
}

macro_rules! always {
    ($($name:ident($($a:ident),*) $v:expr;)*) => { $(unsafe extern "system" fn $name($($a: usize),*) -> i32 { $(let _ = $a;)* $v })* };
}
always! {
    ok1(a) 0; ok2(a, b) 0; ok3(a, b, c) 0; ok4(a, b, c, d) 0; one1(a) 1;
    no2(a, b) missing(); no3(a, b, c) missing(); no4(a, b, c, d) missing(); no5(a, b, c, d, e) missing(); no6(a, b, c, d, e, f) missing();
}

fn missing() -> i32 {
    log!("DirectDraw: Methode fehlt");
    GENERIC
}

struct Tables { draw1: usize, draw2: usize, surface: usize, palette: usize, clipper: usize }

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    fn keep(t: &[usize]) -> usize { t.to_vec().leak().as_ptr() as usize }
    fn draw(set_mode: usize) -> usize {
        keep(&[
            query_draw as usize, one1 as usize, ok1 as usize, ok1 as usize, create_clipper as usize, create_palette as usize, create_surface as usize, no3 as usize,
            enum_modes as usize, no5 as usize, ok1 as usize, get_caps as usize, get_mode as usize, no3 as usize, no2 as usize, get_frequency as usize, no2 as usize,
            blank_status as usize, ok2 as usize, restore_mode as usize, set_cooperative_level as usize, set_mode, ok3 as usize, video_mem as usize,
        ])
    }
    T.get_or_init(|| Tables {
        draw1: draw(set_mode as usize),
        draw2: draw(set_mode2 as usize),
        surface: keep(&[
            query_surface as usize, add_ref as usize, release as usize, no2 as usize, no2 as usize, blt as usize, no4 as usize, blt_fast as usize, ok3 as usize, no3 as usize,
            no4 as usize, flip as usize, get_attached as usize, ok2 as usize, get_surface_caps as usize, get_clipper as usize, get_key as usize, get_dc as usize, ok2 as usize,
            no3 as usize, get_palette as usize, get_format as usize, get_desc as usize, ok3 as usize, ok1 as usize, lock_surface as usize, free_dc as usize, ok1 as usize,
            set_clipper as usize, set_key as usize, no3 as usize, set_palette as usize, unlock as usize, no6 as usize, no2 as usize, no3 as usize, get_interface as usize,
            ok2 as usize, ok2 as usize, no3 as usize,
        ]),
        palette: keep(&[no3 as usize, one1 as usize, ok1 as usize, palette_caps as usize, get_entries as usize, ok4 as usize, set_entries as usize]),
        clipper: keep(&[no3 as usize, one1 as usize, ok1 as usize, no4 as usize, clipper_window as usize, ok3 as usize, list_changed as usize, no3 as usize, ok3 as usize]),
    })
}

// ---- IDirectDraw -------------------------------------------------------------------------------

pub unsafe extern "system" fn create(_guid: usize, result: *mut usize, _outer: usize) -> i32 {
    *result = object(tables().draw1);
    0
}

pub unsafe extern "system" fn enumerate(f: unsafe extern "system" fn(usize, *const u8, *const u8, usize) -> i32, ctx: usize) -> i32 {
    f(0, c"Primary Display Driver".as_ptr().cast(), c"display".as_ptr().cast(), ctx);
    0
}

unsafe extern "system" fn query_draw(_me: usize, iid: *const u32, result: *mut usize) -> i32 {
    let t = match *iid { 0x6c14db80 => tables().draw1, 0xb3a6f3e0 => tables().draw2, _ => 0 };
    *result = if t == 0 { 0 } else { object(t) };
    if t == 0 { NO_INTERFACE } else { 0 }
}

unsafe extern "system" fn create_clipper(_me: usize, _flags: usize, result: *mut usize, _outer: usize) -> i32 {
    *result = object(tables().clipper);
    0
}

unsafe extern "system" fn create_palette(_me: usize, _flags: usize, entries: *const u32, result: *mut usize, _outer: usize) -> i32 {
    let o = object(tables().palette);
    let p = std::array::from_fn(|i| if entries.is_null() { 0 } else { swap(*entries.add(i)) });
    let _g = lock();
    PALETTES.insert(o, p);
    *result = o;
    0
}

fn swap(c: u32) -> u32 {
    (c & 0xff) << 16 | c & 0xff00 | c >> 16 & 0xff
}

unsafe fn new_surface(w: i32, h: i32, bpp: i32, caps: u32) -> usize {
    let pitch = w * bpp / 8 + 7 & !7;
    let o = object(tables().surface);
    let pixels = vec![0; (pitch * h / 8 + 8) as usize];
    SURFACES.insert(o, Surface { w, h, pitch, bpp, refs: 1, pixels, caps, back: 0, palette: 0, clipper: 0, key: None });
    o
}

unsafe fn screen() -> (i32, i32, i32) {
    MODE.unwrap_or_else(|| (GetSystemMetrics(0), GetSystemMetrics(1), 16))
}

unsafe extern "system" fn create_surface(_me: usize, desc: *const [u32; 27], result: *mut usize, _outer: usize) -> i32 {
    let d = &*desc;
    let flags = d[1];
    let caps = if flags & 1 != 0 { d[26] } else { 0 };
    let _g = lock();
    let o;
    if caps & PRIMARY != 0 {
        let (w, h, bpp) = screen();
        o = new_surface(w, h, bpp, caps | 0x8000 | 0x20 | VIDEO_MEMORY);
        let mut prev = o;
        let backs = if flags & 0x20 != 0 { d[5] } else { 0 };
        for _ in 0..backs {
            let b = new_surface(w, h, bpp, caps & !(PRIMARY | 0x8000) | 4 | VIDEO_MEMORY);
            (*get(prev)).back = b;
            prev = b;
        }
        if backs > 0 { (*get(prev)).back = o; }
        SCREEN = o;
    } else {
        let w = if flags & 4 != 0 { d[3] as i32 } else { 0 };
        let h = if flags & 2 != 0 { d[2] as i32 } else { 0 };
        if w <= 0 || h <= 0 { return INVALID; }
        o = new_surface(w, h, if flags & 0x1000 != 0 && d[21] == 8 { 8 } else { 16 }, caps | VIDEO_MEMORY);
        if flags & 0x10000 != 0 { (*get(o)).key = Some((d[16], d[17])); }
    }
    *result = o;
    0
}

unsafe fn format(p: *mut u32, bpp: i32) {
    let p = &mut *(p as *mut [u32; 8]);
    *p = if bpp == 8 { [32, 0x60, 0, 8, 0, 0, 0, 0] } else { [32, 0x40, 0, bpp as u32, 0x7c00, 0x3e0, 0x1f, 0] };
}

unsafe fn mode_desc(p: *mut u32, w: i32, h: i32, bpp: i32) {
    *(p as *mut [u32; 27]) = [0; 27];
    for (i, v) in [(0, 108), (1, 0x4100e), (2, h), (3, w), (4, w * bpp / 8), (6, 60)] { *p.add(i) = v as u32; }
    format(p.add(18), bpp);
}

const MODES: [(i32, i32); 11] = [(320, 240), (400, 300), (512, 384), (640, 400), (640, 480), (800, 600), (960, 720), (1024, 768), (1120, 840), (1152, 864), (1280, 960)];

unsafe extern "system" fn enum_modes(_me: usize, _flags: usize, _desc: usize, ctx: usize, f: unsafe extern "system" fn(*mut u32, usize) -> i32) -> i32 {
    for (w, h) in MODES {
        let mut d = [0; 27];
        mode_desc(d.as_mut_ptr(), w, h, 16);
        if f(d.as_mut_ptr(), ctx) == 0 { break; }
    }
    0
}

unsafe extern "system" fn get_caps(_me: usize, a: *mut u32, b: *mut u32) -> i32 {
    for p in [a, b] {
        if p.is_null() { continue; }
        let n = (*p as usize).clamp(4, 400) / 4;
        let d = std::slice::from_raw_parts_mut(p, n);
        d[1..].fill(0);
        if n >= 17 { (d[1], d[3], d[15], d[16]) = (0x4400040, 0x200, 16 << 20, 16 << 20); }
    }
    0
}

unsafe extern "system" fn get_mode(_me: usize, desc: *mut u32) -> i32 {
    let (w, h, b) = screen();
    mode_desc(desc, w, h, b);
    0
}

unsafe extern "system" fn get_frequency(_me: usize, r: *mut u32) -> i32 { *r = 60; 0 }
unsafe extern "system" fn blank_status(_me: usize, r: *mut u32) -> i32 { *r = 1; 0 }

unsafe extern "system" fn video_mem(_me: usize, _caps: usize, total: *mut u32, free: *mut u32) -> i32 {
    for p in [total, free] { if !p.is_null() { *p = 16 << 20; } }
    0
}

unsafe extern "system" fn set_cooperative_level(_me: usize, hwnd: usize, flags: usize) -> i32 {
    log!("DirectDraw: Fenster {hwnd:x}, Modus {flags:x}");
    0
}

unsafe extern "system" fn set_mode(_me: usize, w: i32, h: i32, bpp: i32) -> i32 { mode(w, h, bpp) }
unsafe extern "system" fn set_mode2(_me: usize, w: i32, h: i32, bpp: i32, _hz: usize, _flags: usize) -> i32 { mode(w, h, bpp) }

unsafe fn mode(w: i32, h: i32, bpp: i32) -> i32 {
    log!("DirectDraw: Bildmodus {w}x{h}x{bpp}");
    MODE = Some((w, h, bpp));
    0
}

unsafe extern "system" fn restore_mode(_me: usize) -> i32 { MODE = None; 0 }

// ---- IDirectDrawSurface ------------------------------------------------------------------------

unsafe fn get(o: usize) -> *mut Surface {
    SURFACES.get_mut(&o).map_or(std::ptr::null_mut(), |s| s as *mut _)
}

unsafe extern "system" fn query_surface(me: usize, iid: *const u32, result: *mut usize) -> i32 {
    let ok = matches!(*iid, 0x6c14db81 | 0x57805885 | 0xda044e00);
    *result = if ok { me } else { 0 };
    if ok { 0 } else { NO_INTERFACE }
}

unsafe extern "system" fn add_ref(me: usize) -> i32 {
    let _g = lock();
    SURFACES.get_mut(&me).map_or(0, |s| { s.refs += 1; s.refs })
}

unsafe extern "system" fn release(me: usize) -> i32 {
    let _g = lock();
    let Some(s) = SURFACES.get_mut(&me) else { return 0 };
    s.refs -= 1;
    if s.refs > 0 { return s.refs; }
    let mut k = me;
    while let Some(s) = SURFACES.remove(&k) { k = s.back; }
    if SCREEN == me { SCREEN = 0; }
    0
}

impl Surface {
    fn area(&self, r: *const Rect) -> Rect {
        if r.is_null() { Rect { l: 0, t: 0, r: self.w, b: self.h } } else { unsafe { *r } }
    }
    fn row(&self, y: i32) -> *mut u8 {
        unsafe { (self.pixels.as_ptr() as *mut u8).offset((y * self.pitch) as isize) }
    }
    unsafe fn set(&self, x: i32, y: i32, c: u32) {
        let row = self.row(y);
        if self.bpp == 8 { *row.offset(x as isize) = c as u8 } else { *(row as *mut u16).offset(x as isize) = c as u16 }
    }
    unsafe fn read(&self, x: i32, y: i32) -> u32 {
        let row = self.row(y);
        if self.bpp == 8 { *row.offset(x as isize) as u32 } else { *(row as *const u16).offset(x as isize) as u32 }
    }
}

unsafe extern "system" fn blt(me: usize, dr: *const Rect, src: usize, sr: *const Rect, flags: u32, fx: *const u32) -> i32 {
    let _g = lock();
    let d = get(me);
    if d.is_null() { return INVALID; }
    let a = (*d).area(dr);
    if flags & 0x400 != 0 {
        let c = if fx.is_null() { 0 } else { *fx.add(20) };
        for y in a.t.max(0)..a.b.min((*d).h) {
            for x in a.l.max(0)..a.r.min((*d).w) { (*d).set(x, y, c); }
        }
    } else {
        let s = get(src);
        if s.is_null() { return INVALID; }
        let key = if flags & 0x10000 != 0 && !fx.is_null() { Some((*fx.add(23), *fx.add(24))) } else if flags & 0x8000 != 0 { (*s).key } else { None };
        copy(d, a, s, (*s).area(sr), key);
    }
    changed(me);
    0
}

unsafe extern "system" fn blt_fast(me: usize, x: i32, y: i32, src: usize, sr: *const Rect, flags: u32) -> i32 {
    let _g = lock();
    let (d, s) = (get(me), get(src));
    if d.is_null() || s.is_null() { return INVALID; }
    let b = (*s).area(sr);
    copy(d, Rect { l: x, t: y, r: x + b.w(), b: y + b.h() }, s, b, if flags & 1 != 0 { (*s).key } else { None });
    changed(me);
    0
}

unsafe fn copy(d: *const Surface, a: Rect, s: *const Surface, b: Rect, key: Option<(u32, u32)>) {
    let up = d == s && a.t > b.t; // überlappend: von unten nach oben
    let (d, s) = (&*d, &*s);
    let (dw, dh, sw, sh) = (a.w(), a.h(), b.w(), b.h());
    if dw <= 0 || dh <= 0 || sw <= 0 || sh <= 0 { return; }
    let plain = dw == sw && dh == sh && key.is_none() && d.bpp == s.bpp;
    for i in 0..dh {
        let y = if up { dh - 1 - i } else { i };
        let (dy, sy) = (a.t + y, b.t + (y as i64 * sh as i64 / dh as i64) as i32);
        if dy < 0 || dy >= d.h || sy < 0 || sy >= s.h { continue; }
        if plain {
            let skip = 0.max(-a.l).max(-b.l);
            let n = dw.min(d.w - a.l).min(s.w - b.l) - skip;
            let px = d.bpp / 8;
            if n > 0 { std::ptr::copy(s.row(sy).offset(((b.l + skip) * px) as isize), d.row(dy).offset(((a.l + skip) * px) as isize), (n * px) as usize); }
            continue;
        }
        for x in 0..dw {
            let (dx, sx) = (a.l + x, b.l + (x as i64 * sw as i64 / dw as i64) as i32);
            if dx < 0 || dx >= d.w || sx < 0 || sx >= s.w { continue; }
            let v = s.read(sx, sy);
            if key.is_some_and(|(lo, hi)| v >= lo && v <= hi) { continue; }
            d.set(dx, dy, v);
        }
    }
}

unsafe extern "system" fn flip(me: usize, _target: usize, _flags: usize) -> i32 {
    let _g = lock();
    let a = get(me);
    let b = if a.is_null() { a } else { get((*a).back) };
    if b.is_null() { return INVALID; }
    std::ptr::swap(&raw mut (*a).pixels, &raw mut (*b).pixels);
    present();
    0
}

unsafe extern "system" fn get_attached(me: usize, _caps: usize, result: *mut usize) -> i32 {
    let _g = lock();
    let s = get(me);
    let b = if s.is_null() { s } else { get((*s).back) };
    if b.is_null() { return 0x887600ffu32 as i32; }
    (*b).refs += 1;
    *result = (*s).back;
    0
}

unsafe extern "system" fn get_surface_caps(me: usize, r: *mut u32) -> i32 {
    let _g = lock();
    *r = SURFACES.get(&me).map_or(0, |s| s.caps);
    0
}

unsafe fn describe(s: &Surface, p: *mut u32, pixels: *mut u8) {
    let d = &mut *(p as *mut [u32; 27]);
    *d = [0; 27];
    (d[0], d[1], d[2], d[3], d[4]) = (108, 0x180f, s.h as u32, s.w as u32, s.pitch as u32);
    if s.back != 0 && s.caps & PRIMARY != 0 { d[1] |= 0x20; d[5] = 1; }
    if let Some((lo, hi)) = s.key { d[1] |= 0x10000; (d[16], d[17]) = (lo, hi); }
    d[9] = pixels as u32;
    d[26] = s.caps;
    format(p.add(18), s.bpp);
}

unsafe extern "system" fn get_desc(me: usize, desc: *mut u32) -> i32 {
    lock_surface(me, std::ptr::null(), desc, 0, 0)
}

unsafe extern "system" fn get_format(me: usize, p: *mut u32) -> i32 {
    let _g = lock();
    format(p, SURFACES.get(&me).map_or(16, |s| s.bpp));
    0
}

unsafe extern "system" fn lock_surface(me: usize, r: *const Rect, desc: *mut u32, _flags: usize, _event: usize) -> i32 {
    let _g = lock();
    let s = get(me);
    if s.is_null() { return INVALID; }
    let a = (*s).area(r);
    describe(&*s, desc, (*s).row(a.t).offset((a.l * (*s).bpp / 8) as isize));
    0
}

unsafe extern "system" fn unlock(me: usize, _p: usize) -> i32 {
    let _g = lock();
    changed(me);
    0
}

unsafe extern "system" fn set_key(me: usize, flags: u32, key: *const (u32, u32)) -> i32 {
    let _g = lock();
    if flags & 8 != 0 {
        if let Some(s) = SURFACES.get_mut(&me) { s.key = if key.is_null() { None } else { Some(*key) }; }
    }
    0
}

unsafe extern "system" fn get_key(me: usize, _flags: u32, key: *mut u32) -> i32 {
    let _g = lock();
    let Some((lo, hi)) = SURFACES.get(&me).and_then(|s| s.key) else { return 0x88760186u32 as i32 };
    (*key, *key.add(1)) = (lo, hi);
    0
}

unsafe extern "system" fn set_palette(me: usize, p: usize) -> i32 {
    let _g = lock();
    if let Some(s) = SURFACES.get_mut(&me) { s.palette = p; }
    0
}
unsafe extern "system" fn get_palette(me: usize, r: *mut usize) -> i32 {
    let _g = lock();
    *r = SURFACES.get(&me).map_or(0, |s| s.palette);
    if *r == 0 { 0x88760203u32 as i32 } else { 0 }
}
unsafe extern "system" fn set_clipper(me: usize, p: usize) -> i32 {
    let _g = lock();
    if let Some(s) = SURFACES.get_mut(&me) { s.clipper = p; }
    0
}
unsafe extern "system" fn get_clipper(me: usize, r: *mut usize) -> i32 {
    let _g = lock();
    *r = SURFACES.get(&me).map_or(0, |s| s.clipper);
    0
}
unsafe extern "system" fn get_dc(_me: usize, r: *mut usize) -> i32 { *r = window::scaled_dc(); 0 }
unsafe extern "system" fn free_dc(_me: usize, dc: usize) -> i32 { ReleaseDC(game::WINDOW, dc); 0 }
unsafe extern "system" fn get_interface(_me: usize, r: *mut usize) -> i32 { *r = object(tables().draw1); 0 }

// ---- Palette und Clipper -----------------------------------------------------------------------

unsafe extern "system" fn palette_caps(_me: usize, r: *mut u32) -> i32 { *r = 0x44; 0 }

unsafe extern "system" fn get_entries(me: usize, _flags: usize, first: usize, n: usize, p: *mut u32) -> i32 {
    let _g = lock();
    let Some(pal) = PALETTES.get(&me) else { return INVALID };
    for (i, c) in pal.iter().skip(first).take(n).enumerate() { *p.add(i) = swap(*c); }
    0
}

unsafe extern "system" fn set_entries(me: usize, _flags: usize, first: usize, n: usize, p: *const u32) -> i32 {
    let _g = lock();
    let Some(pal) = PALETTES.get_mut(&me) else { return INVALID };
    for (i, c) in pal.iter_mut().skip(first).take(n).enumerate() { *c = swap(*p.add(i)); }
    if SURFACES.get(&SCREEN).is_some_and(|s| s.palette == me) { changed(SCREEN); }
    0
}

unsafe extern "system" fn clipper_window(_me: usize, r: *mut usize) -> i32 { *r = game::WINDOW; 0 }
unsafe extern "system" fn list_changed(_me: usize, r: *mut i32) -> i32 { *r = 0; 0 }

// ---- Anzeigen ----------------------------------------------------------------------------------

/// Das Spiel baut ein Bild aus vielen Kopien auf. Gezeigt wird es erst, wenn es wieder seine
/// Nachrichten holt, spätestens nach 50 ms: sonst flackert der Aufbau.
unsafe fn changed(surface: usize) {
    if surface != SCREEN { return; }
    if DIRTY == 0 { DIRTY = now_ms(); } else if now_ms() - DIRTY >= 50 { present(); }
}

pub unsafe fn show_pending() {
    if DIRTY != 0 { redraw(); }
}

/// Zeigt das letzte Bild wieder, sobald das Spiel seine Nachrichten holt.
pub unsafe fn later() {
    main_menu::forget();
    DIRTY = now_ms();
}

/// Zeigt das letzte Bild noch einmal (Fenstergröße geändert).
pub unsafe fn repaint() {
    main_menu::forget();
    redraw();
}

pub unsafe fn redraw() {
    let _g = lock();
    present();
}

unsafe fn present() {
    DIRTY = 0;
    let s = get(SCREEN);
    if s.is_null() || game::WINDOW == 0 || glide::is_open() || mouse::paused() { return; }
    if movie::covers() {
        main_menu::forget();
        window::black();
        return;
    }
    let (px, w, h) = pixels(&*s);
    let dc = GetDC(game::WINDOW);
    let r = window::picture();
    // ein offenes Fenster von uns liegt über dem Menü und zeichnet sich selbst
    if (w, h) == (window::W, window::H_) && (overlay::open() && main_menu::on() || main_menu::draw(dc, r, &px)) {
        if testing::due() { testing::save_window("menue", game::WINDOW); }
        ReleaseDC(game::WINDOW, dc);
        return;
    }
    main_menu::forget();
    let r = window::middle();
    window::bars(dc, r);
    SetStretchBltMode(dc, 4 /* HALFTONE */);
    StretchDIBits(dc, r.l, r.t, r.w(), r.h(), 0, 0, w, h, px.as_ptr(), bitmap_info(w, -h).as_ptr(), 0, 0xcc0020);
    if testing::due() { testing::save_window("menue", game::WINDOW); }
    ReleaseDC(game::WINDOW, dc);
}

/// Der sichtbare Teil als 32-Bit-Bild, oberste Zeile zuerst.
unsafe fn pixels(s: &Surface) -> (Vec<u32>, i32, i32) {
    let (w, h) = (s.w.min(window::W), s.h.min(window::H_));
    let pal = PALETTES.get(&s.palette);
    let mut o = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        for x in 0..w {
            let v = s.read(x, y);
            o.push(if s.bpp == 8 { pal.map_or(0, |p| p[v as usize]) } else { rgb(v) });
        }
    }
    (o, w, h)
}

/// Gibt das Menübild als Hintergrund an unsere Menüs.
pub unsafe fn snapshot() {
    let _g = lock();
    let s = get(SCREEN);
    if s.is_null() { return; }
    let (px, w, h) = pixels(&*s);
    let turned = px.chunks(w as usize).rev().flatten().copied().collect();
    overlay::capture(turned, w, h);
}

fn rgb(v: u32) -> u32 {
    let e = |c: u32| (c & 31) << 3 | (c & 31) >> 2;
    e(v >> 10) << 16 | e(v >> 5) << 8 | e(v)
}
