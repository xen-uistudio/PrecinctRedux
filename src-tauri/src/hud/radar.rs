//! Das Radar des modernen HUD. Was es zeigt und wo, rechnen wir wie das Spiel (0x44a5b0, 0x43bfb0);
//! nur das Aussehen ist neu. Die große Karte zeichnet weiter das Spiel.

use crate::{glide::{self, Fill}, hud, mem::*, wide};

// in den Einheiten der Anzeige: 2560x1920
const CENTER: f32 = 240.0;
const R: f32 = 214.0;
/// So weit sieht das Radar des Spiels.
const RANGE: f32 = 0x25555 as f32;

static VIEW: Addr = Addr::new(0x4a2c38);
static FREE: Addr = Addr::new(0x511dc0);
static ACTORS: Addr = Addr::new(0x50e420);
static COLORS: Addr = Addr::new(0x50e380);
static PLAYERS: Addr = Addr::new(0x511fd0);
static VIEWS: Addr = Addr::new(0x511f50);
static RULES: Addr = Addr::new(0x511f80);
static DISC: Addr = Addr::new(0x44a5b0);
static MARKS: Addr = Addr::new(0x43bfb0);

#[derive(Clone, Copy, PartialEq)]
enum Kind { Dot, Triangle, Diamond, Edge }
#[derive(Clone, Copy)]
struct Mark { x: f32, y: f32, color: u32, kind: Kind, blink: bool }
struct Side { wanted: bool, north: (f32, f32), own: u32, marks: Vec<Mark> }
static mut SIDES: [Side; 2] = [const { Side { wanted: false, north: (0.0, 0.0), own: 0, marks: vec![] } }; 2];

pub unsafe fn install() {
    let (disc_at, marks_at) = (DISC.at(), MARKS.at());
    // die Adressen der Daten müssen die sein, die der Code benutzt
    let uses = [(disc_at + 0x19, &VIEW), (disc_at + 0x80, &FREE), (marks_at + 0x50, &ACTORS), (marks_at + 0x8a, &COLORS)];
    if uses.iter().any(|(at, a)| rd::<usize>(*at) != a.at()) {
        log!("Radar: Daten nicht erkannt: wie im Original");
        return;
    }
    if let Err(at) = redirect(&[(0x434d67, 0x44a5b0, disc as usize), (0x434d70, 0x43bfb0, take_marks as usize)]) {
        log!("Radar bei 0x{at:x} nicht erkannt: wie im Original");
    }
}

/// Unseres, solange nicht die große Karte offen ist.
unsafe fn ours(actor: usize) -> bool {
    hud::on() && rd::<u8>(rd::<usize>(actor + 0xac) + 0x310) == 0
}

/// Die Scheibe. Das Spiel merkt sich dabei Lage und Drehung; was es zeichnet, verwerfen wir.
unsafe extern "C" fn disc(actor: usize, position: usize, rotation: usize) {
    let free: usize = FREE.rd();
    func!(DISC.at(), fn(usize, usize, usize))(actor, position, rotation);
    if ours(actor) { FREE.wr(free); }
}

unsafe extern "C" fn take_marks(actor: usize) {
    if !ours(actor) { return func!(MARKS.at(), fn(usize))(actor); }
    let s = &mut SIDES[hud::is_right(actor) as usize];
    s.wanted = true;
    s.marks.clear();
    s.own = 0xffffff;
    s.north = turn(-1.0, 0.0);

    for i in 0..ACTORS.rd::<i32>().clamp(0, 1024) as usize {
        let a: usize = rd(ACTORS.at() + 8 + 4 * i);
        let look: u8 = rd(a + 0x23);
        if rd::<i32>(a + 8) <= 0 || look == 0 { continue; }
        if a == actor { s.own = color(look); } else if rd::<u8>(a + 0x24) & 0x30 == 0 { s.add(rd(a + 0x50), rd(a + 0x58), look); }
    }

    // der andere Spieler, wenn beide zusammen spielen
    if VIEWS.rd::<i32>() > 1 && rd::<i32>(RULES.rd::<usize>() + 0x5c) == 0 {
        let [one, two]: [usize; 2] = PLAYERS.rd();
        let other = if actor == one { two } else { one };
        if other != 0 { s.edge(actor, rd(other + 0x50), rd(other + 0x58), match rd(other + 0x23) { 0 => 0x5a8cff, look => color(look) }); }
    }

    // Ziele der Mission: je drei Bits für Randpfeil, große Karte und Radar
    let goals: usize = rd(rd::<usize>(actor + 0xac) + 0x300);
    if goals == 0 { return; }
    let bits: u32 = rd(goals + 0xa4);
    for i in 0..8 {
        let [z, x] = rd::<[i16; 2]>(goals + 0xb0 + 4 * i).map(|v| (v as i32) << 9);
        let look: u8 = rd(goals + 0xa8 + i);
        if bits >> (3 * i) & 1 != 0 { s.edge(actor, x, z, color(look)); }
        if bits >> (3 * i) & 4 != 0 { s.add(x, z, look); }
    }
}

/// Eine Richtung der Welt in die des Radars, oben ist vorne.
unsafe fn turn(dx: f32, dz: f32) -> (f32, f32) {
    // Ablage des Spiels: z, x, dann zwei Werte der Drehung (16.16)
    let [_, _, c, s] = VIEW.rd::<[i32; 4]>().map(|v| v as f32 / 65536.0);
    (dz * c - dx * s, dz * s + dx * c)
}

impl Side {
    unsafe fn add(&mut self, x: i32, z: i32, look: u8) {
        let [z0, x0]: [i32; 2] = VIEW.rd();
        let (x, y) = turn(x.wrapping_sub(x0) as f32 / RANGE, z.wrapping_sub(z0) as f32 / RANGE);
        let kind = match look >> 5 { 0 => Kind::Dot, 1 => Kind::Triangle, _ => Kind::Diamond };
        if x * x + y * y <= 1.0 { self.marks.push(Mark { x, y, color: color(look), kind, blink: look & 0x1f >= 0x17 }); }
    }

    unsafe fn edge(&mut self, actor: usize, x: i32, z: i32, color: u32) {
        let (dx, dz) = (x.wrapping_sub(rd(actor + 0x50)), z.wrapping_sub(rd(actor + 0x58)));
        if dx.saturating_abs() <= 0x2000 && dz.saturating_abs() <= 0x2000 { return; }
        let (x, y) = turn(dx as f32, dz as f32);
        let l = x.hypot(y);
        if l > 0.0 { self.marks.push(Mark { x: x / l, y: y / l, color, kind: Kind::Edge, blink: true }); }
    }
}

/// Farbe aus der Tabelle des Spiels (Rot, Grün, Blau ab dem zweiten Byte), auf volle Helligkeit gebracht.
unsafe fn color(look: u8) -> u32 {
    let c: [u8; 4] = rd(COLORS.at() + 4 * (look & 0x1f) as usize);
    let most = c[1].max(c[2]).max(c[3]).max(1) as f32;
    c[1..].iter().fold(0, |o, &v| o << 8 | (70.0 + v as f32 / most * 185.0) as u32)
}

// ---- Zeichnen ----------------------------------------------------------------------------------

pub unsafe fn draw() {
    for (i, s) in SIDES.iter_mut().enumerate() {
        if !std::mem::take(&mut s.wanted) { continue; }
        wide::pane(if i == 0 { -1.0 } else { 1.0 });
        Pen { cx: if i == 0 { CENTER } else { 2560.0 - CENTER } }.all(s);
    }
}

struct Pen { cx: f32 }

/// Sinus und Kosinus eines Winkels in Grad.
fn sin_cos(a: f32) -> (f32, f32) {
    a.to_radians().sin_cos()
}

unsafe fn plain(p: [(f32, f32); 4], color: u32, alpha: u8) {
    glide::quad(p, (color, alpha), (color, alpha), Fill::Plain);
}

impl Pen {
    unsafe fn all(&self, s: &Side) {
        const LINE: u32 = 0x38d998;
        self.ring(0.0, R, (0x16323a, 165), (0x060c12, 185), 0, 360);
        // Blickfeld: der Sektor, den auch das Radar des Spiels hervorhebt
        self.ring(46.0, R, (LINE, 8), (LINE, 78), -45, 45);
        for a in [-45.0, 45.0] { self.spoke(a, 46.0, R, LINE, 110); }
        for r in [R / 3.0, R * 2.0 / 3.0] { self.ring(r - 1.0, r + 1.0, (0xffffff, 38), (0xffffff, 38), 0, 360); }
        self.ring(R, R + 10.0, (0, 130), (0, 130), 0, 360);
        self.ring(R, R + 4.0, (LINE, 220), (LINE, 220), 0, 360);

        // Teilung am Rand, dreht sich mit der Welt
        let (nx, ny) = s.north;
        let north = nx.atan2(-ny).to_degrees();
        for a in (30..360).step_by(30) {
            let (long, alpha) = if a % 90 == 0 { (20.0, 190) } else { (11.0, 110) };
            self.spoke(north + a as f32, R - long, R, 0xffffff, alpha);
        }
        hud::letter('N', self.cx + nx * (R - 24.0), CENTER + ny * (R - 24.0), 30.0, 53.0, 0xffffff);

        for m in s.marks.iter().filter(|m| m.kind != Kind::Edge) { self.show(m); }
        // man selbst, immer in der Mitte
        arrow(self.cx, CENTER, 0.0, -1.0, 25.0, 0, 170);
        arrow(self.cx, CENTER, 0.0, -1.0, 19.0, s.own, 255);
        for m in s.marks.iter().filter(|m| m.kind == Kind::Edge) { self.show(m); }
    }

    unsafe fn show(&self, m: &Mark) {
        let (x, y) = (self.cx + m.x * R, CENTER + m.y * R);
        let alpha = if m.blink { (130.0 + 125.0 * hud::wave(1.6)) as u8 } else { 255 };
        match m.kind {
            Kind::Dot => {
                dot(x, y, 15.0, m.color, 70);
                dot(x, y, 10.5, 0, 200);
                dot(x, y, 7.5, m.color, alpha);
            }
            Kind::Triangle => {
                arrow(x, y, 0.0, -1.0, 21.0, 0, 190);
                arrow(x, y, 0.0, -1.0, 15.0, m.color, alpha);
            }
            Kind::Diamond => {
                for (r, c, a) in [(21.0, 0, 190), (15.0, m.color, alpha)] { plain([(x, y - r), (x + r, y), (x, y + r), (x - r, y)], c, a); }
            }
            Kind::Edge => {
                let (x, y) = (self.cx + m.x * (R + 2.0), CENTER + m.y * (R + 2.0));
                arrow(x, y, m.x, m.y, 29.0, 0, 200);
                arrow(x, y, m.x, m.y, 22.0, m.color, alpha);
            }
        }
    }

    /// Ring oder Ausschnitt davon, von innen nach außen verlaufend; 0 Grad ist oben.
    unsafe fn ring(&self, r0: f32, r1: f32, inner: (u32, u8), outer: (u32, u8), from: i32, to: i32) {
        for a in (from..to).step_by(5) {
            let ((s0, c0), (s1, c1)) = (sin_cos(a as f32), sin_cos(a as f32 + 5.0));
            let at = |s: f32, c: f32, r: f32| (self.cx + s * r, CENTER - c * r);
            glide::quad([at(s0, c0, r0), at(s1, c1, r0), at(s1, c1, r1), at(s0, c0, r1)], inner, outer, Fill::Plain);
        }
    }

    unsafe fn spoke(&self, angle: f32, r0: f32, r1: f32, color: u32, alpha: u8) {
        let (s, c) = sin_cos(angle);
        let (x0, y0, x1, y1) = (self.cx + s * r0, CENTER - c * r0, self.cx + s * r1, CENTER - c * r1);
        let (nx, ny) = (c * 1.5, s * 1.5);
        plain([(x0 - nx, y0 - ny), (x0 + nx, y0 + ny), (x1 + nx, y1 + ny), (x1 - nx, y1 - ny)], color, alpha);
    }
}

unsafe fn dot(x: f32, y: f32, r: f32, color: u32, alpha: u8) {
    // Achtecke aus drei Streifen wirken bei der Größe nicht rund: zwölf Ecken in fünf
    const P: [(f32, f32); 6] = [(-1.0, 0.26), (-0.71, 0.71), (-0.26, 0.97), (0.26, 0.97), (0.71, 0.71), (1.0, 0.26)];
    for p in P.windows(2) {
        let [(y0, w0), (y1, w1)] = [p[0], p[1]].map(|(y, w)| (y * r, w * r));
        plain([(x - w0, y + y0), (x + w0, y + y0), (x + w1, y + y1), (x - w1, y + y1)], color, alpha);
    }
}

/// Pfeilspitze in eine Richtung, hinten eingekerbt.
unsafe fn arrow(x: f32, y: f32, dx: f32, dy: f32, r: f32, color: u32, alpha: u8) {
    let (tip, back) = ((x + dx * r, y + dy * r), (x - dx * r * 0.45, y - dy * r * 0.45));
    let (wx, wy, ex, ey) = (-dy * r * 0.85, dx * r * 0.85, x - dx * r * 0.85, y - dy * r * 0.85);
    plain([tip, (ex + wx, ey + wy), back, back], color, alpha);
    plain([tip, back, back, (ex - wx, ey - wy)], color, alpha);
}
