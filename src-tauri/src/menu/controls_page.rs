//! Die Tastenbelegung. Erreichbar im Pausenmenü und, anstelle des Controller-Dialogs des Spiels, in
//! den Voreinstellungen des Hauptmenüs.

use crate::{canvas::*, controls::{self, Keys, ROWS, TURN_LEFT, TURN_RIGHT}, lang::tr, overlay::*};

const TOP: i32 = 72;
const ROW_H: i32 = 23;
const KEY_X: i32 = 210;
const KEY_W: i32 = 200;
const KEY_GAP: i32 = 8;

pub struct ControlsPage {
    buttons: Buttons,
    keys: Keys,
    /// Wartet auf eine Taste für diese Zeile und diesen Platz.
    wait: Option<(usize, usize)>,
    note: String,
}

/// Drehen macht immer auch die Maus: der erste Platz ist fest.
fn fixed(row: usize, slot: usize) -> bool {
    slot == 0 && matches!(ROWS[row].0, TURN_LEFT | TURN_RIGHT)
}

impl ControlsPage {
    pub fn new() -> Self {
        let all = vec![button(20, 440, 150, 28, tr("Standard")), button(380, 440, 115, 28, tr("Abbrechen")), button(505, 440, 115, 28, "OK")];
        ControlsPage { buttons: Buttons::new(all, None), keys: unsafe { controls::KEYS }, wait: None, note: String::new() }
    }

    fn assign(&mut self, key: u8) {
        let Some((row, slot)) = self.wait.take() else { return };
        self.note = controls::assign(&mut self.keys, ROWS[row].0, slot, key).map_or(String::new(), |was| controls::was(key, was));
    }
}

impl Page for ControlsPage {
    fn buttons(&mut self) -> &mut Buttons { &mut self.buttons }

    fn act(&mut self, i: usize) -> Go {
        match i {
            0 => {
                self.keys = controls::DEFAULTS;
                self.note = tr("Standardbelegung geladen, OK speichert sie").into();
                return Go::Stay;
            }
            2 => unsafe {
                controls::KEYS = self.keys;
                controls::store(&self.keys);
            },
            _ => {}
        }
        Go::Pop
    }

    fn key(&mut self, key: u8) -> Option<Go> {
        if self.wait.is_none() { return self.buttons.arrows(key).then_some(Go::Stay); }
        if key == 0x1b { self.wait = None; } else if key < 0xe0 { self.assign(key); }
        Some(Go::Stay)
    }

    fn down(&mut self, button: u8, x: i32, y: i32) -> Go {
        if self.wait.is_some() {
            self.assign(button);
            return Go::Stay;
        }
        let (row, slot) = ((y - TOP) / ROW_H, (x - KEY_X) / (KEY_W + KEY_GAP));
        if button > 2 || y < TOP || row >= ROWS.len() as i32 || x < KEY_X || slot > 1 || fixed(row as usize, slot as usize) {
            self.buttons.press(button, x, y);
            return Go::Stay;
        }
        self.note.clear();
        let (row, slot) = (row as usize, slot as usize);
        if button == 2 { self.keys[ROWS[row].0][slot] = 0; } else { self.wait = Some((row, slot)); }
        Go::Stay
    }

    fn draw(&mut self, c: &Canvas) {
        c.boxed(4, 4, 632, 472, BACK, LINE);
        c.title(tr("Steuerung"), 20, 10, 300, 32, WHITE, Left, 20);
        c.text(tr("Taste"), KEY_X, 48, KEY_W, 20, GREY, Center, 12);
        c.text(tr("Zweite Taste"), KEY_X + KEY_W + KEY_GAP, 48, KEY_W, 20, GREY, Center, 12);
        for (row, &(action, name)) in ROWS.iter().enumerate() {
            let y = TOP + row as i32 * ROW_H;
            c.text(tr(name), 20, y, KEY_X - 30, ROW_H - 3, WHITE, Left, 12);
            for slot in 0..2 {
                let x = KEY_X + slot as i32 * (KEY_W + KEY_GAP);
                let (wait, mouse) = (self.wait == Some((row, slot)), fixed(row, slot));
                if !mouse { c.boxed(x, y, KEY_W, ROW_H - 3, PANEL, if wait { ACTIVE } else { LINE }); }
                let (text, color) = if wait { (tr("Taste drücken …").into(), ACTIVE) } else if mouse {
                    (if action == TURN_LEFT { tr("Maus nach links") } else { tr("Maus nach rechts") }.into(), GREY)
                } else { (controls::name(self.keys[action][slot]), WHITE) };
                c.text(&text, x, y, KEY_W, ROW_H - 3, color, Center, 12);
            }
        }
        let (text, color) = if self.wait.is_some() { (tr("Taste oder Maustaste drücken, Esc bricht ab"), ACTIVE) }
            else if !self.note.is_empty() { (self.note.as_str(), ACTIVE) }
            else { (tr("Klick ändert eine Taste, Rechtsklick löscht sie"), GREY) };
        c.text(text, 20, 418, 600, 18, color, Left, 12);
        self.buttons.draw(c, 12);
    }
}
