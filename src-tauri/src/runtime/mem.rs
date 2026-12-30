//! Zugriff auf den Speicher des Spiels: Adressen, Werte, Funktionen und Umleitungen.

use crate::{image, native::*};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

/// Eine Adresse der US-Version; `at` ist ihr Platz in der geladenen.
pub struct Addr(u32, AtomicUsize);

impl Addr {
    pub const fn new(us: u32) -> Self {
        Addr(us, AtomicUsize::new(0))
    }
    pub fn at(&self) -> usize {
        match self.1.load(Relaxed) {
            0 => {
                let a = image::at(self.0);
                self.1.store(a, Relaxed);
                a
            }
            a => a,
        }
    }
    pub unsafe fn rd<T: Copy>(&self) -> T {
        rd(self.at())
    }
    pub unsafe fn wr<T>(&self, v: T) {
        wr(self.at(), v)
    }
}

pub unsafe fn rd<T: Copy>(at: usize) -> T {
    (at as *const T).read_unaligned()
}
pub unsafe fn wr<T>(at: usize, v: T) {
    (at as *mut T).write_unaligned(v)
}

/// Ein Stück Speicher als veränderlicher Bereich.
pub unsafe fn slice<'a, T>(at: usize, n: usize) -> &'a mut [T] {
    std::slice::from_raw_parts_mut(at as *mut T, n)
}

/// Die Funktion an einer Adresse, im Aufrufstil des Spiels (cdecl).
#[macro_export]
macro_rules! func {
    ($at:expr, fn($($t:ty),*) $(-> $r:ty)?) => {
        std::mem::transmute::<usize, unsafe extern "C" fn($($t),*) $(-> $r)?>($at)
    };
}

/// Ausführbarer Speicher für kleine Stücke Maschinencode.
pub unsafe fn code(size: usize) -> usize {
    VirtualAlloc(0, size, MEM_COMMIT | MEM_RESERVE, PAGE_RWX)
}

pub unsafe fn jump(at: usize, to: usize) {
    wr(at, 0xe9u8);
    wr(at + 1, to.wrapping_sub(at + 5) as i32);
}

/// Lenkt eine Funktion um, deren erste Befehle 6 Byte lang sind; liefert das Original.
pub unsafe fn detour(f: usize, to: usize) -> usize {
    let t = code(32);
    std::ptr::copy_nonoverlapping(f as *const u8, t as *mut u8, 6);
    jump(t + 6, f + 6);
    jump(f, to);
    t
}

/// Eine Aufrufstelle, die dort gerufene Funktion (beides US-Adressen) und unser Ersatz.
pub type Call = (u32, u32, usize);

/// Lenkt Aufrufe zu uns um: alle oder, wenn einer nicht zu erkennen ist, keinen.
pub unsafe fn redirect(calls: &[Call]) -> Result<(), u32> {
    for &(us, to, _) in calls {
        let p = image::at(us);
        if rd::<u8>(p) != 0xe8 || (p + 5).wrapping_add_signed(rd::<i32>(p + 1) as isize) != image::at(to) {
            return Err(us);
        }
    }
    for &(us, _, our) in calls {
        let p = image::at(us);
        wr(p + 1, our.wrapping_sub(p + 5) as i32);
    }
    Ok(())
}
