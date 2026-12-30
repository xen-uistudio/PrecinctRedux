//! 3dfx Glide 2.x auf OpenGL: das Spiel zeichnet damit seine Missionen. Es liefert fertig
//! projizierte, nach Tiefe sortierte Dreiecke; schwarze Texel sind durchsichtig (Chroma Key).
//! Gezeichnet wird in ein Kindfenster über dem Spielfenster.

use crate::{gl::*, mem::*, native::*, *};
use std::collections::BTreeMap;

const TEXTURE_2D: u32 = 0xde1;
const TEXTURE_ARRAY: u32 = 0x8c1a;
const ARRAY_BUFFER: u32 = 0x8892;
const FRAMEBUFFER: u32 = 0x8d40;
const READ_BUFFER: u32 = 0x8ca8;
const DRAW_BUFFER: u32 = 0x8ca9;
const RENDERBUFFER: u32 = 0x8d41;
const LAYERS: u32 = 64;
const TMU: u32 = 4 << 20;
const FLOATS: usize = 21;
const MAX_VERTICES: usize = 30000;

#[derive(Clone, Copy, PartialEq)]
struct State { src: u32, dst: u32, key: bool, linear: bool, x0: i32, y0: i32, x1: i32, y1: i32 }
#[derive(Clone, Copy)]
struct Texture { layer: u32, w: i32, h: i32, bytes: u32 }

/// Was mit dem OpenGL-Kontext entsteht und vergeht.
#[derive(Clone, Copy)]
struct Gl {
    window: H, dc: H, rc: H,
    program: u32, show: u32, vertices: u32, no_vertices: u32,
    fbo: u32, colors: u32, resolved: u32, picture: u32,
    u_screen: i32, u_view: i32, u_key: i32, u_linear: i32, u_gamma: i32,
    flip: bool,
}

static mut GL: Option<Gl> = None;
/// Die Auflösung, mit der das Spiel Glide geöffnet hat; die gezeichnete; die Einheiten der Eckpunkte.
static mut SIZE: (i32, i32) = (640, 480);
static mut REAL: (i32, i32) = (0, 0);
static mut SPACE: (i32, i32) = (0, 0);
/// Welcher Teil des Bildes diese Einheiten bekommt: Breite und Mitte, das ganze ist (1, 0).
static mut VIEW: (f32, f32) = (0.0, 0.0);
const START: State = State { src: 4, dst: 0, key: false, linear: false, x0: 0, y0: 0, x1: 0, y1: 0 };
static mut STATE: State = START;
static mut DRAWN: State = START;
static mut MODE: u32 = 4;
static mut CONSTANT: u32 = 0;
static mut CC: u32 = 0;
static mut AC: u32 = 0;
static mut INVERT: u32 = 0;
static mut SOURCE: u32 = u32::MAX;
/// Kommazahlen als Bitmuster, weil auch ganze Zahlen dazwischen stehen.
static mut BATCH: Vec<u32> = vec![];
static mut TEXTURES: BTreeMap<u32, Texture> = BTreeMap::new();

pub unsafe fn is_open() -> bool {
    GL.is_some()
}
pub unsafe fn resolution() -> (i32, i32) {
    SIZE
}

/// Die Einheiten der folgenden Eckpunkte: so viele auf das ganze Bild.
pub unsafe fn set_space(w: i32, h: i32) {
    let Some(g) = GL else { return };
    if (w, h) == SPACE { return; }
    flush();
    SPACE = (w, h);
    glUniform4f(g.u_screen, w as f32, h as f32, if g.flip { -1.0 } else { 1.0 }, 0.0);
}

/// Auf welchen Teil der Bildbreite die folgenden Eckpunkte kommen.
pub unsafe fn set_view(width: f32, middle: f32) {
    let Some(g) = GL else { return };
    if (width, middle) == VIEW { return; }
    flush();
    VIEW = (width, middle);
    glUniform4f(g.u_view, width, middle, 0.0, 0.0);
}

// ---- Zeichnen ----------------------------------------------------------------------------------

/// Platz auf der Texturebene (s, t, 1/Tiefe), das Feld darauf und die Ebene.
struct Tex { stq: [f32; 3], area: [f32; 4], layer: u32 }

unsafe fn put(x: f32, y: f32, rgba: [f32; 4], t: Tex) {
    let c = |s: u32| (CONSTANT >> s & 255) as f32 / 255.0;
    let [s, v, q] = t.stq;
    let [r, g, b, a] = rgba.map(|v| v / 255.0);
    let f = [x, y, r, g, b, a, c(16), c(8), c(0), c(24), s * q, v * q, q, t.area[0], t.area[1], t.area[2], t.area[3]];
    BATCH.extend_from_slice(&f.map(f32::to_bits));
    BATCH.extend_from_slice(&[CC, AC, INVERT, t.layer]);
}

unsafe fn begin(state: State, mode: u32) {
    if state != DRAWN || mode != MODE || BATCH.len() > (MAX_VERTICES - 8) * FLOATS {
        flush();
        (DRAWN, MODE) = (state, mode);
    }
}

/// Ein Punkt, eine Linie oder ein Dreieck.
unsafe fn add(mode: u32, v: &[*const f32]) {
    if GL.is_none() { return; }
    if SOURCE == FILM && settings::MODERN_HUD && v.len() == 3 && film_part(v) { return; }
    begin(STATE, mode);
    let layer = TEXTURES.get(&SOURCE).map_or(255, |t| t.layer);
    let (mut st, mut area) = ([(0f32, 0f32); 3], [f32::MAX, f32::MAX, f32::MIN, f32::MIN]);
    for (v, st) in v.iter().zip(&mut st) {
        // GrVertex: x y z r g b ooz a oow, dann TMU 0: sow tow oow
        let w = if *v.add(11) != 0.0 { *v.add(11) } else { 1.0 };
        let (s, t) = (*v.add(9) / w, *v.add(10) / w);
        *st = (s, t);
        area = [area[0].min(s), area[1].min(t), area[2].max(s), area[3].max(t)];
    }
    let color = |v: *const f32| [*v.add(3), *v.add(4), *v.add(5), *v.add(7)];
    if let [a, b] = *v {
        // eine Linie als Rechteck, so breit wie ein Bildpunkt der Spielauflösung
        let (dx, dy) = (*b - *a, *b.add(1) - *a.add(1));
        let len = (dx * dx + dy * dy).sqrt().max(1e-3);
        let half = SPACE.0 as f32 / SIZE.0 as f32 / 2.0;
        let (nx, ny) = (-dy / len * half, dx / len * half);
        for (i, k) in [(0, 1.0), (0, -1.0), (1, 1.0), (1, 1.0), (0, -1.0), (1, -1.0)] {
            let p = v[i];
            put(*p + nx * k, *p.add(1) + ny * k, color(p), Tex { stq: [st[i].0, st[i].1, 1.0], area, layer });
        }
        return;
    }
    let mut q = [1.0; 3];
    if v.len() == 3 && layer != 255 && SPACE.0 == 2560 && settings::PERSPECTIVE { q = depth::find([0, 1, 2].map(|i| (*v[i], *v[i].add(1)))); }
    for (i, &p) in v.iter().enumerate() {
        put(*p, *p.add(1), color(p), Tex { stq: [st[i].0, st[i].1, q[i]], area, layer });
    }
}

/// Die Textur, in deren unterem Rand das Spiel seine Einblendungen ablegt.
static mut FILM: u32 = u32::MAX;

/// Ein Dreieck der Einblendung? Das erste der beiden kennt das ganze Rechteck und löst unser Bild aus.
unsafe fn film_part(v: &[*const f32]) -> bool {
    let (mut p, mut st) = ([f32::MAX, f32::MAX, f32::MIN, f32::MIN], [f32::MAX, f32::MAX, f32::MIN, f32::MIN]);
    for &v in v {
        let w = if *v.add(11) != 0.0 { *v.add(11) } else { 1.0 };
        for (b, (x, y)) in [(&mut p, (*v, *v.add(1))), (&mut st, (*v.add(9) / w, *v.add(10) / w))] { *b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]; }
    }
    if st != [0.0, film::ROWS.0 as f32, 64.0, 256.0] { return false; }
    let corner = v.iter().any(|&v| *v == p[2] && *v.add(1) == p[1]);
    !corner || film::draw(p[0], p[1], p[2] - p[0], p[3] - p[1])
}

/// Lädt eine der beiden Ebenen für die Einblendungen.
pub unsafe fn film_page(i: u32, px: &[u32]) {
    if GL.is_none() { return; }
    flush();
    glTexSubImage3D(TEXTURE_ARRAY, 0, 0, 0, (LAYERS + 2 + i) as i32, 256, 256, 1, 0x1908, 0x1401, px.as_ptr());
}

/// Ein Viereck aus dem Bild einer Einblendung, das im Rechteck r liegt.
pub unsafe fn film(p: [(f32, f32); 4], r: (f32, f32, f32, f32), page: u32, alpha: u8) {
    if GL.is_none() { return; }
    begin(State { src: 1, dst: 5, key: false, linear: true, x0: 0, y0: 0, x1: SIZE.0, y1: SIZE.1 }, 4);
    let saved = (CC, AC, INVERT);
    (CC, AC, INVERT) = (0x01000103, 1, 0);
    for i in [0, 1, 2, 0, 2, 3] {
        let (x, y) = p[i];
        let st = [(x - r.0) / r.2 * film::BIG.0, (y - r.1) / r.3 * film::BIG.1, 1.0];
        put(x, y, [255.0, 255.0, 255.0, alpha as f32], Tex { stq: st, area: [0.0, 0.0, film::BIG.0, film::BIG.1], layer: LAYERS + 2 + page });
    }
    (CC, AC, INVERT) = saved;
}

/// Was ein Viereck unseres HUDs zeigt: nur Farbe, ein Feld der Ziffernebene oder eines der Waffenbilder (x, y, Breite, Höhe).
#[derive(Clone, Copy)]
pub enum Fill { Plain, Glyph(f32, f32, f32, f32), Picture(f32, f32, f32, f32) }

/// Ein Viereck unseres HUDs: links oben, rechts oben, rechts unten, links unten; Farbe 0xRRGGBB und
/// Deckung oben und unten.
pub unsafe fn quad(p: [(f32, f32); 4], top: (u32, u8), bottom: (u32, u8), fill: Fill) {
    if GL.is_none() { return; }
    let picture = matches!(fill, Fill::Picture(..));
    begin(State { src: 1, dst: 5, key: picture, linear: true, x0: 0, y0: 0, x1: SIZE.0, y1: SIZE.1 }, 4);
    let saved = (CC, AC, INVERT);
    // Farbe des Eckpunkts; Deckung ebenso, bei Ziffern mal der aus der Textur
    let (layer, [u, v, w, h]) = match fill {
        Fill::Plain => (255, [0.0; 4]),
        Fill::Glyph(u, v, w, h) => (LAYERS + 1, [u, v, w, h]),
        Fill::Picture(u, v, w, h) => (LAYERS, [u, v, w, h]),
    };
    (CC, AC, INVERT) = (if picture { 0x01000103 } else { 1 }, if layer != 255 { 0x01000103 } else { 1 }, 0);
    let color = |(c, a): (u32, u8)| [(c >> 16 & 255) as f32, (c >> 8 & 255) as f32, (c & 255) as f32, a as f32];
    let (area, st) = ([u, v, u + w, v + h], [(u, v), (u + w, v), (u + w, v + h), (u, v + h)]);
    for i in [0, 1, 2, 0, 2, 3] {
        put(p[i].0, p[i].1, color(if i < 2 { top } else { bottom }), Tex { stq: [st[i].0, st[i].1, 1.0], area, layer });
    }
    (CC, AC, INVERT) = saved;
}

fn factor(f: u32, src: bool) -> u32 {
    match f {
        2 => if src { 0x306 } else { 0x300 },
        6 => if src { 0x307 } else { 0x301 },
        15 => 0x308,
        0..=7 => [0, 0x302, 0x306, 0x304, 1, 0x303, 0x307, 0x305][f as usize],
        _ => 1,
    }
}

unsafe fn flush() {
    let Some(g) = GL else { return };
    if BATCH.is_empty() { return; }
    clip(g, DRAWN);
    glEnable(0xbe2);
    glBlendFunc(factor(DRAWN.src, true), factor(DRAWN.dst, false));
    glUniform1i(g.u_key, DRAWN.key as i32);
    glUniform1i(g.u_linear, DRAWN.linear as i32);
    glBufferData(ARRAY_BUFFER, BATCH.len() as isize * 4, BATCH.as_ptr().cast(), 0x88e0);
    glDrawArrays(MODE, 0, (BATCH.len() / FLOATS) as i32);
    BATCH.clear();
}

unsafe fn clip(g: Gl, s: State) {
    let (x0, x1) = (s.x0 * REAL.0 / SIZE.0, s.x1 * REAL.0 / SIZE.0);
    let (y0, y1) = (s.y0 * REAL.1 / SIZE.1, s.y1 * REAL.1 / SIZE.1);
    glEnable(0xc11);
    glScissor(x0, if g.flip { y0 } else { REAL.1 - y1 }, (x1 - x0).max(0), (y1 - y0).max(0));
}

// ---- Texturen ----------------------------------------------------------------------------------

fn size(lod: u32, aspect: u32) -> (i32, i32) {
    let l = 256 >> lod.min(8);
    if aspect <= 3 { (l, (l >> (3 - aspect)).max(1)) } else { ((l >> (aspect - 3).min(8)).max(1), l) }
}

fn required(small: u32, large: u32, aspect: u32, format: u32) -> i32 {
    let sum: i32 = (large..=small.max(large)).map(|l| size(l, aspect)).map(|(w, h)| w * h * if format >= 8 { 2 } else { 1 }).sum();
    sum + 7 & !7
}

/// Zeilen r0 bis r1 einer Textur.
unsafe fn upload(addr: u32, lod: u32, aspect: u32, format: u32, data: *const u8, rows: Option<(i32, i32)>) {
    if GL.is_none() || data.is_null() { return; }
    flush();
    let (w, h) = size(lod, aspect);
    let (r0, r1) = rows.filter(|r| r.1 >= 0).unwrap_or((0, h - 1));
    let bytes = (w * h * if format >= 8 { 2 } else { 1 }) as u32;
    let tex = match TEXTURES.get(&addr) {
        Some(t) if (t.w, t.h) == (w, h) => *t,
        _ => {
            TEXTURES.retain(|&k, t| k >= addr + bytes || addr >= k + t.bytes);
            let Some(layer) = (0..LAYERS).find(|l| TEXTURES.values().all(|t| t.layer != *l)) else {
                log!("Glide: kein Platz für eine Textur");
                return;
            };
            let t = Texture { layer, w, h, bytes };
            TEXTURES.insert(addr, t);
            if (w, h) != (256, 256) { log!("Glide: Textur {w}x{h}"); }
            t
        }
    };
    if rows == Some(film::ROWS) { FILM = addr; }
    let px: Vec<u32> = (0..(w * (r1 - r0 + 1)) as usize).map(|i| texel(format, data, i)).collect();
    glTexSubImage3D(TEXTURE_ARRAY, 0, 0, r0, tex.layer as i32, w, r1 - r0 + 1, 1, 0x1908, 0x1401, px.as_ptr());
}

unsafe fn texel(format: u32, d: *const u8, i: usize) -> u32 {
    let v = if format >= 8 { *(d as *const u16).add(i) as u32 } else { *d.add(i) as u32 };
    let rgba = |r: u32, g: u32, b: u32, a: u32| r | g << 8 | b << 16 | a << 24;
    let e5 = |x: u32| (x & 31) << 3 | (x & 31) >> 2;
    match format {
        0xb => rgba(e5(v >> 10), e5(v >> 5), e5(v), if v & 0x8000 != 0 { 255 } else { 0 }),
        0xa => { let g = v >> 5 & 63; rgba(e5(v >> 11), g << 2 | g >> 4, e5(v), 255) }
        0xc => rgba((v >> 8 & 15) * 17, (v >> 4 & 15) * 17, (v & 15) * 17, (v >> 12) * 17),
        0xd => rgba(v & 255, v & 255, v & 255, v >> 8),
        0 => rgba((v >> 5) * 36, (v >> 2 & 7) * 36, (v & 3) * 85, 255),
        2 => rgba(255, 255, 255, v),
        3 => rgba(v, v, v, 255),
        _ => 0xffff00ff,
    }
}

// ---- Fenster -----------------------------------------------------------------------------------

static mut VISIBLE: bool = false;

unsafe fn open_window(resolution: u32, origin: u32) -> Result<(), String> {
    close_window();
    SIZE = match resolution {
        0 => (320, 200), 1 => (320, 240), 2 => (400, 256), 3 => (512, 384), 4 => (640, 200), 5 => (640, 350), 6 => (640, 400),
        8 => (800, 600), 9 => (960, 720), 0xa => (856, 480), 0xb => (512, 256), 0xc => (1024, 768), 0xd => (1280, 1024), 0xe => (1600, 1200),
        _ => (640, 480),
    };
    let r = window::picture();
    REAL = target(r);
    log!("Glide: {}x{}, gezeichnet mit {}x{}", SIZE.0, SIZE.1, REAL.0, REAL.1);
    main_menu::started();
    // WS_CHILD | WS_DISABLED: Mausklicks gehen an das Spielfenster. Sichtbar erst mit dem ersten Bild
    VISIBLE = false;
    let window = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("").as_ptr(), 0x48000000, r.l, r.t, r.w(), r.h(), game::WINDOW, 0, 0, 0);
    let dc = GetDC(window);
    let rc = open(dc)?;
    smooth::opened(dc);
    STATE = State { x1: SIZE.0, y1: SIZE.1, ..START };
    DRAWN = STATE;
    TEXTURES.clear();
    FILM = u32::MAX;
    film::lost();

    let program = gl::program(include_str!("shaders/vertex.glsl"), include_str!("shaders/fragment.glsl"))?;
    let show = gl::program(include_str!("shaders/show_vertex.glsl"), include_str!("shaders/show_fragment.glsl"))?;
    glUseProgram(program);
    let no_vertices = make(glGenVertexArrays);
    let vertices = make(glGenVertexArrays);
    glBindVertexArray(vertices);
    glBindBuffer(ARRAY_BUFFER, make(glGenBuffers));
    let mut at = 0;
    for (slot, n) in [(0, 2), (1, 4), (2, 4), (3, 3), (4, 4)] {
        glEnableVertexAttribArray(slot);
        glVertexAttribPointer(slot, n, 0x1406, 0, FLOATS as i32 * 4, at * 4);
        at += n as usize;
    }
    glEnableVertexAttribArray(5);
    glVertexAttribIPointer(5, 4, 0x1405, FLOATS as i32 * 4, at * 4);

    glBindTexture(TEXTURE_ARRAY, texture());
    glTexImage3D(TEXTURE_ARRAY, 0, 0x8058, 256, 256, LAYERS as i32 + 4, 0, 0x1908, 0x1401, std::ptr::null());
    for (i, page) in [icons::page(), hud::page()].iter().enumerate() {
        glTexSubImage3D(TEXTURE_ARRAY, 0, 0, 0, LAYERS as i32 + i as i32, 256, 256, 1, 0x1908, 0x1401, page.as_ptr());
    }
    for name in [0x2801, 0x2800] { glTexParameteri(TEXTURE_ARRAY, name, 0x2600); }

    let picture = texture();
    glBindTexture(TEXTURE_2D, picture);
    for (name, value) in [(0x2801, 0x2601), (0x2800, 0x2601), (0x2802, 0x812f), (0x2803, 0x812f)] { glTexParameteri(TEXTURE_2D, name, value); }
    let g = Gl {
        window, dc, rc, program, show, vertices, no_vertices, picture,
        fbo: make(glGenFramebuffers), colors: make(glGenRenderbuffers), resolved: make(glGenFramebuffers),
        u_screen: uniform(program, c"screen"), u_view: uniform(program, c"view"), u_key: uniform(program, c"key"), u_linear: uniform(program, c"linear"), u_gamma: uniform(show, c"gamma"),
        flip: origin != 0,
    };
    GL = Some(g);
    (SPACE, VIEW) = ((0, 0), (0.0, 0.0));
    set_space(SIZE.0, SIZE.1);
    wide::frame();
    wide::pane(0.0);
    allocate(g);
    log!("Glide bereit (GL-Fehler {:x})", glGetError());
    Ok(())
}

/// So groß wird gezeichnet.
unsafe fn target(r: Rect) -> (i32, i32) {
    let k = if settings::DOUBLE && r.w() <= 4096 { 2 } else { 1 };
    (r.w() * k, r.h() * k)
}

/// Bildspeicher in der aktuellen Größe: einer mit 4x Kantenglättung, einer für das fertige Bild.
unsafe fn allocate(g: Gl) {
    glBindFramebuffer(FRAMEBUFFER, g.resolved);
    glTexImage2D(TEXTURE_2D, 0, 0x8058, REAL.0, REAL.1, 0, 0x1908, 0x1401, std::ptr::null());
    glFramebufferTexture2D(FRAMEBUFFER, 0x8ce0, TEXTURE_2D, g.picture, 0);
    glBindFramebuffer(FRAMEBUFFER, g.fbo);
    glBindRenderbuffer(RENDERBUFFER, g.colors);
    glRenderbufferStorageMultisample(RENDERBUFFER, 4, 0x8058, REAL.0, REAL.1);
    glFramebufferRenderbuffer(FRAMEBUFFER, 0x8ce0, RENDERBUFFER, g.colors);
    glViewport(0, 0, REAL.0, REAL.1);
}

/// Das Spielfenster hat eine neue Größe: das letzte Bild gestreckt zeigen, solange der Benutzer
/// zieht (das Spiel steht dabei). Das nächste Bild entsteht in der neuen Auflösung.
pub unsafe fn resized() {
    let Some(g) = GL else { return };
    let r = window::picture();
    MoveWindow(g.window, r.l, r.t, r.w(), r.h(), 0);
    if wglGetCurrentContext() == g.rc { show(g); }
}

unsafe fn show(g: Gl) {
    if !std::mem::replace(&mut VISIBLE, true) { ShowWindow(g.window, 8 /* ohne Fokus */); }
    let r = window::picture();
    let (w, h) = (r.w(), r.h());
    glDisable(0xc11);
    glDisable(0xbe2);
    glBindFramebuffer(FRAMEBUFFER, 0);
    glViewport(0, 0, w, h);
    glUseProgram(g.show);
    glBindVertexArray(g.no_vertices);
    glUniform4f(g.u_gamma, 100.0 / settings::BRIGHTNESS as f32, 0.0, 0.0, 0.0);
    glDrawArrays(4, 0, 3);
    glUseProgram(g.program);
    glBindVertexArray(g.vertices);
    glViewport(0, 0, REAL.0, REAL.1);
    if testing::due() {
        testing::save("glide", &read_pixels(w, h), w, h, true);
    }
    SwapBuffers(g.dc);
    glBindFramebuffer(FRAMEBUFFER, g.fbo);
}

unsafe fn read_pixels(w: i32, h: i32) -> Vec<u32> {
    let mut px = vec![0; (w * h) as usize];
    glReadPixels(0, 0, w, h, 0x80e1, 0x1401, px.as_mut_ptr());
    px
}

unsafe fn close_window() {
    let Some(g) = GL else { return };
    // das letzte Bild ist der Hintergrund des Pausenmenüs
    let r = window::picture();
    let (w, h) = (r.w(), r.h());
    let pixels = texture();
    glBindTexture(TEXTURE_2D, pixels);
    glTexImage2D(TEXTURE_2D, 0, 0x8058, w, h, 0, 0x1908, 0x1401, std::ptr::null());
    let small = make(glGenFramebuffers);
    glBindFramebuffer(FRAMEBUFFER, small);
    glFramebufferTexture2D(FRAMEBUFFER, 0x8ce0, TEXTURE_2D, pixels, 0);
    glBindFramebuffer(READ_BUFFER, g.resolved);
    glDisable(0xc11);
    glBlitFramebuffer(0, 0, REAL.0, REAL.1, 0, 0, w, h, 0x4000, 0x2601);
    glBindFramebuffer(READ_BUFFER, small);
    overlay::capture(read_pixels(w, h), w, h);
    wglMakeCurrent(0, 0);
    wglDeleteContext(g.rc);
    ReleaseDC(g.window, g.dc);
    GL = None;
    DestroyWindow(g.window);
    BATCH.clear();
}

static mut SHOWN: f64 = 0.0;
static mut WORST: f64 = 0.0;
static mut WORK: f64 = 0.0;
static mut FRAMES: i32 = 0;

/// Im Test: Bilder und die längste Zeit dazwischen seit der letzten Frage.
pub unsafe fn cost() -> String {
    let s = format!("{FRAMES} Bilder, längstes {:.1} ms, Ausgabe je {:.1} ms", WORST * 1000.0, WORK * 1000.0 / FRAMES.max(1) as f64);
    (WORST, WORK, FRAMES) = (0.0, 0.0, 0);
    s
}

unsafe extern "system" fn buffer_swap(_interval: i32) {
    let began = seconds();
    if SHOWN != 0.0 { WORST = WORST.max(began - SHOWN); }
    SHOWN = began;
    FRAMES += 1;
    present();
    WORK += seconds() - began;
}

unsafe fn present() {
    depth::clear();
    wide::frame();
    mouse::frame();
    zoom::frame();
    cheats::test_frame();
    cheats::frame();
    let Some(g) = GL else { return };
    flush();
    glDisable(0xc11);
    glBindFramebuffer(READ_BUFFER, g.fbo);
    glBindFramebuffer(DRAW_BUFFER, g.resolved);
    glBlitFramebuffer(0, 0, REAL.0, REAL.1, 0, 0, REAL.0, REAL.1, 0x4000, 0x2600);
    show(g);
    let t = target(window::picture());
    if t == REAL { return; }
    REAL = t;
    allocate(g);
    log!("Glide: gezeichnet mit {}x{}", REAL.0, REAL.1);
}

// ---- Die Glide-Funktionen ----------------------------------------------------------------------

unsafe extern "system" fn void0() {}
unsafe extern "system" fn void1(_a: u32) {}
unsafe extern "system" fn one1(_a: u32) -> i32 { 1 }
unsafe extern "system" fn void3(_a: u32, _b: u32, _c: u32) {}
unsafe extern "system" fn void7(_a: u32, _b: u32, _c: u32, _d: u32, _e: u32, _f: u32, _g: u32) {}
unsafe extern "system" fn query_boards(n: *mut u32) -> i32 { *n = 1; 1 }

/// Eine Voodoo mit 6 MB Bildspeicher und einer Textureinheit.
unsafe extern "system" fn query_hardware(p: *mut [u32; 16]) -> i32 {
    *p = [1, 0, 6, 2, 1, 0, 1, TMU >> 20, 0, 0, 0, 0, 0, 0, 0, 0];
    1
}

unsafe extern "system" fn win_open(_hwnd: H, res: u32, _refresh: u32, _format: u32, origin: u32, _buffers: u32, _aux: u32) -> i32 {
    match open_window(res, origin) {
        Ok(()) => 1,
        Err(e) => { log!("Glide: {e}"); 0 }
    }
}

unsafe extern "system" fn win_close() { close_window(); }
unsafe extern "system" fn width() -> i32 { SIZE.0 }
unsafe extern "system" fn height() -> i32 { SIZE.1 }

unsafe extern "system" fn clear(color: u32, _alpha: u32, _depth: u32) {
    let Some(g) = GL else { return };
    flush();
    clip(g, STATE);
    let c = |s: u32| (color >> s & 255) as f32 / 255.0;
    glClearColor(c(16), c(8), c(0), 1.0);
    glClear(0x4000);
}

unsafe extern "system" fn triangle(a: *const f32, b: *const f32, c: *const f32) { add(4, &[a, b, c]); }
unsafe extern "system" fn line(a: *const f32, b: *const f32) { add(4, &[a, b]); }
unsafe extern "system" fn point(a: *const f32) { add(0, &[a]); }
unsafe extern "system" fn clip_window(x0: i32, y0: i32, x1: i32, y1: i32) { STATE = State { x0, y0, x1, y1, ..STATE }; }

unsafe extern "system" fn color_combine(f: u32, k: u32, local: u32, other: u32, invert: u32) {
    CC = f | k << 8 | local << 16 | other << 24;
    INVERT = INVERT & 2 | invert & 1;
}
unsafe extern "system" fn alpha_combine(f: u32, k: u32, local: u32, other: u32, invert: u32) {
    AC = f | k << 8 | local << 16 | other << 24;
    INVERT = INVERT & 1 | (invert & 1) << 1;
}

unsafe extern "system" fn constant(c: u32) { CONSTANT = c; }
unsafe extern "system" fn alpha_blend(src: u32, dst: u32, _a: u32, _b: u32) { STATE = State { src, dst, ..STATE }; }
unsafe extern "system" fn key_mode(on: u32) { STATE.key = on != 0; }
unsafe extern "system" fn filter(_tmu: u32, _min: u32, mag: u32) { STATE.linear = mag != 0; }
unsafe extern "system" fn gamma(_g: f32) {} // die Helligkeit kommt aus unseren Einstellungen
unsafe extern "system" fn min_address(_tmu: u32) -> u32 { 0 }
unsafe extern "system" fn max_address(_tmu: u32) -> u32 { TMU - 0x20000 }
unsafe extern "system" fn mem_required(_even_odd: u32, i: *const [u32; 4]) -> i32 { required((*i)[0], (*i)[1], (*i)[2], (*i)[3]) }
unsafe extern "system" fn calc_mem(small: u32, large: u32, aspect: u32, format: u32) -> i32 { required(small, large, aspect, format) }
unsafe extern "system" fn download(_tmu: u32, addr: u32, _even_odd: u32, i: *const [u32; 5]) { upload(addr, (*i)[1], (*i)[2], (*i)[3], (*i)[4] as *const u8, None); }
unsafe extern "system" fn download_level(_tmu: u32, addr: u32, lod: u32, large: u32, aspect: u32, format: u32, _even_odd: u32, data: *const u8) {
    if lod == large { upload(addr, lod, aspect, format, data, None); }
}
unsafe extern "system" fn download_part(_tmu: u32, addr: u32, lod: u32, large: u32, aspect: u32, format: u32, _even_odd: u32, data: *const u8, r0: i32, r1: i32) {
    if lod == large { upload(addr, lod, aspect, format, data, Some((r0, r1))); }
}
unsafe extern "system" fn source(_tmu: u32, addr: u32, _even_odd: u32, _info: usize) { SOURCE = addr; }

/// GetProcAddress für glide2x.dll. Fehlendes bekommt einen Platzhalter, der sich meldet.
pub unsafe fn function(name: &str) -> usize {
    let n = name.trim_start_matches('_');
    match n {
        "grGlideInit@0" | "grGlideShutdown@0" | "grSstIdle@0" => void0 as usize,
        "grSstQueryBoards@4" => query_boards as usize,
        "grSstQueryHardware@4" => query_hardware as usize,
        "grSstSelect@4" | "grChromakeyValue@4" | "grDepthBufferMode@4" | "grDitherMode@4" => void1 as usize,
        "grSstWinOpen@28" => win_open as usize,
        "grSstWinClose@0" => win_close as usize,
        "grSstControl@4" => one1 as usize,
        "grSstScreenWidth@0" => width as usize,
        "grSstScreenHeight@0" => height as usize,
        "grBufferClear@12" => clear as usize,
        "grBufferSwap@4" => buffer_swap as usize,
        "grDrawTriangle@12" | "guDrawTriangleWithClip@12" => triangle as usize,
        "grDrawLine@8" => line as usize,
        "grDrawPoint@4" => point as usize,
        "grClipWindow@16" => clip_window as usize,
        "grColorCombine@20" => color_combine as usize,
        "grAlphaCombine@20" => alpha_combine as usize,
        "grTexCombine@28" => void7 as usize,
        "grConstantColorValue@4" => constant as usize,
        "grAlphaBlendFunction@16" => alpha_blend as usize,
        "grChromakeyMode@4" => key_mode as usize,
        "grTexFilterMode@12" => filter as usize,
        "grTexClampMode@12" | "grTexMipMapMode@12" => void3 as usize,
        "grGammaCorrectionValue@4" => gamma as usize,
        "grTexMinAddress@4" => min_address as usize,
        "grTexMaxAddress@4" => max_address as usize,
        "grTexTextureMemRequired@8" => mem_required as usize,
        "grTexCalcMemRequired@16" => calc_mem as usize,
        "grTexDownloadMipMap@16" => download as usize,
        "grTexDownloadMipMapLevel@32" => download_level as usize,
        "grTexDownloadMipMapLevelPartial@40" => download_part as usize,
        "grTexSource@16" => source as usize,
        _ => {
            let bytes: u16 = n.rsplit_once('@').and_then(|(_, b)| b.parse().ok()).unwrap_or(0);
            let c = code(16);
            wr(c, [0x31u8, 0xc0, 0xc2]); // xor eax, eax; ret n
            wr(c + 3, bytes);
            log!("Glide: {name} fehlt");
            c
        }
    }
}
