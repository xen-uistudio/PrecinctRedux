//! Schärferes Bild: das Spiel rechnet seine Eckpunkte in 2560x1920 Einheiten und rundet sie erst
//! beim Zeichnen auf seine Auflösung. Hier bekommt Glide die ungerundeten Einheiten; nur Schrift
//! (Art 6) bleibt in Spielpixeln und wird getrennt gezeichnet. Verfahren nach
//! src/platform/walker.rs von future_rust_cop (MIT).

use crate::{glide, hud, mem::*, wide};

static FUNCTION: Addr = Addr::new(0x4393e0);
static TABLE: Addr = Addr::new(0x43a168);
static PLAIN: Addr = Addr::new(0x4397cd);
static HUD_NODE: Addr = Addr::new(0x499ad0);
static RESOLUTION: Addr = Addr::new(0x511e58);
static SPLIT: Addr = Addr::new(0x511f54);
static STATE: Addr = Addr::new(0x511fb8);
/// Die Endabrechnung: eine Tafel über das ganze Bild.
const RESULTS: i32 = 0xd;

static mut ORIGINAL: Option<unsafe extern "C" fn(usize, u32)> = None;
static mut WORLD: Vec<usize> = vec![];
static mut PANEL: Vec<usize> = vec![];
/// Steuersätze (Bildhälften bei zwei Spielern): Ort, nächster, ihre x-Angabe.
static mut CONTROLS: Vec<(usize, usize, i16)> = vec![];
static mut RECORDS: Vec<(usize, usize)> = vec![];

/// Lenkt die Zeichenschleife des Spiels zu uns um.
pub unsafe fn install() {
    let f = FUNCTION.at();
    // mov ecx, [Auflösung]: 6 Byte, die mit dem Rücksprung ins Sprungbrett wandern
    if rd::<u16>(f) != 0x0d8b || rd::<usize>(f + 2) != RESOLUTION.at() {
        log!("Zeichenschleife nicht erkannt: grobe Eckpunkte");
        return;
    }
    ORIGINAL = Some(std::mem::transmute::<usize, _>(detour(f, draw as usize)));
}

unsafe extern "C" fn draw(list: usize, whole: u32) {
    let original = ORIGINAL.unwrap();
    let entry = RESOLUTION.rd::<i32>() - 4;
    if !(0..=6).contains(&entry) || !glide::is_open() { return original(list, whole); }

    WORLD.clear();
    PANEL.clear();
    CONTROLS.clear();
    RECORDS.clear();
    let hud_node: usize = HUD_NODE.rd();
    let mut hud = false;
    // bei zwei Spielern sagen die Steuersätze, wessen Hälfte es ist
    let mut right = None;
    let mut r = list;
    while r != 0 {
        let (kind, next) = (rd::<u8>(r + 4), rd::<usize>(r));
        hud |= r == hud_node;
        if kind & 7 != 0 {
            RECORDS.push((r, next));
            if hud { PANEL.push(r); } else { WORLD.push(r); }
        } else if kind != 0 && !hud && CONTROLS.len() < 4 {
            let x: i16 = rd(r + 0x28);
            if kind & 0x10 != 0 { right = Some(x != 0); }
            CONTROLS.push((r, next, x));
        }
        r = next;
    }

    let (gw, gh) = glide::resolution();
    let slot = TABLE.at() + 4 * entry as usize;
    let saved: usize = rd(slot);
    wr(slot, PLAIN.at());
    wide::stretch(&PANEL);
    let results = STATE.rd::<i32>() == RESULTS;
    let half = right.filter(|_| SPLIT.rd::<u8>() != 0 && !results);
    // je Bildteil zuerst alles in Einheiten, dann die Schrift in Spielpixeln
    let mut passes: Vec<(Option<f32>, bool, Vec<usize>)> = vec![];
    let mut part = |side: Option<f32>, all: &[usize]| for text in [false, true] {
        passes.push((side, text, all.iter().copied().filter(|&r| (rd::<u8>(r + 4) & 7 == 6) == text).collect()));
    };
    part(None, &WORLD);
    if results || wide::k() == 1.0 { part(Some(0.0), &PANEL); } else {
        let [left, middle, right] = wide::sides(&PANEL);
        // jede Bildhälfte hat ihre eigene Mitte; an der Trennlinie stoßen beide aneinander
        let [l, m, r] = match half { None => [-1.0, 0.0, 1.0], Some(false) => [-1.0, -0.5, 0.0], Some(true) => [0.0, 0.5, 1.0] };
        for (side, all) in [(m, middle), (l, left), (r, right)] { part(Some(side), &all); }
    }
    for (side, text, p) in &passes {
        let (&Some(&last), &text) = (&p.last(), text) else { continue };
        match side { None => wide::world(), Some(side) => wide::pane(*side) }
        for w in p.windows(2) { wr(w[0], w[1]); }
        wr(last, 0usize);
        // die Steuersätze vor jeden Durchgang, in dessen Einheiten
        let mut first = p[0];
        for &(at, _, x) in CONTROLS.iter().rev() {
            wr(at, first);
            first = at;
            if rd::<u8>(at + 4) & 0x10 != 0 { wr(at + 0x28, if text { x as i32 * gw / 640 } else { x as i32 * 4 } as i16); }
        }
        if text { glide::set_space(gw, gh); } else { glide::set_space(2560, 1920); }
        original(first, whole);
    }
    wr(slot, saved);
    glide::set_space(2560, 1920);
    hud::draw();
    glide::set_space(gw, gh);
    wide::pane(0.0);
    wide::drawn(&PANEL);
    for &(at, next) in &RECORDS { wr(at, next); }
    for &(at, next, x) in &CONTROLS { wr(at, next); wr(at + 0x28, x); }
}
