//! Die Videos spielt DirectShow ab, das Windows noch mitbringt. Wir lenken nur den Dateipfad in den
//! Spielordner um und rechnen den Platz des Bildes von 640x480 auf unser Fenster um.

use crate::{mem::*, native::*, *};

/// e436ebb3-524f-11ce-9f53-0020af0ba770 und 56a868b4-0ad4-11ce-b03a-0020af0ba770, wie sie im Speicher stehen
pub const FILTER_GRAPH: [u32; 4] = [0xe436ebb3, 0x11ce524f, 0x2000539f, 0x70a70baf];
const VIDEO_WINDOW: [u32; 4] = [0x56a868b4, 0x11ce0ad4, 0x20003ab0, 0x70a70baf];

// Stellen in den Funktionstabellen von IGraphBuilder und IVideoWindow
const QUERY: usize = 0;
const RENDER_FILE: usize = 13;
const GRAPH_SIZE: usize = 18;
const VISIBLE: usize = 19;
const POSITION: usize = 39;
const WINDOW_SIZE: usize = 46;

type Query = unsafe extern "system" fn(usize, *const [u32; 4], *mut usize) -> i32;
type Render = unsafe extern "system" fn(usize, *const u16, *const u16) -> i32;
type Visible = unsafe extern "system" fn(usize, i32) -> i32;
type Position = unsafe extern "system" fn(usize, i32, i32, i32, i32) -> i32;

static mut QUERY_WAS: Option<Query> = None;
static mut RENDER_WAS: Option<Render> = None;
static mut VISIBLE_WAS: Option<Visible> = None;
static mut POSITION_WAS: Option<Position> = None;

/// Das laufende Video und sein Platz im 640x480-Bild.
static mut MOVIE: usize = 0;
static mut PLACE: Rect = Rect { l: 0, t: 0, r: 0, b: 0 };

pub unsafe fn create(cls: *const [u32; 4], outer: usize, context: u32, iid: *const [u32; 4], result: *mut usize) -> i32 {
    let r = CoCreateInstance(cls, outer, context, iid, result);
    if r < 0 {
        log!("Video: DirectShow fehlt ({r:08x})");
        return r;
    }
    let t = own(*result, GRAPH_SIZE);
    QUERY_WAS = Some(std::mem::transmute(t[QUERY]));
    RENDER_WAS = Some(std::mem::transmute(t[RENDER_FILE]));
    t[QUERY] = on_query as usize;
    t[RENDER_FILE] = on_render as usize;
    r
}

/// Gibt dem Objekt eine eigene Kopie seiner Funktionstabelle (bleibt für immer: wenige hundert Byte je Video).
unsafe fn own(obj: usize, size: usize) -> &'static mut [usize] {
    let copy = slice::<usize>(rd(obj), size).to_vec().leak();
    wr(obj, copy.as_ptr());
    copy
}

unsafe extern "system" fn on_query(me: usize, iid: *const [u32; 4], result: *mut usize) -> i32 {
    let r = QUERY_WAS.unwrap()(me, iid, result);
    if r < 0 || *iid != VIDEO_WINDOW || rd::<usize>(rd::<usize>(*result) + 4 * POSITION) == on_position as usize { return r; }
    let t = own(*result, WINDOW_SIZE);
    VISIBLE_WAS = Some(std::mem::transmute(t[VISIBLE]));
    POSITION_WAS = Some(std::mem::transmute(t[POSITION]));
    t[VISIBLE] = on_visible as usize;
    t[POSITION] = on_position as usize;
    r
}

unsafe extern "system" fn on_render(me: usize, file: *const u16, list: *const u16) -> i32 {
    let n = (0..).take_while(|&i| *file.add(i) != 0).count();
    let path = imports::host_path(&String::from_utf16_lossy(std::slice::from_raw_parts(file, n)));
    let r = RENDER_WAS.unwrap()(me, wide(&path.to_string_lossy()).as_ptr(), list);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    if r < 0 { log!("Video {name}: nicht abspielbar ({r:08x})"); } else { log!("Video {name}: läuft"); }
    r
}

unsafe extern "system" fn on_position(me: usize, x: i32, y: i32, w: i32, h: i32) -> i32 {
    MOVIE = if w > 0 { me } else { 0 };
    PLACE = Rect { l: x, t: y, r: x + w, b: y + h };
    if covers() { ddraw::redraw(); }
    if w > 0 { put() } else { POSITION_WAS.unwrap()(me, x, y, w, h) }
}

unsafe extern "system" fn on_visible(me: usize, on: i32) -> i32 {
    if on == 0 && MOVIE != 0 {
        MOVIE = 0; // gleich danach gibt das Spiel es frei
        ddraw::later();
    }
    VISIBLE_WAS.unwrap()(me, on)
}

/// Ein Video läuft außerhalb der Mission: dahinter ist alles schwarz.
pub unsafe fn covers() -> bool {
    MOVIE != 0 && !glide::is_open()
}

unsafe fn put() -> i32 {
    let c = PLACE;
    let r = if covers() && c.h() > 0 {
        // so groß es geht und in der Mitte: das Spiel legte es als kleines Bild über sein Menü
        window::fit(window::picture(), (c.w(), c.h()))
    } else {
        let p = window::middle();
        let (x, y) = (|v: i32| p.l + v * p.w() / 640, |v: i32| p.t + v * p.h() / 480);
        Rect { l: x(c.l), t: y(c.t), r: x(c.r), b: y(c.b) }
    };
    POSITION_WAS.unwrap()(MOVIE, r.l, r.t, r.w(), r.h())
}

/// Das Fenster hat eine neue Größe.
pub unsafe fn resized() {
    if MOVIE != 0 { put(); }
}
