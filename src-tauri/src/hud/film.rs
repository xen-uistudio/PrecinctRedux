//! Die kurzen Einblendungen in der Mission („Am Einsatzort eingetroffen“). Das Spiel zeigt sie als
//! 64x48 Bildpunkte mit 256 Farben, zehn Bilder in der Sekunde, achtfach vergrößert. Mit unserem HUD
//! rechnen wir sie auf die vierfache Auflösung hoch, blenden von Bild zu Bild und fassen sie ein.

use crate::{glide, mem::*, native::seconds};

type Color = [f32; 3];
const W: usize = 64;
const H: usize = 48;
/// Der äußerste Bildpunkt rundum ist der grüne Rahmen des Originals.
const INNER: (usize, usize) = (W - 2, H - 2);
/// Vierfach, ohne den Rand jenseits der letzten Bildpunkte.
pub const BIG: (f32, f32) = ((INNER.0 * 4 - 3) as f32, (INNER.1 * 4 - 3) as f32);
/// Die Zeilen der Texturebene, in die das Spiel jedes Bild lädt.
pub const ROWS: (i32, i32) = (208, 255);

static LOAD: Addr = Addr::new(0x4154d0);
static mut PAGES: [Vec<u32>; 2] = [vec![], vec![]];
/// Welche der beiden Ebenen das neue Bild hat; Beginn der Einblendung und des neuen Bildes.
static mut NEW: usize = 0;
static mut BEGAN: f64 = 0.0;
static mut CHANGED: f64 = 0.0;
static mut SEEN: f64 = 0.0;
/// Das neue Bild gehört zu einer anderen Szene: nicht überblenden.
static mut CUT: bool = true;
static mut STALE: [bool; 2] = [false; 2];

pub unsafe fn install() {
    if let Err(at) = redirect(&[(0x416ee4, 0x4154d0, take as usize)]) { log!("Einblendungen bei 0x{at:x} nicht erkannt: wie im Original"); }
}

/// Ein neues Bild: 64x48 Farbnummern und die Palette (555).
unsafe extern "C" fn take(px: *const u8, palette: *const u16) {
    func!(LOAD.at(), fn(*const u8, *const u16))(px, palette);
    let color = |x: usize, y: usize| {
        // die Zeilen liegen in vier Streifen verschachtelt: 0, 12, 24, 36, 1, 13 ...; Farbe 0 ist leer
        let row = (y + 1) % (H / 4) * 4 + (y + 1) / (H / 4);
        let v = match *px.add(row * W + x + 1) { 0 => 0, n => *palette.add(n as usize) as u32 };
        [v >> 10, v >> 5, v].map(|c| (c & 31) as f32 * 255.0 / 31.0)
    };
    let small: Vec<Color> = (0..INNER.0 * INNER.1).map(|i| color(i % INNER.0, i / INNER.0)).collect();
    let big = enlarge(&enlarge(&calm(&small, INNER.0), INNER.0), INNER.0 * 2);
    let big = sharpen(&big, INNER.0 * 4);

    let now = seconds();
    let mut page = vec![0xff000000u32; 256 * 256];
    for (i, c) in big.iter().enumerate() {
        page[i / (INNER.0 * 4) * 256 + i % (INNER.0 * 4)] = 0xff000000 | c[0] as u32 | (c[1] as u32) << 8 | (c[2] as u32) << 16;
    }
    let start = now - SEEN > 0.5;
    if start { BEGAN = now; }
    let old = &PAGES[NEW];
    let light = |p: u32| (p & 255) as i32 + (p >> 8 & 255) as i32 + (p >> 16 & 255) as i32;
    CUT = start || old.is_empty() || {
        let far: i64 = old.iter().zip(&page).step_by(7).map(|(a, b)| (light(*a) - light(*b)).abs() as i64).sum();
        far / (old.len() as i64 / 7) > 110
    };
    NEW ^= 1;
    PAGES[NEW] = page;
    STALE[NEW] = true;
    (CHANGED, SEEN) = (now, now);
}

/// Die Texturebenen sind neu angelegt.
pub fn lost() {
    unsafe { STALE = [true; 2] };
}

/// Zeichnet statt des Spiels an derselben Stelle. Falsch: es gibt kein Bild.
pub unsafe fn draw(x: f32, y: f32, w: f32, h: f32) -> bool {
    if PAGES[NEW].is_empty() { return false; }
    for i in 0..2 {
        if std::mem::take(&mut STALE[i]) && !PAGES[i].is_empty() { glide::film_page(i as u32, &PAGES[i]); }
    }
    let now = seconds();
    SEEN = now;
    // geht wie ein alter Bildschirm von der Mitte her auf
    let open = ((now - BEGAN) as f32 / 0.22).clamp(0.02, 1.0);
    let ease = 1.0 - (1.0 - open).powi(3);
    let half = h / 2.0 * ease;
    let (t, b) = (y + h / 2.0 - half, y + h / 2.0 + half);
    let cut = 40.0f32.min(half);
    let plain = glide::Fill::Plain;
    let go = 0x38d998;

    slanted(x - 12.0, t - 12.0, x + w + 12.0, b + 12.0, cut + 5.0, |p| glide::quad(p, (0, 170), (0, 170), plain));
    slanted(x - 4.0, t - 4.0, x + w + 4.0, b + 4.0, cut + 1.5, |p| glide::quad(p, (go, 150), (go, 150), plain));
    let part = if CUT { 1.0 } else { ((now - CHANGED) / 0.1).clamp(0.0, 1.0) };
    slanted(x, t, x + w, b, cut, |p| {
        if part < 1.0 { glide::film(p, (x, t, w, b - t), (NEW ^ 1) as u32, 255); }
        glide::film(p, (x, t, w, b - t), NEW as u32, (part * 255.0) as u8);
    });
    // Winkel an den beiden rechten Ecken, wo nichts abgeschnitten ist
    let bar = |x0: f32, y0: f32, x1: f32, y1: f32| glide::quad([(x0, y0), (x1, y0), (x1, y1), (x0, y1)], (go, 255), (go, 255), plain);
    let long = 64.0f32.min(half);
    bar(x + w + 12.0 - long, t - 16.0, x + w + 18.0, t - 10.0);
    bar(x + w + 12.0, t - 16.0, x + w + 18.0, t - 12.0 + long);
    bar(x - 18.0, b + 10.0, x - 12.0 + long, b + 16.0);
    bar(x - 18.0, b + 12.0 - long, x - 12.0, b + 16.0);
    if open < 1.0 { slanted(x, t, x + w, b, cut, |p| glide::quad(p, (0xffffff, ((1.0 - open) * 200.0) as u8), (0xffffff, ((1.0 - open) * 200.0) as u8), plain)); }
    true
}

/// Ein Feld mit abgeschnittener Ecke oben links und unten rechts, aus drei Vierecken.
unsafe fn slanted(l: f32, t: f32, r: f32, b: f32, k: f32, mut f: impl FnMut([(f32, f32); 4])) {
    f([(l + k, t), (r, t), (r, t + k), (l, t + k)]);
    if b - k > t + k { f([(l, t + k), (r, t + k), (r, b - k), (l, b - k)]); }
    f([(l, b - k), (r, b - k), (r - k, b), (l, b)]);
}

// ---- Vergrößern --------------------------------------------------------------------------------

fn light(c: Color) -> f32 {
    c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11
}
fn at(px: &[Color], w: usize, x: i32, y: i32) -> Color {
    let h = px.len() / w;
    px[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize]
}

/// Nimmt das Rastern der 256 Farben weg: mittelt über Nachbarn, die fast gleich sind.
fn calm(px: &[Color], w: usize) -> Vec<Color> {
    (0..px.len()).map(|i| {
        let (x, y, own) = ((i % w) as i32, (i / w) as i32, px[i]);
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for dy in -1..=1 { for dx in -1..=1 {
            let c = at(px, w, x + dx, y + dy);
            let far = (0..3).map(|k| (c[k] - own[k]).abs()).fold(0.0, f32::max);
            let weight = (1.0 - far / 42.0).max(0.0) * if dx == 0 && dy == 0 { 1.5 } else if dx == 0 || dy == 0 { 1.0 } else { 0.6 };
            for k in 0..3 { sum[k] += c[k] * weight; }
            all += weight;
        } }
        sum.map(|s| s / all)
    }).collect()
}

/// Doppelt so groß. Neue Punkte entstehen entlang der Kante statt quer dazu: Schrift bleibt ohne Treppen.
fn enlarge(px: &[Color], w: usize) -> Vec<Color> {
    let h = px.len() / w;
    let mut o = vec![[0.0; 3]; px.len() * 4];
    for (i, c) in px.iter().enumerate() { o[i / w * 2 * w * 2 + i % w * 2] = *c; }
    // zuerst die Punkte in der Mitte von vieren, dann die übrigen zwischen den nun vorhandenen
    for (first, dirs) in [(true, [(1, 1), (1, -1)]), (false, [(1, 0), (0, 1)])] {
        let from = o.clone();
        let get = |x: i32, y: i32| {
            // am Rand auf den nächsten Punkt derselben Art
            let fit = |v: i32, n: i32| if v < 0 { v + 2 * ((1 - v) / 2) } else if v >= n { v - 2 * ((v - n) / 2 + 1) } else { v };
            from[fit(y, h as i32 * 2) as usize * w * 2 + fit(x, w as i32 * 2) as usize]
        };
        for y in 0..h as i32 * 2 { for x in 0..w as i32 * 2 {
            if if first { x & y & 1 == 0 } else { (x + y) & 1 == 0 } { continue; }
            let rough = |(dx, dy): (i32, i32)| {
                let step = |x: i32, y: i32| (light(get(x + dx, y + dy)) - light(get(x - dx, y - dy))).abs();
                let (sx, sy) = (dy, dx); // quer dazu
                step(x, y) + if first { step(x + 2 * dx, y + 2 * dy) + step(x - 2 * dx, y - 2 * dy) + step(x + 2, y) + step(x - 2, y) + step(x, y + 2) + step(x, y - 2) } else {
                    step(x + sx + dx, y + sy + dy) + step(x + sx - dx, y + sy - dy) + step(x - sx + dx, y - sy + dy) + step(x - sx - dx, y - sy - dy) + step(x + 2 * sx, y + 2 * sy) + step(x - 2 * sx, y - 2 * sy)
                }
            };
            let along = |(dx, dy): (i32, i32)| {
                let [a, b, c, d] = [-3, -1, 1, 3].map(|k| get(x + k * dx, y + k * dy));
                std::array::from_fn::<f32, 3, _>(|k| ((b[k] + c[k]) * 9.0 - a[k] - d[k]) / 16.0)
            };
            let [p, q] = dirs.map(|d| 1.0 / (1.0 + rough(d)).powi(4));
            let [a, b] = dirs.map(along);
            o[y as usize * w * 2 + x as usize] = std::array::from_fn(|k| ((a[k] * p + b[k] * q) / (p + q)).clamp(0.0, 255.0));
        } }
    }
    o
}

/// Kanten etwas kräftiger, ohne über die Nachbarn hinauszuschießen.
fn sharpen(px: &[Color], w: usize) -> Vec<Color> {
    (0..px.len()).map(|i| {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let near: [Color; 8] = std::array::from_fn(|k| { let (dx, dy) = [(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, 1), (1, -1), (-1, 1)][k]; at(px, w, x + dx, y + dy) });
        std::array::from_fn(|k| {
            let (lo, hi, sum) = near.iter().fold((px[i][k], px[i][k], 0.0), |(l, h, s), c| (l.min(c[k]), h.max(c[k]), s + c[k]));
            (px[i][k] + (px[i][k] - sum / 8.0) * 0.9).clamp(lo, hi)
        })
    }).collect()
}
