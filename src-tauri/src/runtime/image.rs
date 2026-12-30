//! Die originale FCopLAPD.exe: in den Speicher legen und ihre Importe verbinden.

use crate::{imports, lang::tr, mem::*, native::*};
use sha2::{Digest, Sha256};
use std::{path::Path, sync::OnceLock};

pub const BASE: usize = 0x400000;
pub const SIZE: usize = 0x123000;

/// Ab dieser US-Adresse gilt dieser Abstand; None: gibt es in dieser Fassung nicht.
static MAP: OnceLock<Vec<(u32, Option<i32>)>> = OnceLock::new();

/// Name der Fassung und ihre Adresstabelle.
fn version(d: &[u8]) -> Result<(&'static str, &'static str), String> {
    let sha: String = Sha256::digest(d).iter().map(|b| format!("{b:02x}")).collect();
    match sha.as_str() {
        "2dcdd1e78b99947d125712e1a159548e6f5f3929020c29af9e156314ed1c7e5e" => Ok(("US", "")),
        "bffbc4bb437d7b804b1f7f91794d77271cab68ec56474277d68b3d01536a74f4" => Ok(("Deutsch", include_str!("../../data/map-de.txt"))),
        "7dad6dfb8a33d299c3d34f8769704edb4ffd1d0c9aa5a1aed95717577f46718b" => Ok(("Französisch", include_str!("../../data/map-fr.txt"))),
        _ => Err(tr("Diese Fassung von FCopLAPD.exe wird nicht unterstützt.").into()),
    }
}

/// Erkennt die Fassung, ohne sie zu laden (für den Launcher).
pub fn identify(exe: &Path) -> Result<&'static str, String> {
    name(&std::fs::read(exe).map_err(|_| tr("FCopLAPD.exe wurde in diesem Ordner nicht gefunden.").to_string())?)
}

pub fn name(exe: &[u8]) -> Result<&'static str, String> {
    Ok(version(exe)?.0)
}

fn u32_at(d: &[u8], o: usize) -> usize {
    u32::from_le_bytes(d[o..o + 4].try_into().unwrap()) as usize
}
fn u16_at(d: &[u8], o: usize) -> usize {
    u16::from_le_bytes(d[o..o + 2].try_into().unwrap()) as usize
}

/// Lädt die EXE und liefert ihren Einsprungpunkt und den Namen der Fassung.
pub unsafe fn load(path: &Path) -> Result<(usize, &'static str), String> {
    let d = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let (name, map) = version(&d)?;
    let _ = MAP.set(
        map.lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .filter_map(|l| l.split_once(' '))
            .map(|(a, b)| (u32::from_str_radix(a, 16).unwrap(), b.trim().parse().ok()))
            .collect(),
    );
    let pe = u32_at(&d, 0x3c);
    let opt = pe + 24;
    if VirtualAlloc(BASE, SIZE, MEM_COMMIT, PAGE_RWX) != BASE {
        return Err(format!("Speicher bei 0x400000 nicht verfügbar (Fehler {})", GetLastError()));
    }
    let copy = |from: usize, to: usize, n: usize| std::ptr::copy_nonoverlapping(d[from..from + n].as_ptr(), (BASE + to) as *mut u8, n);
    copy(0, 0, u32_at(&d, opt + 60));
    let sections = opt + u16_at(&d, pe + 20);
    for i in 0..u16_at(&d, pe + 6) {
        let s = sections + 40 * i;
        let from = u32_at(&d, s + 20);
        copy(from, u32_at(&d, s + 12), u32_at(&d, s + 16).min(d.len() - from));
    }
    bind(BASE + u32_at(&d, opt + 104))?;
    Ok((BASE + u32_at(&d, opt + 16), name))
}

unsafe fn bind(mut e: usize) -> Result<(), String> {
    while rd::<u32>(e + 12) != 0 {
        let dll = text((BASE + rd::<usize>(e + 12)) as *const u8);
        let first = rd::<usize>(e);
        let mut slot = BASE + rd::<usize>(e + 16);
        let mut names = if first != 0 { BASE + first } else { slot };
        while rd::<u32>(names) != 0 {
            let n = rd::<u32>(names);
            let raw = (n & 0x7fffffff) as usize;
            let (name, by) = if n & 0x80000000 != 0 { (format!("#{raw}"), raw) } else { (text((BASE + raw + 2) as *const u8), BASE + raw + 2) };
            wr(slot, imports::resolve(&dll, &name, by)?);
            names += 4;
            slot += 4;
        }
        e += 20;
    }
    Ok(())
}

/// Alle bekannten Adressen gelten für die US-Version; hier ihr Platz in der geladenen.
pub fn at(us: u32) -> usize {
    let map = MAP.get().expect("noch keine EXE geladen");
    let delta = map.iter().take_while(|(from, _)| *from <= us).last().map_or(Some(0), |m| m.1);
    match delta {
        Some(d) => us.wrapping_add_signed(d) as usize,
        None => panic!("0x{us:x} gibt es in dieser Fassung nicht"),
    }
}
