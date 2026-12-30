//! Fehler des Originals, die es zum Absturz bringen.

use crate::{image::at, mem::*};

static READ_DONE: Addr = Addr::new(0x416bf0);
const PUSHED: u32 = 0x416bbe;
/// Der Puffer, in den der Musikstrom gerade liest, und ob er noch liest.
static BUFFER: Addr = Addr::new(0x4a0364);
static BUSY: Addr = Addr::new(0x4a03d8);

pub unsafe fn install() {
    // push offset READ_DONE: der Rückruf für den Lesethread
    let p = at(PUSHED);
    if rd::<u8>(p) != 0x68 || rd::<usize>(p + 1) != READ_DONE.at() {
        log!("Musikstrom nicht erkannt: wie im Original");
        return;
    }
    wr(p + 1, read_done as usize);
}

/// Ein Block Musik ist gelesen. Wechselt das Stück gerade (Start einer Mission), gibt es dafür
/// keinen Puffer mehr; das Spiel griffe ins Leere, etwa bei jedem zwanzigsten Start.
unsafe extern "C" fn read_done(size: i32, error: i32) {
    if BUFFER.rd::<usize>() == 0 {
        BUSY.wr(0u8);
        return;
    }
    func!(READ_DONE.at(), fn(i32, i32))(size, error);
}
