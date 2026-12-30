//! precinctredux.log im Spielordner.

use crate::native::{GetLocalTime, SystemTime};
use std::{fs::File, io::Write, path::Path, sync::Mutex};

static FILE: Mutex<Option<File>> = Mutex::new(None);

pub fn open(path: &Path) {
    *FILE.lock().unwrap() = File::create(path).ok();
}

pub fn write(text: &str) {
    if let Some(f) = FILE.lock().unwrap().as_mut() {
        let mut t = SystemTime::default();
        unsafe { GetLocalTime(&mut t) };
        let _ = writeln!(f, "{:02}:{:02}:{:02}.{:03} {text}", t.hour, t.minute, t.second, t.ms);
    }
}

#[macro_export]
macro_rules! log { ($($a:tt)*) => { $crate::log::write(&format!($($a)*)) }; }
