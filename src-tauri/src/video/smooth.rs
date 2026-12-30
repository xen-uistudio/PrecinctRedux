//! Flüssige Bewegung. Das Spiel rechnet alle 8 Takte (1/300 s) einen Schritt, 37,5 je Sekunde, und
//! viele seiner Rechnungen gehen mit kürzeren Schritten schief. Deshalb bleiben die Schritte, und
//! während es auf den nächsten wartet, zeichnen wir weitere Bilder: Figuren und Kamera stehen dabei
//! zwischen ihren Plätzen aus den letzten Schritten. Auch das Bild des Schritts selbst entsteht so,
//! alles ist gut einen Schritt später zu sehen. Verfahren nach src/platform/fps.rs von
//! future_rust_cop (MIT). Nur mit einem Spieler.

use crate::{glide, mem::*, native::*, settings, zoom};
use std::{collections::HashMap, fs::File, hash::{BuildHasherDefault, Hasher}, io::Write};

const STEP: i32 = 8;
const KEEP: usize = 4;
const MATRIX: usize = 0x2c;
const CAMERA_WORDS: usize = 0x88 / 4;
const YAW: usize = 0x20 / 4;
const MOST: usize = 1200;
/// So viele Takte hinter dem neuesten Schritt zeigen die Bilder: ein Schritt und etwas Luft.
const LAG: f64 = STEP as f64 + 1.5;

macro_rules! addresses { ($($name:ident = $us:literal),* $(,)?) => { $(static $name: Addr = Addr::new($us);)* }; }
addresses! {
    LAST = 0x511e4c, TIME = 0x511ee4, STATE = 0x511fb8, VIEWS = 0x511f50, NET = 0x511fa0,
    PLAYER = 0x511fd0, CAMERA_AT = 0x511f48, COUNT = 0x50e420, ACTORS = 0x50e428, ROBOT = 0x446800,
    LIST_START = 0x499b0c, LIST_END = 0x511dc0, HUD_OWNER = 0x511c08,
    PER_COUNT = 0x49fe70, BEGIN = 0x49fe50, SCALE1 = 0x484618, SCALE2 = 0x484620,
    CLOCK = 0x4130c0, START = 0x426eb0, LOGIC = 0x44fd20, END = 0x4114c0,
    VISIBLE = 0x452880, WORLD = 0x453260, FADE = 0x4075b0, HUD = 0x434c90, SHOW = 0x4153a0,
}

/// Was ein Bild verändert und der nächste Schritt so vorfinden muss: Zufallszahlen, Sichtbereich, Blenden.
static UNTOUCHED: [(Addr, usize); 9] = [
    (Addr::new(0x50e370), 4), (Addr::new(0x4a2b08), 80), (Addr::new(0x50e36c), 4), (Addr::new(0x4a2ab8), 80), (Addr::new(0x4a39b8), 16), (Addr::new(0x4a3b00), 4),
    (Addr::new(0x511f6c), 4), (Addr::new(0x499730), 4), (Addr::new(0x511f48), 4),
];

/// Adressen streuen von selbst gut genug.
#[derive(Default)]
struct Mix(u64);
impl Hasher for Mix {
    fn finish(&self) -> u64 { self.0 }
    fn write(&mut self, _: &[u8]) { unreachable!() }
    fn write_usize(&mut self, v: usize) { self.0 = (v as u64).wrapping_mul(0x9e3779b97f4a7c15).rotate_left(26); }
}

type Place = [i32; 12];

/// Die Plätze aller Figuren (Drehmatrix und Ort, 12 Zahlen) und der Kamera zu einem Zeitpunkt.
struct Places {
    time: f64,
    all: Vec<(usize, Place)>,
    camera: [i32; CAMERA_WORDS],
    camera_is: usize,
    index: HashMap<usize, usize, BuildHasherDefault<Mix>>,
}

impl Places {
    fn new() -> Self {
        Places { time: 0.0, all: Vec::with_capacity(MOST), camera: [0; CAMERA_WORDS], camera_is: 0, index: HashMap::default() }
    }

    unsafe fn add(&mut self, at: usize) {
        if self.all.len() == MOST || self.index.contains_key(&at) { return; }
        self.index.insert(at, self.all.len());
        self.all.push((at, rd(at)));
    }

    unsafe fn read(&mut self) {
        self.all.clear();
        self.index.clear();
        for i in 0..COUNT.rd::<i32>().clamp(0, 1024) as usize {
            let a: usize = rd(ACTORS.at() + 4 * i);
            self.add(a + MATRIX);
            if rd::<usize>(a + 4) != ROBOT.at() { continue; }
            // die Seitenwaffen und Lichter des Roboters sind eigene Modelle
            let d: usize = rd(a + 0xac);
            for o in [0x17c, 0x1c8, 0x214] { self.add(d + o); }
        }
        self.camera_is = CAMERA_AT.rd();
        self.camera = rd(self.camera_is);
    }

    fn of(&self, at: usize) -> Option<&Place> {
        self.index.get(&at).map(|&i| &self.all[i].1)
    }
}

/// Alles, was zwischen den Bildern erhalten bleibt.
struct State {
    history: Vec<Places>,
    spare: Vec<Places>,
    real: Places,
    shown: Places,
    list: Vec<u8>,
    trace: Option<File>,
}
static mut S: Option<State> = None;

static mut INSTALLED: bool = false;
static mut IS_MOVED: bool = false;
static mut BETWEEN: bool = false;
static mut BEHIND: Option<f64> = None;
static mut NEXT: f64 = 0.0;
static mut COST: f64 = 0.0;
static mut DRAWN: i32 = 0;
static mut UNPAUSED: i32 = 0;
static mut PERIOD: f64 = 5.0;

/// Für den Test: gezeichnete Zwischenbilder und zu späte Schritte.
pub static mut PICTURES: i32 = 0;
pub static mut LATE: i32 = 0;

unsafe fn active() -> bool {
    INSTALLED && settings::SMOOTH && glide::is_open() && STATE.rd::<i32>() == 4 && VIEWS.rd::<i32>() == 1 && NET.rd::<i32>() < 0
}

pub unsafe fn install() {
    let calls = [(0x406a51, 0x4130c0, clock as usize), (0x4074cc, 0x426eb0, start as usize), (0x4074e9, 0x44fd20, logic as usize), (0x40752e, 0x4114c0, end as usize)];
    if let Err(at) = redirect(&calls) {
        log!("Bildablauf bei 0x{at:x} nicht erkannt: keine Zwischenbilder");
        return;
    }
    let trace = env("FC_TRACE").filter(|t| t != "1").and_then(|t| File::create(t).ok());
    S = Some(State { history: vec![], spare: (0..KEEP).map(|_| Places::new()).collect(), real: Places::new(), shown: Places::new(), list: vec![], trace });
    INSTALLED = true;
    timeBeginPeriod(1);
}

/// Glide hat sein Fenster geöffnet: die Bildrate des Bildschirms begrenzt die Bilder.
pub unsafe fn opened(dc: H) {
    let hz = match GetDeviceCaps(dc, 116 /* VREFRESH */) { hz if hz < 30 => 60, hz => hz };
    PERIOD = 300.0 / hz as f64;
    log!("Bildschirm: {hz} Hz");
}

/// Die Uhr des Spiels in Takten, mit Nachkommastellen.
unsafe fn now() -> f64 {
    (ticks() as f64 * PER_COUNT.rd::<f64>() - BEGIN.rd::<f64>()) * SCALE1.rd::<f64>() * SCALE2.rd::<f64>()
}

// ---- Plätze ------------------------------------------------------------------------------------

fn near(a: &[i32], b: &[i32], most: i64) -> bool {
    a.iter().zip(b).all(|(a, b)| (*b as i64 - *a as i64).abs() <= most)
}

fn mix(a: i32, b: i32, f: f64) -> i32 {
    a.wrapping_add(((b as f64 - a as f64) * f).round_ties_even() as i32)
}

unsafe fn shift(real: &Places, from: &Places, to: &Places, f: f64) {
    for &(at, _) in &real.all {
        // nur was es jetzt noch gibt: der Speicher verschwundener Figuren kann längst anderem gehören
        let (Some(a), Some(b)) = (from.of(at), to.of(at)) else { continue };
        // was zu weit gesprungen ist, steht gleich am neuen Platz
        let mut v = *b;
        for (part, most) in [(0..9, 0x8000), (9..12, 0x10000)] {
            if near(&a[part.clone()], &b[part.clone()], most) { for i in part { v[i] = mix(a[i], b[i], f); } }
        }
        wr(at, v);
    }
    if from.camera_is != to.camera_is || to.camera_is != real.camera_is || !near(&from.camera[..3], &to.camera[..3], 0x10000) { return; }
    let c: [i32; CAMERA_WORDS] = std::array::from_fn(|i| {
        let (a, b) = (from.camera[i], to.camera[i]);
        match i {
            YAW => a + ((((b.wrapping_sub(a) + 0x800) & 0xfff) - 0x800) as f64 * f).round_ties_even() as i32,
            7 | 9 => b,
            _ => mix(a, b, f),
        }
    });
    wr(to.camera_is, c);
}

/// Stellt die echten Plätze wieder her. Was das Spiel inzwischen selbst versetzt hat
/// (Teleporter), bleibt dort.
unsafe fn put_back(s: &State) {
    for (&(at, real), (_, shown)) in s.real.all.iter().zip(&s.shown.all) {
        if rd::<Place>(at) == *shown { wr(at, real); }
    }
    if rd::<[i32; CAMERA_WORDS]>(s.real.camera_is) == s.shown.camera { wr(s.real.camera_is, s.real.camera); }
}

// ---- Der Bildablauf ----------------------------------------------------------------------------

/// Beginn des Zeichnens, im Schritt des Spiels und in jedem Zwischenbild.
unsafe extern "C" fn start() {
    place();
    trace();
    zoom::apply();
    func!(START.at(), fn())();
}

/// Im Test je Bild: Zeit in ms, Zwischenbild, Spielzeit, gezeigter Ort der Kamera.
unsafe fn trace() {
    if let Some(f) = S.as_mut().and_then(|s| s.trace.as_mut()) {
        let c: [i32; CAMERA_WORDS] = rd(CAMERA_AT.rd());
        let _ = writeln!(f, "{:.2};{};{};{};{};{}", seconds() * 1000.0, BETWEEN as i32, TIME.rd::<i32>(), c[0], c[2], c[YAW]);
    }
}

unsafe fn place() {
    IS_MOVED = false;
    let Some(s) = S.as_mut() else { return };
    if !active() {
        s.spare.append(&mut s.history);
        return;
    }
    let now = now();
    if !BETWEEN {
        DRAWN = LAST.rd::<i32>() + 1;
        NEXT = now + PERIOD * 0.8;
        let time = TIME.rd::<i32>() as f64;
        // die Uhr hat neu begonnen (Mission, Pause): von vorn
        if s.history.last().is_some_and(|l| time < l.time || time > l.time + (4 * STEP) as f64) { s.spare.append(&mut s.history); }
        if s.history.is_empty() { BEHIND = None; }
        if s.history.last().is_none_or(|l| time >= l.time + STEP as f64) {
            let mut p = if s.history.len() == KEEP { s.history.remove(0) } else { s.spare.pop().unwrap_or_else(Places::new) };
            p.read();
            p.time = time;
            s.history.push(p);
            let b = now - time;
            BEHIND = Some(BEHIND.map_or(b, |was| was + 0.1 * (b - was)));
        }
    }
    let Some(behind) = BEHIND else { return };
    let shown = now - behind - LAG;
    let Some(k) = s.history.iter().position(|p| p.time > shown) else { return };
    s.real.read();
    let b = &s.history[k];
    if k == 0 { shift(&s.real, b, b, 0.0); } else {
        let a = &s.history[k - 1];
        shift(&s.real, a, b, ((shown - a.time) / (b.time - a.time)).clamp(0.0, 1.0));
    }
    s.shown.read();
    IS_MOVED = true;
}

/// Ein Teil der Spiellogik mitten im Zeichnen: braucht die echten Plätze.
unsafe extern "C" fn logic() {
    let original = func!(LOGIC.at(), fn());
    UNPAUSED = LAST.rd::<i32>() + 1;
    zoom::undo();
    let s = S.as_mut().unwrap();
    if !IS_MOVED {
        original();
        zoom::apply();
        return;
    }
    put_back(s);
    original();
    for ((at, real), (_, shown)) in s.real.all.iter_mut().zip(&mut s.shown.all) {
        let v: Place = rd(*at);
        if v == *real { wr(*at, *shown); } else { (*real, *shown) = (v, v); }
    }
    let c: [i32; CAMERA_WORDS] = rd(s.real.camera_is);
    if c == s.real.camera { wr(s.real.camera_is, s.shown.camera); } else { (s.real.camera, s.shown.camera) = (c, c); }
    zoom::apply();
}

unsafe extern "C" fn end(view: i32) {
    func!(END.at(), fn(i32))(view);
    zoom::undo();
    if IS_MOVED { put_back(S.as_ref().unwrap()); }
    IS_MOVED = false;
}

/// Ein Zwischenbild: derselbe Ablauf wie im Schritt, ohne dessen Logik.
unsafe fn picture() {
    let mut kept = [[0u8; 80]; UNTOUCHED.len()];
    for ((a, n), k) in UNTOUCHED.iter().zip(&mut kept) { k[..*n].copy_from_slice(slice(a.at(), *n)); }
    // die Zeichenliste enthält schon, was das Spiel für den nächsten Schritt vorbereitet hat
    let (list, end_of): (usize, usize) = (LIST_START.rd(), LIST_END.rd());
    let size = end_of.saturating_sub(list);
    let mut copy = std::mem::take(&mut S.as_mut().unwrap().list);
    copy.clear();
    copy.extend_from_slice(slice(list, size));

    let (player, owner): (usize, usize) = (PLAYER.rd(), HUD_OWNER.rd());
    let mut record = [0u32; 64];
    let record = record.as_mut_ptr() as usize;
    BETWEEN = true;
    start();
    func!(VISIBLE.at(), fn(i32, usize, usize))(0, player, record);
    func!(WORLD.at(), fn(i32, usize, usize))(0, player, record);
    func!(FADE.at(), fn(i32, i32))(0, 1);
    if owner == 0 || rd::<u8>(owner + 0x11f) == 0 { func!(HUD.at(), fn(usize))(player); }
    end(0);
    BETWEEN = false;
    func!(SHOW.at(), fn())();

    slice(list, size).copy_from_slice(&copy);
    S.as_mut().unwrap().list = copy;
    LIST_END.wr(end_of);
    for ((a, n), k) in UNTOUCHED.iter().zip(&kept) { slice(a.at(), *n).copy_from_slice(&k[..*n]); }
    PICTURES += 1;
}

/// Hier wartet das Spiel in einer Schleife, bis 8 Takte vergangen sind.
unsafe extern "C" fn clock() -> i32 {
    let clock = func!(CLOCK.at(), fn() -> i32)();
    let last: i32 = LAST.rd();
    let passed = clock.wrapping_sub(last);
    if !active() || passed < 0 { return clock; }
    // Ein durch ein Bild verspäteter Schritt beginnt zu seiner Sollzeit: das Spiel bewegt alles je
    // Schritt gleich weit. Der nächste kommt dafür früher. Längere Hänger überlässt das dem Spiel.
    if passed >= STEP {
        if passed > STEP { LATE += 1; }
        return if passed < 2 * STEP { last + STEP } else { clock };
    }
    let t = now();
    let due = (last + STEP) as f64;
    // Reicht die Zeit nicht (langsame Grafik), entfällt das Bild, damit das Spiel nicht langsamer läuft
    if DRAWN == last + 1 && UNPAUSED == last + 1 && t >= NEXT && t + COST < due + STEP as f64 - 2.0 {
        picture();
        let after = now();
        COST += 0.2 * (after - t - COST);
        NEXT = t + PERIOD * 0.8;
    } else {
        COST *= 0.999;
        if due.min(NEXT.max(t)) - t > 0.6 { std::thread::sleep(std::time::Duration::from_millis(1)); } // 2 ms
    }
    clock
}
