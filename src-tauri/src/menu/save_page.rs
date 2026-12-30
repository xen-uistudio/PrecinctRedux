//! Spiel laden und speichern, anstelle des Dialogs des Spiels. Gelesen wird mit der Funktion des
//! Spiels (sie kennt auch ein älteres Format), save.cfg bleibt so mit dem Original austauschbar.

use crate::{canvas::*, game, lang::tr, mem::*, native::seconds, overlay::*};
use std::path::PathBuf;

// Die Tabelle, wie sie in save.cfg steht: 0x28 Byte Kopf mit dem zuletzt benutzten Platz, dann 20 Plätze
const COUNT: usize = 20;
const SIZE: usize = 0x8d8;
const LAST: usize = 0x14;
const FIRST: usize = 0x28;
const SLOT: usize = 0x70;
const NAME_SIZE: usize = 24;
const DATA: usize = 0x1c;
type Progress = [u8; 0x44];

const TOP: i32 = 72;
const ROW_H: i32 = 30;
const COL_W: i32 = 304;

static TABLE: Addr = Addr::new(0x498d18);
static LOADING: Addr = Addr::new(0x498d10);
static PROGRESS: Addr = Addr::new(0x498d00);
static RESULT: Addr = Addr::new(0x499628);
static OPEN: Addr = Addr::new(0x4777e0);
static READ: Addr = Addr::new(0x403cd0);
static CLOSE: Addr = Addr::new(0x477570);

/// Die Erfolgsmeldung, die das Spiel nach dem Dialog zeigt, entfällt.
pub static mut SILENT: bool = false;

struct SavePage { buttons: Buttons, load: bool, slot: usize, name: String, note: String, clicked: f64 }

pub unsafe fn show() {
    RESULT.wr(0u8);
    read();
    let mut p = SavePage {
        buttons: Buttons::new(vec![button(340, 420, 140, 32, ""), button(492, 420, 128, 32, tr("Zurück"))], Some(0)),
        load: LOADING.rd::<u8>() != 0, slot: 0, name: String::new(), note: String::new(), clicked: 0.0,
    };
    p.select(rd::<i32>(TABLE.at() + LAST).clamp(0, COUNT as i32 - 1) as usize);
    run(Box::new(p));
    SILENT = RESULT.rd::<u8>() != 0;
}

fn file() -> PathBuf {
    game::dir().join("save.cfg")
}

unsafe fn table() -> &'static mut [u8] {
    slice(TABLE.at(), SIZE)
}

unsafe fn read() {
    table().fill(0);
    if !file().is_file() { return; }
    let f = func!(OPEN.at(), fn(*const u8, *const u8) -> usize)(c"save.cfg".as_ptr().cast(), c"rb".as_ptr().cast());
    if f == 0 { return; }
    if func!(READ.at(), fn(usize) -> u8)(f) == 0 {
        log!("save.cfg ist nicht lesbar");
        table().fill(0);
    }
    func!(CLOSE.at(), fn(usize) -> i32)(f);
}

/// Erst daneben schreiben, dann tauschen: ein Abbruch kostet keine Spielstände.
unsafe fn write() -> bool {
    let new = file().with_extension("cfg.neu");
    let r = std::fs::write(&new, table()).and_then(|()| std::fs::rename(&new, file()));
    if let Err(e) = &r { log!("save.cfg: {e}"); }
    r.is_ok()
}

fn at(slot: usize) -> usize {
    TABLE.at() + FIRST + slot * SLOT
}

fn name_of(slot: usize) -> String {
    unsafe { slice::<u8>(at(slot), NAME_SIZE) }.iter().take_while(|b| **b != 0).map(|&b| b as char).collect()
}

impl SavePage {
    fn select(&mut self, slot: usize) {
        self.slot = slot;
        self.note.clear();
        let old = name_of(slot);
        self.buttons.all[0].text = if self.load { tr("Laden") } else if old.is_empty() { tr("Speichern") } else { tr("Überschreiben") }.into();
        self.name = if old.is_empty() && !self.load { format!("{} {}", tr("Spiel"), slot + 1) } else { old };
    }

    fn go(&mut self) -> Go {
        unsafe { if self.load { self.load() } else { self.save(); Go::Stay } }
    }

    unsafe fn load(&mut self) -> Go {
        if name_of(self.slot).is_empty() {
            self.note = tr("Dieser Platz ist leer").into();
            return Go::Stay;
        }
        wr(PROGRESS.rd(), rd::<Progress>(at(self.slot) + DATA));
        wr(TABLE.at() + LAST, self.slot as i32);
        write(); // merkt sich nur den Platz; misslingt es, ist trotzdem geladen
        RESULT.wr(1u8);
        Go::Pop
    }

    unsafe fn save(&mut self) {
        let name = self.name.trim().to_string();
        if name.is_empty() {
            self.note = tr("Bitte einen Namen eingeben").into();
            return;
        }
        let before = table().to_vec();
        let p = at(self.slot);
        wr(p, [0u8; DATA]);
        for (i, c) in name.chars().take(NAME_SIZE - 1).enumerate() { wr(p + i, c as u32 as u8); }
        wr(p + DATA, rd::<Progress>(PROGRESS.rd()));
        wr(TABLE.at() + LAST, self.slot as i32);
        if !write() {
            table().copy_from_slice(&before);
            self.note = tr("Speichern ist fehlgeschlagen").into();
            return;
        }
        RESULT.wr(1u8);
        self.select(self.slot);
        self.note = format!("„{name}“ {}", tr("gespeichert"));
    }
}

impl Page for SavePage {
    fn buttons(&mut self) -> &mut Buttons { &mut self.buttons }
    fn act(&mut self, i: usize) -> Go { if i == 0 { self.go() } else { Go::Pop } }

    fn key(&mut self, key: u8) -> Option<Go> {
        let by = match key {
            0x0d => return Some(self.go()),
            0x26 => COUNT - 1,
            0x28 => 1,
            0x25 | 0x27 => COUNT / 2,
            _ => return None,
        };
        self.select((self.slot + by) % COUNT);
        Some(Go::Stay)
    }

    fn typed(&mut self, c: char) {
        if self.load { return; }
        match c {
            '\u{8}' => { self.name.pop(); }
            ' '..='~' | '\u{a0}'..='\u{ff}' if self.name.chars().count() < NAME_SIZE - 1 => self.name.push(c),
            _ => return,
        }
        self.note.clear();
    }

    fn down(&mut self, button: u8, x: i32, y: i32) -> Go {
        let (col, row, rows) = ((x - 12) / (COL_W + 8), (y - TOP) / ROW_H, COUNT as i32 / 2);
        if button != 1 || x < 12 || col > 1 || y < TOP || row >= rows {
            self.buttons.press(button, x, y);
            return Go::Stay;
        }
        let slot = (col * rows + row) as usize;
        let twice = slot == self.slot && seconds() - self.clicked < 0.4;
        self.clicked = seconds();
        if slot != self.slot { self.select(slot); } else if twice && self.load { return self.go(); }
        Go::Stay
    }

    fn draw(&mut self, c: &Canvas) {
        c.boxed(4, 4, 632, 472, BACK, LINE);
        c.title(if self.load { tr("Spiel laden") } else { tr("Spiel speichern") }, 20, 14, 400, 36, WHITE, Left, 22);
        c.text(tr("Geschaffte Einsätze der Verbrecherjagd rechts im Feld"), 330, 48, 290, 18, GREY, Right, 10);
        let rows = COUNT / 2;
        for i in 0..COUNT {
            let (x, y) = (12 + (i / rows) as i32 * (COL_W + 8), TOP + (i % rows) as i32 * ROW_H);
            let on = i == self.slot;
            let name = name_of(i);
            c.boxed(x, y, COL_W, ROW_H - 4, if on { RAISED } else { PANEL }, if on { ACTIVE } else { LINE });
            c.text(&(i + 1).to_string(), x + 6, y, 20, ROW_H - 4, GREY, Right, 12);
            let (text, color) = if on && !self.load { (format!("{}|", self.name), ACTIVE) } else if name.is_empty() { (tr("leer").into(), GREY) } else { (name.clone(), WHITE) };
            c.text(&text, x + 36, y, COL_W - 80, ROW_H - 4, color, Left, 12);
            if !name.is_empty() { c.text(&format!("{}/8", unsafe { rd::<u8>(at(i) + DATA + 2) }.min(8)), x + COL_W - 40, y, 32, ROW_H - 4, GREY, Right, 12); }
        }
        let hint = if self.load { tr("Platz wählen, Doppelklick lädt sofort") } else { tr("Platz wählen und Namen eintippen") };
        let (text, color) = if self.note.is_empty() { (hint, GREY) } else { (self.note.as_str(), ACTIVE) };
        c.text(text, 20, 384, 600, 24, color, Left, 12);
        self.buttons.draw(c, 14);
    }
}
