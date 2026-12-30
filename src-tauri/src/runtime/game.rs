//! Der Spielprozess: lädt die EXE und springt in ihren Code.

use crate::{image, mem::*, native::*, *};
use std::path::{Path, PathBuf};

/// Ordner mit FCopLAPD.exe, febmp.bin und missions.
pub static DIR: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
/// Das Hauptfenster des Spiels.
pub static mut WINDOW: H = 0;

/// Alle Threads des Spiels auf demselben Prozessorkern: es stammt aus der Zeit mit nur einem,
/// gleichzeitig laufende Threads kennt es nicht. Deshalb kommen auch unsere eigenen Daten, die nur
/// diese Threads anfassen, ohne Sperren aus.
pub static mut CORE: usize = 1 << 2;

pub fn dir() -> &'static Path {
    DIR.get().unwrap()
}

pub fn run(folder: &Path) -> i32 {
    DIR.set(folder.into()).unwrap();
    log::open(&folder.join("precinctredux.log"));
    std::panic::set_hook(Box::new(|p| {
        start::fail(&format!("{} {p}", lang::tr("Interner Fehler:")));
    }));
    match unsafe { prepare(folder) } {
        Ok(entry) => {
            let t = std::thread::Builder::new().name("Spiel".into()).stack_size(16 << 20).spawn(move || unsafe {
                // zum Prüfen mehrerer Spiele zugleich
                if let Some(n) = env("FC_CORE").and_then(|n| n.parse::<u32>().ok()).filter(|n| *n < 32) { CORE = 1 << n; }
                SetThreadAffinityMask(GetCurrentThread(), CORE);
                CoInitializeEx(0, 2 /* ein Bereich je Thread, wie das Spiel es erwartet */);
                std::mem::transmute::<usize, extern "system" fn()>(entry)();
            });
            let _ = t.expect("Spielthread").join();
            0
        }
        Err(e) => start::fail(&e),
    }
}

unsafe fn prepare(folder: &Path) -> Result<usize, String> {
    AddVectoredExceptionHandler(1, on_exception as usize);
    registry::open(folder);
    lang::load();
    let (entry, version) = image::load(&folder.join("FCopLAPD.exe"))?;
    log!("FCopLAPD.exe geladen, Version {version}");
    SetProcessDpiAwarenessContext(-4); // echte Bildpunkte statt der von Windows hochgerechneten
    settings::load();
    controls::load();
    repair::install();
    walker::install();
    depth::install();
    wide::install();
    smooth::install();
    hud::install();
    radar::install();
    film::install();
    zoom::install();
    strafe::install();
    cheats::install();
    testing::start();
    mouse::start();
    Ok(entry)
}

pub unsafe fn exit(code: u32) {
    log!("Spiel beendet ({})", code as i32);
    registry::save();
    TerminateProcess(GetCurrentProcess(), code);
}

/// Das obere Ende des Stapels dieses Threads.
unsafe fn stack_end() -> usize {
    let end: usize;
    std::arch::asm!("mov {}, fs:[4]", out(reg) end, options(nostack, readonly, preserves_flags));
    end
}

/// Unser eigenes Programm im Speicher.
const OURS: std::ops::Range<usize> = 0x20000000..0x21000000;

/// Schreibt Abstürze im Spielcode und in unserem ins Log (greift nicht ein).
unsafe extern "system" fn on_exception(p: *const [usize; 2]) -> i32 {
    let [rec, ctx] = *p;
    let r = |o: usize| rd::<u32>(ctx + o);
    let (code, eip) = (rd::<u32>(rec), r(0xb8) as usize);
    if ((image::BASE..image::BASE + image::SIZE).contains(&eip) || OURS.contains(&eip)) && code >= 0xc0000000 {
        // nicht über das Ende des Stapels hinaus: manche Threads des Spiels haben fast nichts darauf
        let (from, end): (usize, usize) = (r(0xc4) as usize, stack_end());
        let stack: Vec<String> = (from..end.min(from + 800)).step_by(4).map(|at| rd::<u32>(at)).filter(|v| (0x401000..0x484000).contains(v) || OURS.contains(&(*v as usize))).take(14).map(|v| format!("{v:x}")).collect();
        let access = if rd::<u32>(rec + 16) > 1 { rd::<u32>(rec + 24) } else { 0 };
        log!("Ausnahme {code:08x} bei {eip:x} (Zugriff {access:x}) eax={:x} ecx={:x} edx={:x} ebx={:x} esi={:x} edi={:x} ebp={:x} Stapel: {}",
            r(0xb0), r(0xac), r(0xa8), r(0xa4), r(0xa0), r(0x9c), r(0xb4), stack.join(" "));
    }
    0
}
