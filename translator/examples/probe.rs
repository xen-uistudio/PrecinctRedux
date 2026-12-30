//! Prüft den Übersetzer an der echten EXE: `cargo run --release --example probe -- <FCopLAPD.exe> [Zwischenspeicher]`.
//! Übersetzt alles, führt `random` des Spiels aus und lenkt eine Aufrufstelle um.

use std::time::Instant;
use translator::{discover::*, image::*, jit::*, rt::*, smc::Smc, ver};

const STACK: u32 = 0x40_0000;
const BACK: u32 = 0x7ffe_0000;
/// `FUN_0044a5b0` wird bei 0x434d67 gerufen; die Radarscheibe unseres HUDs hängt dort.
const CALL: u32 = 0x434d67;
/// Eine Adresse außerhalb des Spiels: was dort hingelenkt wird, landet bei uns.
const OURS: u32 = 0x7f00_0000;

fn main() {
    let mut args = std::env::args().skip(1);
    let img = Image::load(std::path::Path::new(&args.next().expect("Pfad zu FCopLAPD.exe"))).unwrap();
    let cache = args.next().map(std::path::PathBuf::from);
    let mem = Memory::reserve_fixed();
    if mem.base as usize == FIXED_BASE {
        translator::lift::FIXED_BASE.store(mem.base as u64, std::sync::atomic::Ordering::Relaxed);
    }
    let t = Instant::now();
    let mut code = Code::new(&img);
    let prog = Program::build(&mut code, &load_functions());
    let site = ver::at(CALL);
    let smc = Smc::find(&prog, &mut code, &[site]);
    let c = compile_cached(&prog, &smc, &mut code, &[], cache.as_deref().map(|p| (p, [7; 32])));
    let s = &c.stats;
    println!("{} Funktionen, vollständig {}, {} Befehle, fehlend {:?}, gescheitert {}, aus Speicher {}, {} ms", s.functions, s.complete, s.instructions, s.missing, s.failed.len(), s.cached, t.elapsed().as_millis());

    for f in prog.fns.values() {
        for &a in f.ins.iter().filter(|&&a| code.at(a).is_some_and(|i| i.mnemonic() == iced_x86::Mnemonic::Daa)) {
            println!("nicht übersetzt: {a:#x}, letzte Befehle davor {:x?}", f.ins.iter().filter(|&&b| b < a).rev().take(4).collect::<Vec<_>>());
        }
    }

    for s in &img.sections {
        let n = s.vsize.max(s.rsize);
        mem.map(s.va, s.va + n);
        mem.slice(s.va, n as usize).copy_from_slice(&img.read(s.va, n as usize).unwrap());
    }
    mem.map(STACK - 0x10_0000, STACK);
    let mut cpu = Cpu::new(&mem);
    let mut call = |addr: u32| {
        cpu.r[ESP] = STACK - 0x100;
        mem.wr32(cpu.r[ESP], BACK);
        c.call(&mut cpu, addr);
        cpu.r[EAX]
    };
    let random = ver::at(0x43fe30);
    // die Tabelle füllen und mit derselben Rechnung in Rust vergleichen
    let (index, table) = (ver::at(0x50e370), ver::at(0x4a2b08));
    let mut own: Vec<u32> = (0..23u32).map(|k| (k + 1).wrapping_mul(0x9e37_79b9)).collect();
    for (k, v) in own.iter().enumerate() { mem.wr32(table + 4 * k as u32, *v); }
    mem.wr32(index, 19);
    let mut at = 19i32;
    for n in 0..1000 {
        at -= 1;
        let mut other = at + 3;
        if at < 0 { at = 19 } else if other > 19 { other -= 20 }
        own[at as usize] = own[at as usize].wrapping_add(own[other as usize]);
        assert_eq!(call(random), own[at as usize], "Zufallszahl {n}");
    }
    println!("random bei {random:#x}: 1000 Werte stimmen, zuletzt {:#x}", own[at as usize]);
    let t = Instant::now();
    for _ in 0..10_000_000 { call(random); }
    println!("10 Millionen Aufrufe: {} ms", t.elapsed().as_millis());

    // Aufrufstelle umlenken wie `redirect` unter Windows
    let owner = prog.fns.iter().find(|(_, f)| f.ins.contains(&site)).map(|(a, _)| *a).unwrap();
    let before = site.wrapping_add(5).wrapping_add(mem.rd32(site + 1));
    mem.wr32(site + 1, OURS.wrapping_sub(site + 5));
    println!("Aufrufstelle {site:#x} in Funktion {owner:#x}: Ziel {before:#x} (erwartet {:#x}) -> {OURS:#x}", ver::at(0x44a5b0));
}
