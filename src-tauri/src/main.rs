//! Precinct Redux: Future Cop: L.A.P.D. (1998) mit Maus und Tastatur. Eine EXE, zwei Rollen: der Launcher (Tauri)
//! und, von ihm noch einmal gestartet, der Spielprozess, in dem der originale 32-Bit-Code läuft.
#![windows_subsystem = "windows"]
// Der Spielcode kennt keine Besitzer und Laufzeiten: seine Daten und unsere dazu sind globale
// Werte, die nur seine Threads anfassen, und die laufen alle auf einem Prozessorkern (game::CORE).
#![allow(static_mut_refs, clippy::missing_safety_doc, clippy::missing_transmute_annotations, clippy::precedence, function_casts_as_integer)]

#[cfg(not(all(windows, target_arch = "x86")))]
compile_error!("nur für i686-pc-windows-msvc: der originale Spielcode ist 32 Bit");

// zuerst, wegen der Makros
#[macro_use]
mod runtime;
mod cheats;
mod hud;
mod input;
mod lang;
mod launcher;
mod menu;
mod settings;
mod testing;
mod video;

// überall kurz als crate::glide, crate::mem ... erreichbar
use hud::{film, icons, radar};
use input::{controls, mouse, strafe, zoom};
use launcher::{archive, host, import, start};
use menu::{canvas, cheat_page, controls_page, main_menu, overlay, pause_menu, save_page, settings_page};
use runtime::{game, image, imports, log, mem, native, registry, repair};
use video::{ddraw, depth, gl, glide, movie, smooth, walker, wide, window};

fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let code = match args.as_slice() {
        [] => launcher::run(),
        // das letzte ist das Fenster, in das sich das Spiel setzt; 0: ein eigenes
        [a, dir, host] if a == "--game" => {
            unsafe { window::HOST = host.to_string_lossy().parse().unwrap_or(0) };
            game::run(dir.as_ref())
        }
        // ohne Launcher: aus Abbild, ZIP oder Ordner (2) in einen Ordner (3)
        [a, from, to] if a == "--import" => match import::run(from.as_ref(), to.as_ref(), &mut |_, _| {}) {
            Ok(dir) => { println!("{}", dir.display()); 0 }
            Err(e) => { println!("{e}"); 1 }
        },
        [a] if a == "--check-start" => start::check(),
        // ohne Launcher gleich ins Spiel
        [a] if a == "--play" => match start::find_game() {
            Some(dir) => play(&dir),
            None => start::fail("FCopLAPD.exe wurde nicht gefunden. Lege den Spielordner als game_files\\FCopLAPD neben das Programm."),
        },
        [dir, ..] => play(dir.as_ref()),
    };
    std::process::exit(code);
}

fn play(dir: &std::path::Path) -> i32 {
    start::play(dir, 0).map_or_else(|e| start::fail(&e), |code| code as i32)
}
