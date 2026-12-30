//! Cheats im Pausenmenü. Alles wirkt sofort und gilt, bis das Spiel beendet wird.

use crate::{canvas::*, cheats, lang::tr, overlay::*};

const SLOTS: [&str; 3] = ["Gewehr", "Schwere Waffe", "Spezialwaffe"];

pub struct CheatPage(Buttons);

impl CheatPage {
    pub fn new() -> Self {
        let mut all = vec![button(330, 140, 90, 28, ""), button(330, 182, 90, 28, "")];
        for y in [224, 266, 308] { all.extend([button(270, y, 34, 28, "<"), button(510, y, 34, 28, ">")]); }
        all.push(button(240, 370, 160, 32, tr("Zurück")));
        CheatPage(Buttons::new(all, None))
    }
}

/// Zur nächsten geladenen Waffe.
unsafe fn step(slot: usize, by: usize) {
    if !cheats::playing() { return; }
    let all = cheats::WEAPONS[slot];
    let at = all.iter().position(|w| w.0 == cheats::current(slot)).unwrap_or(0);
    if let Some(w) = (1..all.len()).map(|i| all[(at + by * i) % all.len()]).find(|w| cheats::loaded(w.0)) { cheats::select(slot, w.0); }
}

impl Page for CheatPage {
    fn buttons(&mut self) -> &mut Buttons { &mut self.0 }
    fn act(&mut self, i: usize) -> Go {
        unsafe {
            match i {
                0 => cheats::set_immortal(!cheats::immortal()),
                1 => { cheats::AMMUNITION = !cheats::AMMUNITION; cheats::frame(); }
                2..=7 => step((i - 2) / 2, if i % 2 == 0 { 4 } else { 1 }), // vier weiter ist bei fünf einer zurück
                _ => return Go::Pop,
            }
        }
        Go::Stay
    }
    fn draw(&mut self, c: &Canvas) {
        c.title("Cheats", 0, 60, 640, 50, WHITE, Center, 34);
        c.text(tr("Unsterblichkeit"), 90, 140, 200, 28, WHITE, Left, 14);
        c.text(tr("Unendlich Munition"), 90, 182, 200, 28, WHITE, Left, 14);
        unsafe {
            for (b, on) in self.0.all.iter_mut().zip([cheats::immortal(), cheats::AMMUNITION]) { b.text = if on { tr("Ein") } else { tr("Aus") }.into(); }
            for (i, name) in SLOTS.iter().enumerate() {
                let y = 224 + i as i32 * 42;
                c.text(tr(name), 90, y, 170, 28, WHITE, Left, 14);
                if !cheats::playing() { continue; }
                let id = cheats::current(i);
                let weapon = cheats::WEAPONS[i].iter().find(|w| w.0 == id).map_or(format!("{} {id}", tr("Waffe")), |w| tr(w.1).into());
                c.text(&weapon, 304, y, 206, 28, ACTIVE, Center, 14);
            }
        }
        self.0.draw(c, 14);
    }
}
