//! Das Pausenmenü (Esc in der Mission), statt der Windows-Leiste des Spiels.

use crate::{canvas::*, cheat_page::CheatPage, controls_page::ControlsPage, lang::tr, mem::Addr, overlay::*, settings_page::SettingsPage};

/// Die Antwort der Pausenleiste: 1 bricht die Mission ab.
static ABORT: Addr = Addr::new(0x49960c);

struct PauseMenu(Buttons);
struct AbortPage(Buttons);

pub unsafe fn show() {
    ABORT.wr(0u8);
    let text = [tr("Weiterspielen"), tr("Steuerung"), tr("Einstellungen"), "Cheats", tr("Mission abbrechen")];
    let all = text.iter().enumerate().map(|(i, t)| button(220, 180 + i as i32 * 44, 200, 32, t)).collect();
    run(Box::new(PauseMenu(Buttons::new(all, Some(0)))));
}

impl Page for PauseMenu {
    fn buttons(&mut self) -> &mut Buttons { &mut self.0 }
    fn act(&mut self, i: usize) -> Go {
        match i {
            0 => Go::Pop,
            1 => Go::Push(Box::new(ControlsPage::new())),
            2 => Go::Push(Box::new(unsafe { SettingsPage::new() })),
            3 => Go::Push(Box::new(CheatPage::new())),
            _ => Go::Push(Box::new(AbortPage(Buttons::new(vec![button(190, 250, 120, 32, tr("Nein")), button(330, 250, 120, 32, tr("Ja"))], Some(0))))),
        }
    }
    fn draw(&mut self, c: &Canvas) {
        c.title(tr("PAUSE"), 0, 110, 640, 50, WHITE, Center, 34);
        c.corners(196, 164, 248, 240, 14, ACTIVE);
        self.0.draw(c, 14);
    }
}

impl Page for AbortPage {
    fn buttons(&mut self) -> &mut Buttons { &mut self.0 }
    fn act(&mut self, i: usize) -> Go {
        if i == 0 { return Go::Pop; }
        unsafe { ABORT.wr(1u8) };
        Go::Close
    }
    fn draw(&mut self, c: &Canvas) {
        c.text(tr("Mission wirklich abbrechen?"), 0, 190, 640, 40, WHITE, Center, 20);
        self.0.draw(c, 14);
    }
}
