//! Herauszoomen mit dem Mausrad, zu jeder Kameraperspektive des Spiels dazu. Nur während ein Bild
//! gezeichnet wird, steht die Kamera weiter hinten auf ihrer Blicklinie; für die Spiellogik bleibt
//! sie, wo sie ist. Bei zwei Spielern gilt es für Spieler 1, der die Maus hat.

use crate::{mem::*, native::seconds};
use std::sync::atomic::{AtomicI32, Ordering::Relaxed};

/// So viel weiter weg höchstens: das Spiel zeichnet nur 5x5 Weltfelder um die Bildmitte.
const MOST: f32 = 2.2;
const NOTCH: f32 = 1.12;
const CAMERA_SIZE: usize = 0x88;

static CAMERA_AT: Addr = Addr::new(0x511f48);
static PLAYER: Addr = Addr::new(0x511fd0);
static NET: Addr = Addr::new(0x511fa0);
static SPECIAL: Addr = Addr::new(0x511c08);
static SELECT_CAMERA: Addr = Addr::new(0x4348e0);
static SET_POSITION: Addr = Addr::new(0x4346d0);
static VISIBLE: Addr = Addr::new(0x452880);
static START: Addr = Addr::new(0x426eb0);
static END: Addr = Addr::new(0x4114c0);

static mut KEPT: [u8; CAMERA_SIZE] = [0; CAMERA_SIZE];
static mut MOVED: usize = 0;
static WHEEL: AtomicI32 = AtomicI32::new(0);
static mut TARGET: f32 = 1.0;
static mut NOW: f32 = 1.0;
static mut LAST: f64 = 0.0;

/// Raddrehung, 120 je Raste, vorwärts positiv (näher heran).
pub fn wheel(turn: i32) {
    WHEEL.fetch_add(turn, Relaxed);
}

pub unsafe fn report() -> String {
    format!("Zoom {NOW:.2}")
}

/// Der Ablauf mit zwei Ansichten; den mit einer lenkt `smooth` um.
pub unsafe fn install() {
    let calls = [(0x4078fa, 0x452880, visible as usize), (0x407992, 0x426eb0, start as usize), (0x407aef, 0x4114c0, end as usize)];
    if let Err(at) = redirect(&calls) { log!("Bildablauf für zwei bei 0x{at:x} nicht erkannt: dort kein Zoom"); }
}

unsafe extern "C" fn visible(view: i32, player: usize, record: usize) {
    func!(SELECT_CAMERA.at(), fn(i32))(rd::<i8>(rd::<usize>(player + 0xac) + 0xac) as i32);
    apply();
    func!(VISIBLE.at(), fn(i32, usize, usize))(view, player, record);
    undo();
}

unsafe extern "C" fn start() {
    apply();
    func!(START.at(), fn())();
}

unsafe extern "C" fn end(view: i32) {
    func!(END.at(), fn(i32))(view);
    undo();
}

/// Einmal je Bild: folgt dem Rad, weich.
pub unsafe fn frame() {
    let turn = WHEEL.swap(0, Relaxed);
    if turn != 0 { TARGET = (TARGET * NOTCH.powf(-turn as f32 / 120.0)).clamp(1.0, MOST); }
    let now = seconds();
    let dt = ((now - LAST) as f32).min(0.1);
    LAST = now;
    NOW += (TARGET - NOW) * (1.0 - (-dt * 12.0).exp());
    if (TARGET - NOW).abs() < 0.002 { NOW = TARGET; }
}

/// Stellt die gewählte Kamera zurück; `undo` macht es rückgängig.
pub unsafe fn apply() {
    let (camera, actor): (usize, usize) = (CAMERA_AT.rd(), PLAYER.rd());
    if NOW <= 1.0 || MOVED != 0 || camera == 0 || actor == 0 || NET.rd::<i32>() >= 0 { return; }
    let data: usize = rd(actor + 0xac);
    // Kamerafahrten der Mission und die große Karte bleiben, wie sie sind
    if SPECIAL.rd::<usize>() != 0 || rd::<i8>(data + 0x311) > 0 || rd::<u8>(data + 0x310) != 0 { return; }
    let (at, robot, ahead): ([i32; 3], [i32; 3], [i32; 3]) = (rd(camera), rd(actor + 0x50), rd(camera + 0x70));
    let far: f64 = (0..3).map(|i| (at[i] as f64 - robot[i] as f64).powi(2)).sum();
    let back = far.sqrt() * (NOW - 1.0) as f64 / 65536.0;
    KEPT = rd(camera);
    MOVED = camera;
    let to: [i32; 3] = std::array::from_fn(|i| at[i].wrapping_sub((ahead[i] as f64 * back) as i32));
    func!(SET_POSITION.at(), fn(*const i32))(to.as_ptr());
}

pub unsafe fn undo() {
    if MOVED == 0 { return; }
    wr(MOVED, KEPT);
    MOVED = 0;
}
