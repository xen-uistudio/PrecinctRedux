//! Einstellungen, im Pausenmenü und anstelle der Voreinstellungen im Hauptmenü. Alles wirkt sofort.

use crate::{canvas::*, controls_page::ControlsPage, lang::tr, mem::Addr, mouse, overlay::*, settings::*, window};

const X: i32 = 260;
const W: i32 = 230;
const Y: i32 = 96;
const STEP: i32 = 26;

// Lautstärken des Spiels von 0 bis 127, und die Funktionen, die sie anwenden
static EFFECTS: Addr = Addr::new(0x511e25);
static MUSIC: Addr = Addr::new(0x511e26);
static MOVIES: Addr = Addr::new(0x511e27);
static SET_EFFECTS: Addr = Addr::new(0x4329f0);
static SET_MUSIC: Addr = Addr::new(0x432a20);
static SAVE_VOLUMES: Addr = Addr::new(0x408e70);

/// Text, kleinster und größter Wert, 100 Prozent.
const ROWS: [(&str, i32, i32, i32); 4] = [("Mausempfindlichkeit", 20, 300, 100), ("Helligkeit in Missionen", 60, 200, 100), ("Soundeffekte", 0, 127, 127), ("Musik", 0, 127, 127)];
const SWITCHES: [(&str, &str, &str); 6] = [("Texturen glätten", "Ein", "Aus"), ("Texturen entzerren", "Ein", "Aus"), ("Flüssige Bewegung", "Ein", "Aus"), ("Doppelte Auflösung", "Ein", "Aus"), ("HUD", "Modern", "Original"), ("Startmenü", "Modern", "Original")];

unsafe fn value(row: usize) -> i32 {
    match row { 0 => MOUSE_SPEED, 1 => BRIGHTNESS, 2 => EFFECTS.rd::<u8>() as i32, _ => MUSIC.rd::<u8>() as i32 }
}

unsafe fn set(row: usize, x: i32) {
    let (_, min, max, _) = ROWS[row];
    let v = (min + ((x - X) * (max - min) + W / 2) / W).clamp(min, max);
    match row {
        0 => MOUSE_SPEED = v,
        1 => BRIGHTNESS = v,
        _ => {
            let (at, apply) = if row == 2 { (&EFFECTS, &SET_EFFECTS) } else { (&MUSIC, &SET_MUSIC) };
            at.wr(v as u8);
            func!(apply.at(), fn(i32))(v);
        }
    }
}

unsafe fn is_on(i: usize) -> bool {
    match i { 0 => filter(), 1 => PERSPECTIVE, 2 => SMOOTH, 3 => DOUBLE, 4 => MODERN_HUD, _ => MODERN_MENU }
}

unsafe fn switch(i: usize) {
    let on = !is_on(i);
    match i { 0 => set_filter(on), 1 => PERSPECTIVE = on, 2 => SMOOTH = on, 3 => DOUBLE = on, 4 => MODERN_HUD = on, _ => MODERN_MENU = on }
}

pub struct SettingsPage { buttons: Buttons, drag: Option<usize>, paused: bool }

impl SettingsPage {
    pub unsafe fn new() -> Self {
        let paused = mouse::paused();
        let mut all: Vec<_> = (0..SWITCHES.len()).map(|i| button(X, Y + (ROWS.len() + i) as i32 * STEP, 90, 22, "")).collect();
        all.push(button(X, Y + (ROWS.len() + SWITCHES.len()) as i32 * STEP, 90, 22, ""));
        all.push(button(if paused { 240 } else { 330 }, 388, 160, 30, tr("Zurück")));
        // in der Pause steht die Steuerung schon im Pausenmenü
        if !paused { all.push(button(150, 388, 160, 30, tr("Steuerung"))); }
        SettingsPage { buttons: Buttons::new(all, None), drag: None, paused }
    }
}

impl Page for SettingsPage {
    fn buttons(&mut self) -> &mut Buttons { &mut self.buttons }

    fn act(&mut self, i: usize) -> Go {
        match i {
            0..6 => { unsafe { switch(i) }; Go::Stay }
            6 => { unsafe { window::change_format((window::format() + 1) % window::FORMATS.len()) }; Go::Stay }
            7 => self.back(),
            _ => Go::Push(Box::new(ControlsPage::new())),
        }
    }

    fn back(&mut self) -> Go {
        unsafe {
            // das Spiel täte es erst beim Beenden
            func!(SAVE_VOLUMES.at(), fn(i32, i32, i32))(value(2), value(3), MOVIES.rd::<u8>() as i32);
            save();
        }
        Go::Pop
    }

    fn down(&mut self, button: u8, x: i32, y: i32) -> Go {
        let row = (y - Y) / STEP;
        if button == 1 && y >= Y && row < ROWS.len() as i32 && (y - Y) % STEP < 24 && (X - 10..=X + W + 10).contains(&x) {
            self.drag = Some(row as usize);
            unsafe { set(row as usize, x) };
        } else { self.buttons.press(button, x, y); }
        Go::Stay
    }

    fn moved(&mut self, x: i32, y: i32) -> bool {
        let Some(row) = self.drag else { return self.buttons.hover(x, y) };
        unsafe {
            let before = value(row);
            set(row, x);
            value(row) != before
        }
    }

    fn up(&mut self, x: i32, y: i32) -> Go {
        if self.drag.take().is_some() { return Go::Stay; }
        match self.buttons.release(x, y) { Some(i) => self.act(i), None => Go::Stay }
    }

    fn draw(&mut self, c: &Canvas) {
        if !self.paused { c.boxed(30, 40, 580, 384, BACK, LINE); } // das Hauptmenü dahinter ist zu unruhig
        c.title(tr("Einstellungen"), 0, 46, 640, 48, WHITE, Center, 30);
        for (i, (text, min, max, full)) in ROWS.into_iter().enumerate() {
            let (y, v) = (Y + i as i32 * STEP, unsafe { value(i) });
            let w = ((v - min) * W / (max - min)).clamp(0, W);
            c.text(tr(text), 60, y, X - 80, 24, WHITE, Left, 14);
            c.boxed(X, y + 9, W, 6, PANEL, LINE);
            if w > 0 { c.boxed(X, y + 9, w, 6, ACTIVE, 0); }
            c.boxed(X + w - 4, y + 2, 8, 20, if self.drag == Some(i) { ACTIVE } else { WHITE }, LINE);
            c.text(&format!("{} %", (v * 100 + full / 2) / full), X + W + 14, y, 70, 24, GREY, Left, 14);
        }
        for (i, (text, on, off)) in SWITCHES.into_iter().enumerate() {
            c.text(tr(text), 60, Y + (ROWS.len() + i) as i32 * STEP, X - 80, 24, WHITE, Left, 14);
            self.buttons.all[i].text = if unsafe { is_on(i) } { tr(on) } else { tr(off) }.into();
        }
        c.text(tr("Bildformat"), 60, Y + (ROWS.len() + SWITCHES.len()) as i32 * STEP, X - 80, 24, WHITE, Left, 14);
        self.buttons.all[SWITCHES.len()].text = window::FORMATS[window::format()].0.into();
        self.buttons.draw(c, 14);
    }
}
