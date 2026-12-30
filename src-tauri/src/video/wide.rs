//! Breitbild. Das Spiel projiziert in ein festes 4:3-Bild von 2560x1920 Einheiten. Machen wir die
//! Welt vorher um K schmaler, passt links und rechts mehr davon hinein, und Glide zieht das Bild
//! danach auf die ganze Breite: man sieht mehr, nichts ist verzerrt. Die Anzeigen bleiben 4:3 und
//! rücken an die Ränder. Verfahren nach src/platform/wide.rs und walker.rs von future_rust_cop (MIT).

use crate::{glide, mem::*, window};

/// Nächster freier Eintrag der Zeichenliste, je 0x38 Byte.
static FREE: Addr = Addr::new(0x511dc0);
/// Nicht 0: geteilter Bildschirm, jede Hälfte 1280 Einheiten breit.
static SPLIT: Addr = Addr::new(0x511f54);
static SPRITE: Addr = Addr::new(0x457140);
static TERRAIN: Addr = Addr::new(0x452fd0);
static OBJECT: Addr = Addr::new(0x4572a0);
static MARKERS: Addr = Addr::new(0x435330);
const RECORD: usize = 0x38;

/// Breite eines 4:3-Bildes im Verhältnis zu unserem; 1: kein Breitbild.
static mut K: f32 = 1.0;
static mut INSTALLED: bool = false;
/// Zielkreuze, die schon an ihrer Stelle im Weltbild stehen.
static mut PLACED: Vec<usize> = vec![];

pub unsafe fn install() {
    let (s, t, o) = (sprite as usize, terrain as usize, object as usize);
    let calls = [
        (0x4374da, 0x457140, s), (0x434caa, 0x435330, markers as usize),
        (0x452e7b, 0x452fd0, t), (0x4530f7, 0x452fd0, t), (0x453161, 0x452fd0, t), (0x4531d1, 0x452fd0, t), (0x453242, 0x452fd0, t),
        (0x428149, 0x4572a0, o), (0x430c22, 0x4572a0, o), (0x437783, 0x4572a0, o), (0x447ee4, 0x4572a0, o),
    ];
    match redirect(&calls) {
        Ok(()) => INSTALLED = true,
        Err(at) => log!("Sichtprüfung bei 0x{at:x} nicht erkannt: Missionen bleiben 4:3"),
    }
}

/// Zwischen zwei Bildern: übernimmt das eingestellte Format.
pub unsafe fn frame() {
    let (w, h) = window::ratio();
    K = (window::W * h) as f32 / (window::H_ * w) as f32;
    PLACED.clear();
}

/// Um so viel rückt die Welt zusammen.
pub unsafe fn k() -> f32 {
    if INSTALLED { K } else { 1.0 }
}
pub unsafe fn narrow(x: i32) -> i32 {
    if k() == 1.0 { x } else { (x as f32 * K).round() as i32 }
}

// ---- Wohin Glide zeichnet ----------------------------------------------------------------------

/// Die Welt, über das ganze Bild.
pub unsafe fn world() {
    glide::set_view(if INSTALLED { 1.0 } else { K }, 0.0);
}
/// Eine 4:3-Fläche: -1 am linken Rand, 0 in der Mitte, 1 am rechten.
pub unsafe fn pane(side: f32) {
    glide::set_view(K, side * (1.0 - K));
}

// ---- Vor der Projektion und beim Aussortieren --------------------------------------------------

/// Ein flaches Bild in der Welt: x, y, z, Rest, Breite, Höhe.
unsafe extern "C" fn sprite(p: *mut i16) -> i32 {
    for i in [0, 4] { *p.add(i) = narrow(*p.add(i) as i32) as i16; }
    func!(SPRITE.at(), fn(*mut i16) -> i32)(p)
}

/// Ist eine Kugel im Gelände zu sehen?
unsafe extern "C" fn terrain(p: *mut i32, r: i32) -> i32 {
    let x = *p;
    *p = narrow(x);
    let seen = func!(TERRAIN.at(), fn(*mut i32, i32) -> i32)(p, r);
    *p = x;
    seen
}

/// Dasselbe für Figuren und Dinge.
unsafe extern "C" fn object(p: *mut i16, r: i32) -> i32 {
    let x = *p;
    *p = narrow(x as i32) as i16;
    let seen = func!(OBJECT.at(), fn(*mut i16, i32) -> i32)(p, r);
    *p = x;
    seen
}

/// Die Zielkreuze zeichnet das Spiel mit den Anzeigen, sie gehören aber zu ihrem Ziel in der Welt.
unsafe extern "C" fn markers(player: usize) {
    let from: usize = FREE.rd();
    func!(MARKERS.at(), fn(usize))(player);
    let to: usize = FREE.rd();
    if k() == 1.0 || to < from || to - from > RECORD * 256 { return; }
    for r in (from..to).step_by(RECORD) {
        // bis zum Sortieren steht vorne die Tiefe; 0 sind die Anzeigen
        if rd::<u8>(r + 4) & 7 != 0 && rd::<u32>(r) == 0 { place(r); }
    }
}

// ---- Die Anzeigen ------------------------------------------------------------------------------

/// So viele Einheiten hat eine Angabe in diesem Eintrag: Art 5 rechnet in 640x480, 6 in Spielpixeln.
unsafe fn unit(kind: u8) -> i32 {
    if kind == 5 { 4 } else { (2560 / glide::resolution().0).max(1) }
}

/// Breite und Höhe eines flachen Bildes, in seinen eigenen Angaben.
unsafe fn size(r: usize) -> (i32, i32) {
    let t: u8 = rd(r + 4);
    if t & 0x80 == 0 { return (rd::<i16>(r + 0x2c) as i32, rd::<i16>(r + 0x2e) as i32); }
    let k = if t & 7 == 5 { 2 } else { 1 };
    (rd::<u8>(r + 10) as i32 * k, rd::<u8>(r + 11) as i32 * k)
}

/// Links, oben, rechts, unten in 2560x1920 Einheiten.
unsafe fn extent(r: usize) -> [i32; 4] {
    let kind = rd::<u8>(r + 4) & 7;
    let xy = |i: usize| (rd::<i16>(r + 0x28 + 4 * i) as i32, rd::<i16>(r + 0x2a + 4 * i) as i32);
    if kind < 5 {
        return (0..kind as usize).map(xy).fold([i32::MAX, i32::MAX, i32::MIN, i32::MIN], |e, (x, y)| [e[0].min(x), e[1].min(y), e[2].max(x), e[3].max(y)]);
    }
    let ((x, y), (w, h), u) = (xy(0), size(r), unit(kind));
    [x * u, y * u, (x + w) * u, (y + h) * u]
}

/// Die Mitte des Bildes oder der Bildhälfte.
unsafe fn center() -> i32 {
    if SPLIT.rd::<u8>() != 0 { 640 } else { 1280 }
}

/// Verschiebt einen Eintrag der mittleren 4:3-Fläche dorthin, wo er im Weltbild läge. Flache Bilder
/// behalten ihre Größe.
unsafe fn place(r: usize) {
    PLACED.push(r);
    let kind = rd::<u8>(r + 4) & 7;
    let center = center();
    let to = |x: i32, c: i32| (c as f32 + (x - c) as f32 / K).round() as i32 as i16;
    if kind < 5 {
        for i in 0..kind as usize { let at = r + 0x28 + 4 * i; wr(at, to(rd::<i16>(at) as i32, center)); }
    } else {
        let half = size(r).0 / 2;
        wr(r + 0x28, to(rd::<i16>(r + 0x28) as i32 + half, center / unit(kind)) - half as i16);
    }
}

/// Was von oben bis unten reicht (Blenden, Trennstrich der Bildhälften), auf die ganze Breite.
pub unsafe fn stretch(records: &[usize]) {
    if k() == 1.0 { return; }
    for &r in records {
        let e = extent(r);
        if e[1] <= 8 && e[3] >= 1911 && !PLACED.contains(&r) { place(r); }
    }
}

/// Diese Einträge sind gezeichnet: ihren Speicher nimmt das Spiel gleich wieder, etwa für die
/// Schrift der anderen Bildhälfte.
pub unsafe fn drawn(records: &[usize]) {
    PLACED.retain(|r| !records.contains(r));
}

/// Teilt die Anzeigen auf: links, Mitte, rechts. Buchstaben einer Zeile bleiben zusammen.
pub unsafe fn sides(records: &[usize]) -> [Vec<usize>; 3] {
    let all: Vec<_> = records.iter().map(|&r| extent(r)).collect();
    let letter: Vec<_> = records.iter().zip(&all).map(|(&r, e)| rd::<u8>(r + 4) & 7 >= 5 && !PLACED.contains(&r) && e[2] - e[0] <= 160 && e[3] - e[1] <= 160).collect();
    let mut side: Vec<Option<usize>> = vec![None; records.len()];
    for i in 0..records.len() {
        if side[i].is_some() { continue; }
        let (mut group, mut e, mut next) = (vec![i], all[i], 0);
        side[i] = Some(1);
        while let Some(&a) = group.get(next).filter(|_| letter[i]) {
            next += 1;
            let a = all[a];
            for (j, b) in all.iter().enumerate() {
                if side[j].is_some() || !letter[j] || b[0] - a[2] > 96 || a[0] - b[2] > 96 || b[1] - a[3] > 8 || a[1] - b[3] > 8 { continue; }
                side[j] = Some(1);
                group.push(j);
                e = [e[0].min(b[0]), e[1].min(b[1]), e[2].max(b[2]), e[3].max(b[3])];
            }
        }
        let middle = (e[0] + e[2]) / 2 - center();
        let to = if middle.abs() <= 160 || PLACED.contains(&records[i]) { 1 } else if middle < 0 { 0 } else { 2 };
        for j in group { side[j] = Some(to); }
    }
    std::array::from_fn(|s| records.iter().zip(&side).filter(|(_, to)| **to == Some(s)).map(|(&r, _)| r).collect())
}
