//! Das Startmenü in unserem Aussehen (settings::MODERN_MENU). Das Spiel führt sein Menü unverändert
//! weiter: wir lesen dessen Zustand, zeichnen ihn neu und geben Mausklicks an der Stelle weiter, an
//! der das Bedienelement im Original liegt. Karte und Waffenbilder sind die des Spiels.

use crate::{canvas::*, cheats, icons, lang::tr, mem::*, native::*, *};

/// Das Menü ist zu sehen; der Spielzustand (0: Menü); das Menü: vier Zeiger auf Gruppen.
static UP: Addr = Addr::new(0x499a9c);
static STATE: Addr = Addr::new(0x511fb8);
static MENU: Addr = Addr::new(0x511e44);
/// Der Stand, wie er auch in save.cfg steht.
static PROGRESS: Addr = Addr::new(0x511e00);

// darin: Karte im Revierkampf, Einsatz und höchster der Verbrecherjagd, Verbrecherjagd?, Gegnerstufe
// je Karte, je Spieler Schwierigkeit und drei Waffennummern
const MISSION: usize = 1;
const HIGHEST: usize = 2;
const CRIME: usize = 3;
const LEVEL: usize = 0xd;
const DIFFICULTY: usize = 0x14;
const WEAPON: usize = 0x16;

// Gruppen: Hauptknöpfe, Spieler 1, Spieler 2 oder Gegner
const MAIN: usize = 0;
const BRIEFING: usize = 10;
const START: usize = 11;

/// Die Karte im Bild des Spiels, ohne ihren Rand.
const MAP: (i32, i32, i32, i32) = (298, 97, 226, 187);
/// Der Ladebalken des Spiels.
const BAR: (i32, i32, i32) = (213, 281, 214);
const MAP_AT: (i32, i32, i32, i32) = (208, 68, 274, 226);

#[derive(Clone, PartialEq)]
struct Model {
    progress: [u8; 0x1c],
    two: bool, enemy: bool, briefing: bool,
    /// Feuerrate und Schaden je Spieler und Platz, 0 bis 1.
    bars: [[[f32; 2]; 3]; 2],
    map: Vec<u32>,
    loading: Option<f32>,
    hot: Option<usize>,
    size: Rect,
}

#[derive(Clone, Copy, PartialEq)]
enum Look { Nav, Tab(bool), Plain, Main, Arrow(bool), Map }
struct Widget { x: i32, y: i32, w: i32, h: i32, look: Look, text: &'static str, to: (i32, i32) }

static mut SHOWN: Option<Model> = None;
/// Alles außer den Bedienelementen, für den Zustand daneben.
static mut BASE: Option<(Model, Canvas)> = None;
static mut MOUSE: (i32, i32) = (-1, -1);
static mut SENT: isize = 0;
/// START ist gedrückt; bis die Mission läuft, zeigt das Spiel nur noch seinen Ladebalken.
static mut STARTING: bool = false;
static mut WEAPONS: Option<Image> = None;

/// Zu zeichnen ist das Startmenü, und es ist das, das wir kennen.
pub unsafe fn on() -> bool {
    if !settings::MODERN_MENU || UP.rd::<u8>() == 0 || STATE.rd::<i32>() != 0 || glide::is_open() { return false; }
    let menu: usize = MENU.rd();
    menu != 0 && count(MAIN) == 12 && count(1) == 8
}

unsafe fn group(k: usize) -> usize {
    rd(MENU.rd::<usize>() + 4 * k)
}
unsafe fn count(k: usize) -> usize {
    let g = group(k);
    if g == 0 { 0 } else { rd(g + 0x10) }
}
unsafe fn item(k: usize, i: usize) -> [i32; 11] {
    rd(rd::<usize>(group(k) + 0xc) + 0x2c * i)
}
/// Eine Stelle, an der das Spiel dieses Element trifft.
unsafe fn spot(k: usize, i: usize) -> (i32, i32) {
    let e = item(k, i);
    // die Mitte: lange Knöpfe, Waffenpfeile, kleine Pfeile neben Schwierigkeit und Stufe
    let (dx, dy) = if k == MAIN { (30, 15) } else if count(k) == 8 && i < 6 { (10, 6) } else { (5, 13) };
    (e[2] + dx, e[3] + dy)
}

unsafe fn read(px: &[u32], size: Rect) -> Model {
    let at = |x: i32, y: i32| px[(y * window::W + x) as usize];
    let rgb = |p: u32| ((p >> 16 & 255) as i32, (p >> 8 & 255) as i32, (p & 255) as i32);
    // der längste Balken in den Zeilen um y
    let share = |x0: i32, y: i32, red: bool| (y - 3..=y + 3).map(|y| (x0..x0 + 55).filter(|&x| {
        let (r, g, _) = rgb(at(x, y));
        if red { r > 100 && r > 2 * g } else { g > 100 && g > 2 * r }
    }).count()).max().unwrap_or(0) as f32 / 55.0;
    let players = count(2);
    let bars = std::array::from_fn(|p| std::array::from_fn(|i| {
        let (x, y) = (252 + 326 * p as i32, 349 + 49 * i as i32);
        [share(x, y, false), share(x, y + 13, true)]
    }));
    let mut map = Vec::with_capacity((MAP.2 * MAP.3) as usize);
    for y in 0..MAP.3 { for x in 0..MAP.2 { map.push(tint(rgb(at(MAP.0 + x, MAP.1 + y)))); } }
    let mut m = Model {
        progress: PROGRESS.rd(), two: players == 8, enemy: players == 2, briefing: item(MAIN, BRIEFING)[6] & 8 == 0,
        bars, map, loading: None, hot: None, size,
    };
    m.hot = hit(&m);
    m
}

/// Wie weit das Spiel beim Laden ist, 0 bis 1.
fn loaded(px: &[u32]) -> f32 {
    let red = |x: &i32| { let p = px[(BAR.1 * window::W + BAR.0 + x) as usize]; p >> 16 & 255 > 180 && p >> 8 & 255 < 90 && p & 255 < 90 };
    (0..BAR.2).take_while(red).count() as f32 / BAR.2 as f32
}

/// Die Karte in unseren Farben: Grün wird unser Grün, Blau ein ruhiges Blau.
fn tint((_, g, b): (i32, i32, i32)) -> u32 {
    let (go, still) = ((g - b / 2).max(0) as f32 / 255.0 * 1.35, b as f32 / 255.0 * 0.8);
    let c = |ground: f32, a: f32, s: f32| (ground + a * go + s * still).min(255.0) as u32;
    0xff000000 | c(6.0, 56.0, 64.0) << 16 | c(14.0, 217.0, 165.0) << 8 | c(19.0, 152.0, 195.0)
}

unsafe fn hit(m: &Model) -> Option<usize> {
    if m.loading.is_some() { return None; }
    let (x, y) = MOUSE;
    widgets(m).iter().position(|w| x >= w.x && x < w.x + w.w && y >= w.y && y < w.y + w.h)
}

unsafe fn widgets(m: &Model) -> Vec<Widget> {
    let mut all = vec![];
    let mut add = |x, y, w, h, look, text, to| all.push(Widget { x, y, w, h, look, text, to });
    let nav = [(tr("Neues Spiel"), 84), (tr("Spiel laden"), 108), (tr("Spiel speichern"), 132), (tr("Netzwerk einrichten"), 166), (tr("Netzwerk beitreten"), 190), (tr("Einstellungen"), 224), (tr("Hilfe"), 248), (tr("Beenden"), 272)];
    for (i, (text, y)) in nav.into_iter().enumerate() { add(24, y, 168, 22, Look::Nav, text, spot(MAIN, i)); }
    let crime = m.progress[CRIME] != 0;
    // ein Klick auf das schon Gewählte ändert nichts
    let (mode, players) = (spot(MAIN, 9), spot(MAIN, 8));
    let to = |on: bool, to| if on { NOWHERE } else { to };
    add(208, 28, 118, 26, Look::Tab(crime), tr("Verbrecherjagd"), to(crime, mode));
    add(326, 28, 118, 26, Look::Tab(!crime), tr("Revierkampf"), to(!crime, mode));
    add(456, 28, 80, 26, Look::Tab(!m.two), tr("1 Spieler"), to(!m.two, players));
    add(536, 28, 80, 26, Look::Tab(m.two), tr("2 Spieler"), to(m.two, players));
    add(MAP_AT.0, MAP_AT.1, MAP_AT.2, MAP_AT.3, Look::Map, "", NOWHERE);
    if m.briefing { add(494, 216, 122, 28, Look::Plain, tr("Ihr Auftrag"), spot(MAIN, BRIEFING)); }
    add(494, 252, 122, 42, Look::Main, "START", spot(MAIN, START));
    if m.enemy {
        add(504, 142, 26, 26, Look::Arrow(false), "", spot(2, 1));
        add(580, 142, 26, 26, Look::Arrow(true), "", spot(2, 0));
    }
    for p in 0..=m.two as usize {
        let k = p + 1;
        let (x, y, w) = if m.two { (24, 342 + 80 * p as i32, 100) } else { (476, 304, 140) };
        add(x, y, 22, 22, Look::Arrow(false), "", spot(k, 7));
        add(x + w - 22, y, 22, 22, Look::Arrow(true), "", spot(k, 6));
        for i in 0..3 {
            let (x, y, w, h) = card(m.two, p, i);
            let (x, y, bw, bh) = if m.two { (x + 62, y + h - 21, 40, 16) } else { (x + 98, y + h - 31, 38, 22) };
            let _ = w;
            add(x, y, bw, bh, Look::Arrow(false), "", spot(k, i));
            add(x + bw + 4, y, bw, bh, Look::Arrow(true), "", spot(k, i + 3));
        }
    }
    all
}

fn card(two: bool, p: usize, i: usize) -> (i32, i32, i32, i32) {
    let i = i as i32;
    if two { (134 + 162 * i, 308 + 80 * p as i32, 158, 72) } else { (24 + 201 * i, 332, 190, 130) }
}

// ---- Maus --------------------------------------------------------------------------------------

/// Hier liegt im Original nichts.
const NOWHERE: (i32, i32) = (639, 0);

/// Eine Mausnachricht des Fensters: merkt sich die Stelle und liefert die, die das Spiel sehen soll.
pub unsafe fn mouse(msg: u32, l: isize) -> isize {
    let p = window::picture();
    MOUSE = window::units(l as i16 as i32 - p.l, (l >> 16) as i16 as i32 - p.t, p.w(), p.h());
    let pack = |(x, y): (i32, i32)| (y << 16 | x) as isize;
    // losgelassen wird dort, wo gedrückt wurde, auch wenn sich das Menü inzwischen geändert hat
    if msg == 0x202 { return SENT; }
    let Some(m) = SHOWN.as_mut() else { return pack(NOWHERE) };
    let hot = hit(m);
    let to = match hot.map(|i| widgets(m).swap_remove(i)) {
        Some(w) if w.look == Look::Map => (MAP.0 + (MOUSE.0 - w.x) * MAP.2 / w.w, MAP.1 + (MOUSE.1 - w.y) * MAP.3 / w.h),
        Some(w) => w.to,
        None => NOWHERE,
    };
    if hot != m.hot { ddraw::redraw(); }
    SENT = pack(to);
    if msg == 0x201 && to == spot(MAIN, START) { STARTING = true; }
    SENT
}

// ---- Zeichnen ----------------------------------------------------------------------------------

/// Der Fensterinhalt ist verloren: beim nächsten Bild auf jeden Fall zeichnen.
pub unsafe fn forget() {
    if let Some(m) = SHOWN.as_mut() { m.size = Rect::default(); }
}

/// Die Mission läuft.
pub unsafe fn started() {
    STARTING = false;
    forget();
}

/// Zeichnet das Menü aus dem 640x480-Bild des Spiels, wenn sich etwas geändert hat. Falsch: das Bild
/// zeigt etwas anderes.
pub unsafe fn draw(screen: H, at: Rect, px: &[u32]) -> bool {
    let m = if on() { read(px, at) } else {
        let part = loaded(px);
        let Some(last) = SHOWN.as_ref().filter(|_| settings::MODERN_MENU && !glide::is_open() && (STARTING || part > 0.02)) else { return false };
        Model { loading: Some(part), hot: None, size: at, ..last.clone() }
    };
    if SHOWN.as_ref() == Some(&m) { return true; }
    let start = seconds();
    let still = Model { hot: None, ..m.clone() };
    if BASE.as_ref().map(|b| &b.0) != Some(&still) {
        let c = base(screen, &m);
        BASE = Some((still, c));
    }
    let c = Canvas::new(screen, at.w(), at.h());
    if let Some((_, b)) = BASE.as_ref() { c.copy(b); }
    for (i, w) in widgets(&m).iter().enumerate() { widget(&c, w, m.hot == Some(i)); }
    if let Some(part) = m.loading {
        c.shape(&c.whole(), 0xc804080c, 0xc804080c);
        c.cut(160, 190, 320, 92, 14, PANEL, BACK, LINE);
        c.corners(154, 184, 332, 104, 12, ACTIVE);
        c.title(tr("EINSATZ WIRD GELADEN"), 180, 202, 280, 34, WHITE, Left, 17);
        c.meter(180, 248, 280, 12, 40, part, ACTIVE);
    }
    c.show(screen, at.l, at.t);
    if testing::ACTIVE { log!("Startmenü gezeichnet in {:.0} ms", (seconds() - start) * 1000.0); }
    SHOWN = Some(m);
    true
}

unsafe fn base(screen: H, m: &Model) -> Canvas {
    let c = Canvas::new(screen, m.size.w(), m.size.h());
    c.backdrop();
    c.title("PRECINCT", 24, 20, 174, 30, WHITE, Left, 26);
    for i in 0..3 {
        let x = 25.0 + i as f32 * 6.0;
        c.shape(&[(x + 4.0, 53.0), (x + 7.0, 53.0), (x + 3.0, 62.0), (x, 62.0)], ACTIVE, ACTIVE);
    }
    c.label("REDUX", 48, 49, 140, 18, ACTIVE, Left, 12);
    // Trennstriche der Navigation
    for y in [160.0, 218.0] { c.line(24.0, y, 168.0, 0.7, LINE); }
    map(&c, m);
    for p in 0..=m.two as usize { player(&c, m, p); }
    c
}

fn widget(c: &Canvas, w: &Widget, hot: bool) {
    let &Widget { x, y, w: width, h, look, text, .. } = w;
    match look {
        Look::Nav => {
            if hot {
                let (l, t, r, b) = (x as f32, y as f32, (x + width) as f32, (y + h) as f32);
                c.shape(&[(l, t), (r, t), (r - 8.0, b), (l, b)], alpha(ACTIVE, 48), alpha(ACTIVE, 22));
                c.line(l, t, 2.5, b - t, ACTIVE);
                c.chevron(r - 16.0, t + h as f32 / 2.0, 3.5, true, ACTIVE);
            }
            c.label(text, x + if hot { 13 } else { 8 }, y, width - 14, h, if hot { WHITE } else { GREY }, Left, 11);
        }
        Look::Tab(on) => {
            let (l, t, w, b) = (x as f32, y as f32, width as f32, (y + h) as f32);
            if on { c.shape(&[(l, t), (l + w, t), (l + w, b), (l, b)], alpha(ACTIVE, 0), alpha(ACTIVE, 56)); }
            let color = if on { ACTIVE } else if hot { GREY } else { LINE };
            c.line(l + 1.0, b - if on { 2.0 } else { 0.8 }, w - 2.0, if on { 2.0 } else { 0.8 }, color);
            c.label(text, x, y, width, h, if on || hot { WHITE } else { GREY }, Center, 10);
        }
        Look::Plain => c.pill(&overlay::button(x, y, width, h, text), hot, 13),
        Look::Main => {
            let (top, bottom) = if hot { (0xff7bf5c4, 0xff38d998) } else { (0xff45dfa1, 0xff27b57b) };
            c.cut(x, y, width, h, 11, top, bottom, 0);
            c.title(text, x, y, width - 26, h, DARK, Center, 20);
            for i in 0..2 { c.chevron((x + width) as f32 - 29.0 + i as f32 * 8.0, y as f32 + h as f32 / 2.0, 6.0, true, DARK); }
        }
        Look::Arrow(right) => {
            let fill = if hot { ACTIVE } else { alpha(RAISED, 150) };
            c.cut(x, y, width, h, 5, fill, fill, if hot { 0 } else { LINE });
            c.chevron(x as f32 + width as f32 / 2.0, y as f32 + h as f32 / 2.0, h as f32 * 0.2, right, if hot { DARK } else { ACTIVE });
        }
        Look::Map => c.corners(x - 3, y - 3, width + 6, h + 6, if hot { 22 } else { 12 }, ACTIVE),
    }
}

/// Karte, daneben Einsatz oder Gegner.
fn map(c: &Canvas, m: &Model) {
    let (x, y, w, h) = MAP_AT;
    c.image(&Image::new(m.map.clone(), MAP.2), x, y, w, h, (0.0, 0.0, MAP.2 as f32, MAP.3 as f32));
    // Bildzeilen und Teilstriche am Rand
    for i in 0..h / 3 { c.line(x as f32, (y + 3 * i) as f32, w as f32, 1.0, 0x20000000); }
    c.cut(x, y, w, h, 0, 0, 0, LINE);
    for i in 1..w / 10 { c.line((x + 10 * i) as f32, (y + h) as f32 - if i % 5 == 0 { 6.0 } else { 3.0 }, 0.6, if i % 5 == 0 { 6.0 } else { 3.0 }, alpha(ACTIVE, 130)); }
    for i in 1..h / 10 { c.line(x as f32, (y + 10 * i) as f32, if i % 5 == 0 { 6.0 } else { 3.0 }, 0.6, alpha(ACTIVE, 130)); }
    c.cut(494, 68, 122, if m.briefing { 140 } else { 176 }, 12, alpha(RAISED, 200), alpha(PANEL, 230), LINE);
    if m.progress[CRIME] != 0 {
        let (now, done) = (m.progress[MISSION] as i32, m.progress[HIGHEST] as i32);
        c.label(tr("Einsatz"), 508, 78, 100, 16, ACTIVE, Left, 9);
        c.title(&format!("{:02}", now + 1), 507, 92, 60, 48, WHITE, Left, 42);
        c.title("/ 08", 562, 112, 48, 22, GREY, Left, 15);
        for i in 0..8 {
            let x = 508.0 + i as f32 * 12.0;
            let color = if i < done { ACTIVE } else if i == now { WHITE } else { LINE };
            c.shape(&[(x + 4.0, 150.0), (x + 13.0, 150.0), (x + 9.0, 161.0), (x, 161.0)], color, color);
            if i == now { c.line(x, 164.0, 9.0, 1.5, WHITE); }
        }
        c.text(&format!("{} {}", done.min(8), tr("geschafft")), 508, 174, 100, 18, GREY, Left, 11);
    } else {
        c.label(tr("Gegner"), 508, 78, 100, 16, ACTIVE, Left, 9);
        c.title(if m.enemy { "Sky Captain" } else { tr("Spieler 2") }, 508, 94, 104, 28, WHITE, Left, 16);
        if m.enemy {
            let map = m.progress[0].min(5) as usize;
            c.title(&format!("{}", m.progress[LEVEL + map] as i32 + 1), 530, 140, 50, 30, WHITE, Center, 20);
            c.text(tr("Stufe"), 504, 170, 102, 16, GREY, Center, 11);
        }
    }
}

const SLOTS: [&str; 3] = ["Leichte Waffe", "Schwere Waffe", "Spezialwaffe"];

fn player(c: &Canvas, m: &Model, p: usize) {
    let name = [tr("Spieler 1"), tr("Spieler 2")][p];
    let level = match m.progress[DIFFICULTY + p] { 0 => tr("Profi"), 1 => "Normal", _ => tr("Leicht") };
    if m.two {
        let y = 308 + 80 * p as i32;
        c.label(name, 24, y + 6, 104, 24, WHITE, Left, 13);
        c.text(level, 46, y + 34, 56, 22, WHITE, Center, 12);
    } else {
        c.label(tr("Ausrüstung"), 24, 304, 200, 22, WHITE, Left, 14);
        c.label(tr("Schwierigkeit"), 330, 304, 136, 22, GREY, Right, 10);
        c.text(level, 498, 304, 96, 22, WHITE, Center, 13);
    }
    for i in 0..3 {
        let (x, y, w, h) = card(m.two, p, i);
        let id = m.progress[WEAPON + 2 * i + p];
        let weapon = cheats::WEAPONS[i].iter().find(|w| w.0 == id).map_or(tr("Unbekannt"), |w| tr(w.1));
        let [rate, damage] = m.bars[p][i];
        c.cut(x, y, w, h, 12, alpha(RAISED, 200), alpha(PANEL, 230), LINE);
        c.line((x + 12) as f32, y as f32, 26.0, 1.6, ACTIVE);
        if m.two {
            picture(c, id, x + 5, y + 14, 52, 50);
            c.text(weapon, x + 62, y + 5, w - 66, 16, WHITE, Left, 11);
            c.meter(x + 62, y + 26, w - 74, 6, 14, rate, ACTIVE);
            c.meter(x + 62, y + 36, w - 74, 6, 14, damage, WARM);
        } else {
            c.label(tr(SLOTS[i]), x + 12, y + 8, w - 20, 14, ACTIVE, Left, 8);
            c.title(weapon, x + 12, y + 21, w - 20, 20, WHITE, Left, 14);
            c.corners(x + 8, y + 46, 82, 76, 8, alpha(ACTIVE, 90));
            picture(c, id, x + 10, y + 47, 78, 74);
            c.text(tr("Feuerrate"), x + 98, y + 43, 80, 13, GREY, Left, 10);
            c.meter(x + 98, y + 57, 80, 7, 16, rate, ACTIVE);
            c.text(tr("Schaden"), x + 98, y + 67, 80, 13, GREY, Left, 10);
            c.meter(x + 98, y + 81, 80, 7, 16, damage, WARM);
        }
    }
}

fn picture(c: &Canvas, id: u8, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let all = (*(&raw mut WEAPONS)).get_or_insert_with(|| {
            // Rot und Blau tauschen
            let px = icons::page().into_iter().map(|p| p & 0xff00ff00 | p >> 16 & 255 | (p & 255) << 16).collect();
            Image::new(px, 256)
        });
        if let Some((u, v)) = icons::find(id) { c.image(all, x, y, w, h, (u, v, 45.0, 45.0)); }
    }
}
