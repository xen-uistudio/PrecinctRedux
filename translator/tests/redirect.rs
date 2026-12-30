//! Eine Aufrufstelle zur Laufzeit umlenken: auf eine andere Funktion des Spiels und auf unsere
//! eigene, die das Original selbst wieder ruft. Braucht keine Spieldateien.

mod common;

use common::{Guest, Snippet, TEXT};
use iced_x86::IcedError;
use iced_x86::code_asm::*;
use translator::rt::{Cpu, EAX, ESP, Event, run, set_handler};

const OURS: u32 = 0x7f00_0000;

/// f(x) = g(x) + 1; g liegt bei TEXT + 16, h bei TEXT + 32
fn f(a: &mut CodeAssembler) -> Result<(), IcedError> {
    a.push(dword_ptr(esp + 4))?;
    a.call((TEXT + 16) as u64)?;
    a.add(esp, 4)?;
    a.inc(eax)?;
    a.ret()
}
fn g(a: &mut CodeAssembler) -> Result<(), IcedError> {
    a.mov(eax, dword_ptr(esp + 4))?;
    a.add(eax, eax)?;
    a.ret()
}
fn h(a: &mut CodeAssembler) -> Result<(), IcedError> {
    a.mov(eax, dword_ptr(esp + 4))?;
    a.add(eax, 100)?;
    a.ret()
}

/// Unser Ersatz: 1000 + g(x), gerufen wie das Original (cdecl).
fn ours(c: &mut Cpu, e: Event) {
    assert_eq!(e, Event::Foreign(OURS));
    let read = |a: u32| unsafe { (c.mem.add(a as usize) as *const u32).read_unaligned() };
    let x = read(c.r[ESP] + 4);
    let top = c.r[ESP];
    c.r[ESP] = top - 8;
    unsafe {
        (c.mem.add(top as usize - 4) as *mut u32).write_unaligned(x);
        (c.mem.add(top as usize - 8) as *mut u32).write_unaligned(0x7ffe_0000);
    }
    run(c, TEXT + 16);
    c.r[EAX] += 1000;
    c.r[ESP] = top + 4; // die Rücksprungadresse nehmen wir herunter
}

#[test]
fn redirect() {
    let site = TEXT + 4;
    let code: [(&str, Snippet); 3] = [("f", f), ("g", g), ("h", h)];
    let guest = Guest::with_calls(&code, &[site]);
    let to = |t: u32| guest.mem.wr32(site + 1, t.wrapping_sub(site + 5));
    let call = |x: u32| guest.call(0, &[x]).r[EAX];
    assert_eq!(guest.mem.rd8(site), 0xe8);
    assert_eq!(call(5), 11);
    to(TEXT + 32);
    assert_eq!(call(5), 106);
    set_handler(ours);
    to(OURS);
    assert_eq!(call(5), 1011);
    to(TEXT + 16);
    assert_eq!(call(5), 11);
}
