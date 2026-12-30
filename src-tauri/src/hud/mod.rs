//! Das moderne HUD (settings::MODERN_HUD). Die Lebensanzeige als waagrechter Balken aus schrägen
//! Feldern mit Prozentzahl, für den Roboter links und für den Gegner rechts, wo das Spiel eine
//! zeigt. Verlorenes Leben bleibt kurz hell stehen. Darunter je Waffenplatz eine Karte mit Bild,
//! Munition, Vorrat und Nachladezeit, statt der festen Symbole. Mit zwei Spielern hat jede
//! Bildhälfte ihr eigenes, die rechte gespiegelt am rechten Rand wie ihr Radar. Ausgeschaltet
//! zeichnet das Spiel selbst.

pub mod film;
pub mod icons;
pub mod radar;

use crate::{glide::{self, Fill}, mem::*, native::*, *};

// in den Einheiten der Anzeige: 2560x1920
const LEFT: f32 = 40.0;
const TOP: f32 = 1688.0;
const WIDTH: f32 = 744.0;
const HEIGHT: f32 = 44.0;
const SLANT: f32 = 18.0;
const GAP: f32 = 7.0;
const SEGMENTS: i32 = 10;
const CELL_W: i32 = 36;
const CELL_H: i32 = 64;
const PER_ROW: i32 = 7;
const GLYPHS: [char; 14] = ['0', '1', '2', '3', '4', '5', '6', '7', '8', '9', '%', '∞', '+', 'N'];

static VIEWS: Addr = Addr::new(0x511f50);
static SPLIT: Addr = Addr::new(0x511f54);
static NET: Addr = Addr::new(0x511fa0);
static PLAYERS: Addr = Addr::new(0x511fd0);
/// Je Spieler ein Byte: unbegrenzt Sondermunition (ein Fundstück in der Mission).
static BOOST: Addr = Addr::new(0x511f60);
static BAR: Addr = Addr::new(0x435550);
static WEAPONS: Addr = Addr::new(0x459f40);

static mut INSTALLED: bool = false;

/// Ein Balken: was das Spiel zuletzt wollte, und was gerade zu sehen ist.
struct Bar { wanted: bool, shielded: bool, value: f32, shown: f32, trail: f32, hit: f64, last: f64 }
static mut BARS: [Bar; 2] = [const { Bar { wanted: false, shielded: false, value: 0.0, shown: 0.0, trail: 0.0, hit: 0.0, last: 0.0 } }; 2];

/// Unser HUD zeichnet: eingeschaltet, und kein Netzwerkspiel mit zwei Ansichten.
pub unsafe fn on() -> bool {
    INSTALLED && settings::MODERN_HUD && glide::is_open() && (VIEWS.rd::<i32>() == 1 || shared())
}
/// Zwei Spieler am geteilten Bildschirm.
unsafe fn shared() -> bool {
    VIEWS.rd::<i32>() == 2 && SPLIT.rd::<u8>() != 0 && NET.rd::<i32>() < 0
}
/// Der zweite Spieler, mit der rechten Bildhälfte.
pub unsafe fn is_right(actor: usize) -> bool {
    shared() && actor == rd::<usize>(PLAYERS.at() + 4)
}

/// Wessen Anzeige das Spiel gerade zusammenstellt, und ob es die rechte Hälfte ist.
static mut ACTOR: usize = 0;
static mut RIGHT: bool = false;
static mut CARDS: bool = false;
static mut LONGEST: [i32; 6] = [0; 6];
static mut BEFORE: [i32; 6] = [0; 6];

pub unsafe fn install() {
    let calls = [(0x434d53, 0x435550, take as usize), (0x435317, 0x435550, take as usize), (0x434cb3, 0x459f40, take_weapons as usize)];
    match redirect(&calls) {
        Ok(()) => INSTALLED = true,
        Err(at) => log!("Anzeige bei 0x{at:x} nicht erkannt: HUD wie im Original"),
    }
}

/// Das Spiel will einen Balken zeichnen: 48 hoch ist voll. Blau heißt unverwundbar.
unsafe extern "C" fn take(x: i32, y: i32, height: i32, r: i32, g: i32, b: i32, low: i32) {
    if !on() { return func!(BAR.at(), fn(i32, i32, i32, i32, i32, i32, i32))(x, y, height, r, g, b, low); }
    let own = x < 160;
    let bar = &mut BARS[if own && !RIGHT { 0 } else { 1 }];
    bar.wanted = true;
    bar.shielded = r == 0 && b == 0x7f;
    bar.value = (height as f32 / 48.0).clamp(0.0, 1.0);
    if own && ACTOR != 0 {
        let [h, most]: [i16; 2] = rd(ACTOR + 0x1c);
        if most > 0 { bar.value = (h as f32 / most as f32).clamp(0.0, 1.0); }
    }
}

unsafe extern "C" fn take_weapons(actor: usize) {
    ACTOR = actor;
    RIGHT = on() && is_right(actor);
    if on() && cheats::playing() { CARDS = true; } else { func!(WEAPONS.at(), fn(usize))(actor); }
}

/// Die Farben der drei Zielkreuze des Spiels.
const ACCENTS: [u32; 3] = [0xffb020, 0xff4a5a, 0x5a8cff];

unsafe fn card(i: usize) {
    const Y0: f32 = 1762.0;
    const Y1: f32 = 1882.0;
    const LEAN: f32 = (Y1 - Y0) * SLANT / HEIGHT;
    const W: f32 = (WIDTH + 28.0 - 20.0) / 3.0;
    const MID: f32 = (Y0 + Y1) / 2.0;
    let data: usize = rd(ACTOR + 0xac);
    let cheats::Slot { id, mut ammo, mut extra, wait } = cheats::slot(data, i);
    let boost = rd::<u8>(BOOST.at().wrapping_add_signed(rd::<i8>(data + 0xc1) as isize)) != 0;
    let special = boost || extra > 0;
    if boost { (ammo, extra) = (extra, 0); }
    let ammo = ammo.max(0);
    let full = cheats::full(data, id) as f32;
    let empty = ammo == 0 && !special;
    let few = !special && (ammo as f32) < full * 0.2;
    let accent = ACCENTS[i];
    let right = RIGHT;
    // die Ecke links unten; rechts gespiegelt, die Waffen aber in derselben Reihenfolge
    let x = 26.0 + (if right { 2 - i } else { i }) as f32 * (W + 10.0);
    let n = if right { i + 3 } else { i };

    let part = |from: f32, to: f32, top: f32, bottom: f32, a: u32, b: u32, alpha: u8| {
        let (l0, l1) = ((Y1 - top) / (Y1 - Y0) * LEAN, (Y1 - bottom) / (Y1 - Y0) * LEAN);
        let (a, b) = ((a, alpha), (b, alpha));
        let p = if right {
            [(2560.0 - x - to - l0, top), (2560.0 - x - from - l0, top), (2560.0 - x - from - l1, bottom), (2560.0 - x - to - l1, bottom)]
        } else {
            [(x + from + l0, top), (x + to + l0, top), (x + to + l1, bottom), (x + from + l1, bottom)]
        };
        glide::quad(p, a, b, Fill::Plain);
    };

    part(0.0, W, Y0, Y1, 0, 0, 130);
    if special { part(0.0, W, Y0, Y1, mix(0xffd870, 0, 0.3), 0, (70.0 + 50.0 * wave(1.5)) as u8); }
    // lange Nachladezeit: ein heller Schleier, der nach links abläuft
    if wait > BEFORE[n] { LONGEST[n] = wait; }
    BEFORE[n] = wait;
    if wait > 0 && LONGEST[n] > 90 { part(6.0, 6.0 + (W - 6.0) * (wait as f32 / LONGEST[n] as f32).min(1.0), Y0, Y1, 0xffffff, 0xffffff, 45); }
    part(0.0, 6.0, Y0, Y1, accent, accent, if empty { 90 } else { 255 });

    if let Some((u, v)) = icons::find(id) {
        const SIZE: f32 = 100.0;
        // gespiegelt steht das Bild innen, die Zahl außen
        let ix = if right { 2560.0 - x - W - LEAN / 2.0 + 9.0 } else { x + LEAN / 2.0 + 9.0 };
        let iy = MID - SIZE / 2.0 - 3.0;
        let tint = if empty { (0x505050, 140) } else { (0xffffff, 255) };
        glide::quad(rect(ix, iy, SIZE, SIZE), tint, tint, Fill::Picture(u, v, 45.0, 45.0));
    }

    // Munition, rechtsbündig
    let endless = cheats::AMMUNITION && !right && !special;
    let color = if special && extra == 0 { 0xffd870 } else if empty || few { mix(0xf03c32, 0xffffff, if empty { 0.0 } else { 0.35 * wave(1.0) }) } else { 0xffffff };
    const GW: f32 = 34.0;
    const GH: f32 = 60.0;
    let edge = if right { 2560.0 - x - LEAN / 2.0 - 16.0 } else { x + W + LEAN / 2.0 - 13.0 };
    if endless { glyph('∞', edge - 29.0 - 28.0, MID - GH * 0.9 - 6.0, GW * 1.8, GH * 1.8, color); } else {
        let text = ammo.to_string();
        word(&text, edge - text.len() as f32 * 29.0, MID - GH / 2.0 - 4.0, GW, GH, 29.0, color);
    }
    if extra > 0 {
        // Sondermunition wird zuerst verschossen: klein darüber
        let text = format!("+{extra}");
        word(&text, edge + (if right { -20.0 } else { 18.0 }) - text.len() as f32 * 19.0, Y0 - 3.0, 23.0, 40.0, 19.0, 0xffd870);
    }

    // Vorrat
    part(6.0, W, Y1 - 7.0, Y1, 0xffffff, 0xffffff, 30);
    let left = if endless || special && extra == 0 { 1.0 } else if full > 0.0 { (ammo as f32 / full).clamp(0.0, 1.0) } else { 0.0 };
    let color = if few { 0xf03c32 } else { accent };
    if left > 0.0 { part(6.0, 6.0 + (W - 6.0) * left, Y1 - 7.0, Y1, color, color, 230); }
}

/// Schwingt zwischen 0 und 1, so oft in der Sekunde.
pub fn wave(hz: f64) -> f32 {
    0.5 + 0.5 * ((seconds() * hz % 1.0) as f32 * std::f32::consts::TAU).sin()
}

/// Nach der Anzeige des Spiels, einmal je Bild.
pub unsafe fn draw() {
    radar::draw();
    if std::mem::take(&mut CARDS) {
        wide::pane(if RIGHT { 1.0 } else { -1.0 });
        for i in 0..3 { card(i); }
    }
    for (i, b) in BARS.iter_mut().enumerate() {
        if std::mem::take(&mut b.wanted) {
            wide::pane(if i == 1 { 1.0 } else { -1.0 });
            bar(b, i == 1);
        }
    }
}

unsafe fn bar(b: &mut Bar, right: bool) {
    let now = seconds();
    let dt = (now - b.last) as f32;
    // neu zu sehen (Missionsbeginn, Pause): gleich der richtige Stand
    if dt > 0.5 { (b.shown, b.trail) = (b.value, b.value); } else {
        if b.value < b.shown - 0.001 { b.hit = now; }
        b.shown = b.value.min(b.shown + dt * 0.8);
        if b.trail < b.shown { b.trail = b.shown; } else if now - b.hit > 0.4 { b.trail = b.shown.max(b.trail - dt * 0.6); }
    }
    b.last = now;

    let color = if b.shielded { 0x3ca0ff } else { health(b.shown) };
    let pulse = if b.shown < 0.25 && !b.shielded { 0.4 + 0.6 * wave(2.0) } else { 1.0 };

    // Grund mit feinem Rand
    slab(right, -14.0, -12.0, WIDTH + 28.0, HEIGHT + 24.0, 0, 0, 130);
    slab(right, -14.0, HEIGHT + 9.0, WIDTH + 28.0, 3.0, color, color, 200);

    let step = (WIDTH + GAP) / SEGMENTS as f32;
    let w = step - GAP;
    for i in 0..SEGMENTS {
        let x = i as f32 * step;
        slab(right, x, 0.0, w, HEIGHT, 0xffffff, 0xffffff, 28);
        let part = |v: f32| (v * SEGMENTS as f32 - i as f32).clamp(0.0, 1.0);
        let (full, trail) = (part(b.shown), part(b.trail));
        if trail > full { slab(right, x + w * full, 0.0, w * (trail - full), HEIGHT, 0xffffff, 0xffd0c0, 210); }
        if full > 0.0 { slab(right, x, 0.0, w * full, HEIGHT, mix(color, 0xffffff, 0.3), mix(color, 0, 0.25), (245.0 * pulse) as u8); }
    }

    // aufgerundet: 0 % heißt wirklich zerstört
    let text = ((b.shown * 100.0 - 0.001).ceil() as i32).to_string();
    let (gw, gh, advance) = (50.0, 89.0, 44.0);
    let long = text.len() as f32 * advance;
    let (at, y) = (if right { 2560.0 - LEFT - long - 40.0 } else { LEFT + 4.0 }, TOP - 12.0 - gh);
    word(&text, at, y, gw, gh, advance, 0xffffff);
    glyph('%', at + long + 6.0, y + gh * 0.36, gw * 0.58, gh * 0.58, color);
}

fn health(v: f32) -> u32 {
    if v >= 0.6 { 0x38d998 } else if v >= 0.35 { mix(0xffb830, 0x38d998, (v - 0.35) / 0.25) } else { mix(0xf03c32, 0xffb830, ((v - 0.15) / 0.2).clamp(0.0, 1.0)) }
}

fn mix(a: u32, b: u32, f: f32) -> u32 {
    [0, 8, 16].iter().map(|s| {
        let (a, b) = ((a >> s & 255) as f32, (b >> s & 255) as f32);
        ((a + (b - a) * f) as u32) << s
    }).sum()
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> [(f32, f32); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

/// Ein schräges Feld im Balken, rechts gespiegelt; oben und unten verschieden gefärbt.
unsafe fn slab(right: bool, x: f32, y: f32, w: f32, h: f32, top: u32, bottom: u32, alpha: u8) {
    let lean = |at: f32| (HEIGHT - at) / HEIGHT * SLANT;
    let (x0, x1, y0, y1) = (LEFT + x + lean(y), LEFT + x + lean(y + h), TOP + y, TOP + y + h);
    let p = if right { [(2560.0 - x0 - w, y0), (2560.0 - x0, y0), (2560.0 - x1, y1), (2560.0 - x1 - w, y1)] } else { [(x0, y0), (x0 + w, y0), (x1 + w, y1), (x1, y1)] };
    glide::quad(p, (top, alpha), (bottom, alpha), Fill::Plain);
}

unsafe fn word(text: &str, mut x: f32, y: f32, w: f32, h: f32, advance: f32, color: u32) {
    for c in text.chars() {
        glyph(c, x, y, w, h, color);
        x += advance;
    }
}

/// Ein Zeichen, um einen Punkt zentriert.
pub unsafe fn letter(c: char, x: f32, y: f32, w: f32, h: f32, color: u32) {
    glyph(c, x - w / 2.0, y - h / 2.0, w, h, color);
}

unsafe fn glyph(c: char, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let i = GLYPHS.iter().position(|g| *g == c).unwrap_or(0) as i32;
    let fill = Fill::Glyph((i % PER_ROW * CELL_W) as f32, (i / PER_ROW * CELL_H) as f32, CELL_W as f32, CELL_H as f32);
    // ein weicher Schatten hält die Zahl auch vor hellem Boden lesbar
    for (d, c) in [(4.0, (0, 190)), (0.0, (color, 255))] { glide::quad(rect(x + d, y + d, w, h), c, c, fill); }
}

/// Die Ziffern als 256x256 RGBA: weiß, die Form in der Deckung.
pub unsafe fn page() -> Vec<u32> {
    let mut page = vec![0; 256 * 256];
    let mut bits = std::ptr::null_mut();
    let dc = CreateCompatibleDC(0);
    let bmp = CreateDIBSection(dc, bitmap_info(256, -256).as_ptr(), 0, &mut bits, 0, 0);
    if bmp != 0 {
        let font = CreateFontW(-52, 0, 0, 0, 600, 0, 0, 0, 1, 0, 0, 4 /* geglättet */, 0, wide("Bahnschrift").as_ptr());
        let (old_bmp, old_font) = (SelectObject(dc, bmp), SelectObject(dc, font));
        SetBkMode(dc, 1);
        SetTextColor(dc, 0xffffff);
        for (i, c) in GLYPHS.iter().enumerate() {
            let (x, y) = (i as i32 % PER_ROW * CELL_W, i as i32 / PER_ROW * CELL_H);
            let mut r = Rect { l: x, t: y, r: x + CELL_W, b: y + CELL_H };
            DrawTextW(dc, wide(&c.to_string()).as_ptr(), 1, &mut r, 0x25 | 0x800); // mittig, einzeilig
        }
        GdiFlush();
        for (i, p) in page.iter_mut().enumerate() { *p = 0xffffff | (*bits.add(i) >> 8 & 255) << 24; }
        SelectObject(dc, old_font);
        SelectObject(dc, old_bmp);
        DeleteObject(font);
        DeleteObject(bmp);
    }
    DeleteDC(dc);
    page
}
