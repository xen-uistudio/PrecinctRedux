//! Unsterblichkeit, unendlich Munition und Waffenwechsel für Spieler 1. Jede Missionsdatei enthält
//! alle 15 Waffen, das Spiel lädt aber nur die im Menü gewählten in eine Tabelle mit 6 Plätzen.
//! Hier lädt es alle, in eine größere Tabelle.

use crate::{image::at, mem::*, mouse};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// Je Waffenplatz die Waffen, die hineinpassen.
pub const WEAPONS: [[(u8, &str); 5]; 3] = [
    [(0, "Automatikkanone"), (1, "Laser"), (2, "Flammenwerfer"), (3, "Elektrokanone"), (5, "Schutzschild")],
    [(16, "Hellfire-Rakete"), (18, "Strahlenkanone"), (19, "Schnellrakete"), (20, "Fusionstorpedo"), (21, "Roboterhund")],
    [(32, "Mörser"), (33, "Plasmafackel"), (34, "Minen"), (35, "Schockwelle"), (36, "Granaten")],
];

const ENTRY: usize = 0x54;
const PLACES: usize = 20;
// Roboterdaten: Wartezeit, Munition, Sondermunition, Waffennummern, Schüsse der Salve
const TIMERS: usize = 0x78;
const AMMO: usize = 0x84;
const EXTRA: usize = 0x8a;
const IDS: usize = 0x90;
const SALVO: usize = 0x93;

static PLAYERS: Addr = Addr::new(0x511fd0);
static RECORD: Addr = Addr::new(0x511f80);
static EFFECTS: Addr = Addr::new(0x4a2c98);
static DAMAGE: Addr = Addr::new(0x446720);
static FIND: Addr = Addr::new(0x458e90);
static CONDITION: Addr = Addr::new(0x457550);
static LOADED: Addr = Addr::new(0x4c9870);
static BOOST: Addr = Addr::new(0x511f60);
static GIVE_SHIELD: Addr = Addr::new(0x44bf70);

/// Ein Byte, das der Schadensprüfung sagt: Spieler 1 ist unverwundbar.
static mut SAFE: usize = 0;
static mut SPECIAL: [i16; 3] = [0; 3];
pub static mut AMMUNITION: bool = false;

pub unsafe fn immortal() -> bool {
    rd::<u8>(SAFE) != 0
}
pub unsafe fn set_immortal(on: bool) {
    wr(SAFE, on as u8);
    frame();
}

unsafe fn actor() -> usize {
    PLAYERS.rd()
}
unsafe fn data() -> usize {
    rd(actor() + 0xac)
}
pub unsafe fn playing() -> bool {
    (mouse::in_mission() || mouse::paused()) && actor() != 0 && data() != 0
}

pub unsafe fn install() {
    SAFE = code(64);
    install_damage();
    install_weapons();
}

/// Schaden an Spieler 1 entfällt, solange das Byte SAFE gesetzt ist.
unsafe fn install_damage() {
    let f = DAMAGE.at();
    // mov ecx, [esp+8]; push ebx
    let head: [u8; 5] = rd(f);
    if head != [0x8b, 0x4c, 0x24, 0x08, 0x53] {
        log!("Schaden nicht erkannt: Unsterblichkeit nur durch Auffüllen");
        return;
    }
    let c = SAFE + 16;
    wr(c, 0x3d80u16); wr(c + 2, SAFE); wr(c + 6, 0u8);          // cmp byte [SAFE], 0
    wr(c + 7, [0x74u8, 12]);                                     // je Original
    wr(c + 9, 0xa1u8); wr(c + 10, PLAYERS.at());                 // mov eax, [Spieler 1]
    wr(c + 14, [0x39u8, 0x44, 0x24, 0x04]);                      // cmp [esp+4], eax
    wr(c + 18, [0x75u8, 1, 0xc3]);                               // jne Original; ret
    wr(c + 21, head);
    jump(c + 26, f + 5);
    jump(f, c);
}

unsafe fn install_weapons() {
    let old = at(0x4c9678);
    // Befehl (US), Stelle der Adresse darin, Abstand vom Tabellenanfang
    let uses = [(0x458cae, 2, 0), (0x458cb4, 2, 4), (0x458cc5, 2, 0x24), (0x458cea, 2, 0x44), (0x458ea1, 1, 0), (0x458ec0, 3, 0)];
    let limit = at(0x458c6a);
    let known = rd::<[u8; 3]>(limit) == [0x83, 0xf8, 6] && uses.iter().all(|&(us, skip, offset)| rd::<usize>(at(us) + skip) == old + offset);
    if !known || redirect(&[(0x4168e4, 0x457550, condition as usize)]).is_err() {
        log!("Waffentabelle nicht erkannt: nur die gewählten Waffen");
        return;
    }
    let table = code(ENTRY * PLACES);
    for (us, skip, offset) in uses { wr(at(us) + skip, table + offset); }
    wr(limit + 2, PLACES as u8);
}

/// Die Ladebedingung eines Teils der Missionsdatei. "Waffe auf Platz n ist x" (8a..8c 10 x 21)
/// gilt immer: das sind zusammen keine 25 KB.
unsafe extern "C" fn condition(c: *const u8, x: i32, y: i32, z: i32) -> i32 {
    if (0x8a..=0x8c).contains(&*c) && *c.add(1) == 0x10 && *c.add(2) >= 0x80 && *c.add(3) == 0x21 { return 1; }
    func!(CONDITION.at(), fn(*const u8, i32, i32, i32) -> i32)(c, x, y, z)
}

unsafe fn find(id: u8) -> usize {
    func!(FIND.at(), fn(i32) -> usize)(id as i32)
}

/// Einmal je Bild, und gleich nach dem Einschalten.
pub unsafe fn frame() {
    if !playing() {
        SPECIAL = [0; 3];
        return;
    }
    if immortal() {
        for a in [actor(), rd(actor() + 0xdc)] {
            if a == 0 { continue; }
            let [h, most]: [i16; 2] = rd(a + 0x1c);
            if h > 0 && h < most { wr(a + 0x1c, most); }
        }
    }
    let d = data();
    for i in 0..3 {
        let extra: i16 = rd(d + EXTRA + 2 * i);
        SPECIAL[i] = if AMMUNITION && extra > 0 { extra.max(SPECIAL[i]) } else { 0 };
        if SPECIAL[i] > 0 { wr(d + EXTRA + 2 * i, SPECIAL[i]); }
        if AMMUNITION { wr(d + AMMO + 2 * i, rd::<i16>(d + AMMO + 2 * i).max(full(d, rd(d + IDS + i)))); }
    }
}

/// Munition zu Beginn, nach Schwierigkeitsgrad wie im Spiel.
pub unsafe fn full(data: usize, id: u8) -> i16 {
    let weapon = find(id);
    if weapon == 0 { return 0; }
    let n = rd::<i16>(weapon + 6) as i32;
    let record: usize = RECORD.rd();
    let level = if record == 0 { 0 } else { rd::<i32>(record + if rd::<u8>(data + 0xc1) == 0 { 8 } else { 0x98 }) };
    (match level { 1 => n + n / 4, 2 => n + n / 2, 3 => 9999, _ => n }) as i16
}

/// Was die Anzeige von einem Waffenplatz braucht; Wartezeit in 1/300 s.
pub struct Slot { pub id: u8, pub ammo: i32, pub extra: i32, pub wait: i32 }
pub unsafe fn slot(d: usize, i: usize) -> Slot {
    Slot { id: rd(d + IDS + i), ammo: rd::<i16>(d + AMMO + 2 * i) as i32, extra: rd::<i16>(d + EXTRA + 2 * i) as i32, wait: rd(d + TIMERS + 4 * i) }
}

pub unsafe fn loaded(id: u8) -> bool {
    find(id) != 0
}
pub unsafe fn current(slot: usize) -> u8 {
    rd(data() + IDS + slot)
}

pub unsafe fn select(slot: usize, id: u8) {
    let weapon = find(id);
    if weapon == 0 || id == current(slot) { return; }
    let d = data();
    wr(d + IDS + slot, id);
    let ammo = full(d, id);
    wr(d + AMMO + 2 * slot, ammo);
    wr(d + EXTRA + 2 * slot, 0i16);
    SPECIAL[slot] = 0;
    wr(d + SALVO + slot, rd::<u8>(weapon + 10));
    wr(d + TIMERS + 4 * slot, 0i32);
    if slot == 2 { wr(d + 0x98, 0i32); }
    if rd::<u8>(weapon + 5) & 4 != 0 { wr(d + 0xa5, 0u8); }
    let shield = shield(slot);
    if shield != 0 { wr(shield + 0x52, rd::<i16>(shield + 0x52) & !1); } // sonst bliebe er an und zehrte von der neuen Waffe
    if rd::<u8>(weapon + 4) == 13 && shield == 0 { func!(GIVE_SHIELD.at(), fn(usize, i32) -> usize)(actor(), slot as i32); }
    log!("Waffe {}: {id}, Munition {ammo}", slot + 1);
}

/// Der Schutzschild hat ein eigenes Objekt; das Spiel kennt nur vier. Bit 0 bei 0x52: an.
unsafe fn shield(slot: usize) -> usize {
    let me = actor();
    (0..4).map(|i| rd::<usize>(EFFECTS.at() + 4 * i)).find(|&e| e != 0 && rd::<usize>(e + 4) == me && rd::<usize>(e + 0x54) == slot).unwrap_or(0)
}

/// Nur im Test: Schaden wie von einem Treffer, Waffe, Munition, Sondermunition.
pub static HURT: AtomicI32 = AtomicI32::new(0);
pub static CHOOSE: AtomicI32 = AtomicI32::new(-1);
pub static DRAIN: AtomicI32 = AtomicI32::new(-1);
pub static BONUS: AtomicI32 = AtomicI32::new(0);

pub unsafe fn test_frame() {
    if !crate::testing::ACTIVE || !playing() { return; }
    let (choose, drain, bonus, hurt) = (CHOOSE.swap(-1, Relaxed), DRAIN.swap(-1, Relaxed), BONUS.swap(0, Relaxed), HURT.swap(0, Relaxed));
    if choose >= 0 { select((choose >> 4).min(2) as usize, choose as u8); }
    if drain >= 0 { wr(data() + AMMO, [drain as i16; 3]); }
    if bonus < 0 { BOOST.wr(1u8); }
    if bonus > 0 { wr(data() + EXTRA, [bonus as i16; 3]); }
    if hurt != 0 {
        func!(DAMAGE.at(), fn(usize, i32))(actor(), hurt);
        log!("nach Treffer {}", report());
    }
}

pub unsafe fn report() -> String {
    if !playing() { return String::new(); }
    let ([h, most], a): ([i16; 2], [i16; 3]) = (rd(actor() + 0x1c), rd(data() + AMMO));
    format!("Leben {h}/{most}, Waffen {} {} {}, Munition {} {} {}, geladen {}", current(0), current(1), current(2), a[0], a[1], a[2], LOADED.rd::<i32>())
}
