//! Übersetzt den 32-Bit-Code von FCopLAPD.exe in Code für den eigenen Prozessor (iced-x86 liest
//! ihn, Cranelift erzeugt den neuen). Zeiger des Spiels bleiben 32 Bit breit und gelten in einem
//! eigenen Adressraum von 4 GB.
//!
//! Übernommen aus future_rust_cop von RadiatorTwo (MIT, siehe third_party/future_rust_cop-LICENSE.txt),
//! https://github.com/RadiatorTwo/future_rust_cop, Stand 72757f2 (v0.19.0). Geändert: ohne dessen
//! Plattformschicht; `Smc::find` nimmt Aufrufstellen entgegen, deren Ziel zur Laufzeit umgelenkt wird.

pub mod discover;
pub mod image;
pub mod jit;
pub mod lift;
pub mod rt;
pub mod smc;
pub mod ver;
