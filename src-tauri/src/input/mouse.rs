//! Drehen mit der Maus. Ein eigener Thread sammelt die Rohbewegung der Maus; angewendet wird sie im
//! Spielthread beim Bildwechsel auf die Blickrichtung des Roboters (12 Bit, 4096 = 360 Grad).

use crate::{mem::*, native::*, *};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

static STATE: Addr = Addr::new(0x511fb8);
static PLAYERS: Addr = Addr::new(0x511fd0);
static NET: Addr = Addr::new(0x511fa0);
static TIME: Addr = Addr::new(0x511ee4);
static MOVED: AtomicI32 = AtomicI32::new(0);
static mut REST: f64 = 0.0;
static mut STEERING: bool = false;

pub fn start() {
    std::thread::spawn(|| unsafe { pump() });
}

pub unsafe fn in_mission() -> bool {
    STATE.rd::<i32>() == 4
}

/// Pause: das letzte Bild der Mission bleibt stehen.
pub unsafe fn paused() -> bool {
    STATE.rd::<i32>() == 8
}

unsafe fn pump() {
    let w = CreateWindowExW(0, wide("STATIC").as_ptr(), wide("").as_ptr(), 0, 0, 0, 0, 0, -3isize as H /* HWND_MESSAGE */, 0, 0, 0);
    let d = RawDevice { page: 1, usage: 2, flags: 0x100 /* RIDEV_INPUTSINK */, target: w };
    if RegisterRawInputDevices(&d, 1, size_of::<RawDevice>() as u32) == 0 { log!("Maus: keine Rohdaten"); }
    let mut m = Msg::default();
    // RAWINPUT (32 Bit): 16 Byte Kopf, dann RAWMOUSE
    let mut buf = [0u32; 64];
    while GetMessageA(&mut m, 0, 0, 0) > 0 {
        let mut n = 256;
        if m.id == 0xff && (1..256).contains(&GetRawInputData(m.l, 0x10000003, buf.as_mut_ptr().cast(), &mut n, 16)) && buf[0] == 0 && buf[4] & 1 == 0 && !testing::ACTIVE && in_mission() {
            turn(buf[7] as i32);
            // usButtonFlags: Rad; die Drehung steht in usButtonData
            if buf[5] & 0x400 != 0 && window::front() { zoom::wheel((buf[5] >> 16) as i16 as i32); }
        }
        DispatchMessageA(&m);
    }
}

pub fn turn(dx: i32) {
    MOVED.fetch_add(dx, Relaxed);
}

/// Einmal je Bild im Spielthread.
pub unsafe fn frame() {
    let moved = MOVED.swap(0, Relaxed);
    let on = in_mission() && (testing::ACTIVE || window::front());
    if on != STEERING {
        STEERING = on;
        REST = 0.0;
        log!("{}", if on { "Maus steuert den Roboter" } else { "Maus frei" });
        if on { controls::install(); } else { ClipCursor(std::ptr::null()); }
    }
    if !on { return; }
    if !testing::ACTIVE { hold(); }
    let actor: usize = PLAYERS.rd();
    if actor == 0 || NET.rd::<i32>() >= 0 { return; }
    if testing::report_due() {
        log!("{}; {}; Tiefe {}/{}; {}; Zwischenbilder {}, spät {}, Spielzeit {}; Roboter: x={:.2} z={:.2} Winkel={}", cheats::report(), zoom::report(),
            depth::HITS, depth::HITS + depth::MISSES, glide::cost(), smooth::PICTURES, smooth::LATE, TIME.rd::<i32>(),
            rd::<i32>(actor + 0x50) as f64 / 4096.0, rd::<i32>(actor + 0x58) as f64 / 4096.0, rd::<u16>(actor + 0xb0) & 0xfff);
    }
    REST += moved as f64 * settings::MOUSE_SPEED as f64 / 100.0; // 100 %: ein Winkelschritt je Mauspunkt
    let step = REST as i32;
    REST -= step as f64;
    let heading = rd::<u16>(actor + 0xb0) as i32;
    wr(actor + 0xb0, (heading + step & 0xfff) as u16);
}

/// Hält den Mauszeiger im Fenster, damit Klicks dort bleiben.
unsafe fn hold() {
    let c = client(game::WINDOW);
    let mut p = Point::default();
    ClientToScreen(game::WINDOW, &mut p);
    ClipCursor(&Rect { l: p.x, t: p.y, r: p.x + c.r, b: p.y + c.b });
}
