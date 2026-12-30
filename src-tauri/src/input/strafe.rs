//! Seitwärts so schnell wie vorwärts. Das Spiel gibt dem Seitwärtsgang zu Fuß nur zwei Drittel des
//! Tempos, im Schwebemodus knapp ein Drittel des Schubs. Das passte zum Drehen mit Tasten; mit der
//! Maus läuft man ständig seitwärts.

use crate::{image::at, mem::*};

/// Stelle des Befehls (US-Adresse), erstes Byte, alter Wert, neuer Wert (der vorwärts).
const SPEEDS: [(u32, u8, i32, i32); 6] = [
    (0x444664, 0xbf, 0x10000, 0x18000), (0x44467c, 0xbf, -0x10000, -0x18000), // zu Fuß
    (0x442884, 0xb9, 0x2000, 0x6666), (0x442890, 0xb9, -0x2000, -0x6666), // schwebend
    (0x44286c, 0xb9, 0x1000, 0x3333), (0x442878, 0xb9, -0x1000, -0x3333), // schwebend, Aktionstaste gehalten
];

pub unsafe fn install() {
    for (us, op, old, _) in SPEEDS {
        if rd::<u8>(at(us)) != op || rd::<i32>(at(us) + 1) != old {
            crate::log!("Seitwärtstempo bei 0x{us:x} nicht erkannt: unverändert");
            return;
        }
    }
    for (us, _, _, speed) in SPEEDS { wr(at(us) + 1, speed); }
}
