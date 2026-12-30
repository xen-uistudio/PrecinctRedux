//! Startet uns ein zweites Mal als Spielprozess. Der Umweg ist nötig, weil der Spielcode fest an
//! die Adresse 0x400000 gehört: sie wird im neuen Prozess reserviert, bevor dort Windows etwas
//! anderes hinlegen kann.

use crate::{image, lang::tr, native::*};
use std::{ffi::OsStr, os::windows::ffi::OsStrExt, path::{Path, PathBuf}};

fn wide_os(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain([0]).collect()
}

/// game_files\FCopLAPD neben dem Programm oder in einem Ordner darüber.
pub fn find_game() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    exe.ancestors().skip(1).map(|d| d.join("game_files").join("FCopLAPD")).find(|p| p.join("FCopLAPD.exe").is_file())
}

/// Ein angehaltener Spielprozess mit reserviertem Speicher. Windows legt Stapel und Umgebung bei
/// jedem Start woanders hin, manchmal genau in unseren Bereich: dann der nächste Versuch.
unsafe fn reserve(dir: &Path, host: H) -> Option<ProcessInfo> {
    let exe = std::env::current_exe().ok()?;
    let (app, folder) = (wide_os(exe.as_os_str()), wide_os(dir.as_os_str()));
    for _ in 0..40 {
        let mut cmd = wide_os(OsStr::new(&format!("\"{}\" --game \"{}\" {host}", exe.display(), dir.display())));
        let mut si: StartupInfo = std::mem::zeroed();
        si.cb = size_of::<StartupInfo>() as u32;
        let mut pi = ProcessInfo::default();
        if CreateProcessW(app.as_ptr(), cmd.as_mut_ptr(), 0, 0, 0, 4 /* CREATE_SUSPENDED */, 0, folder.as_ptr(), &si, &mut pi) == 0 {
            return None;
        }
        if VirtualAllocEx(pi.process, image::BASE, image::SIZE, MEM_RESERVE, PAGE_RWX) != 0 {
            return Some(pi);
        }
        stop(pi);
    }
    None
}

unsafe fn stop(pi: ProcessInfo) {
    TerminateProcess(pi.process, 1);
    CloseHandle(pi.thread);
    CloseHandle(pi.process);
}

/// Verschwindet dieser Prozess, dann auch das Spiel.
unsafe fn tie(process: H) {
    static JOB: std::sync::OnceLock<H> = std::sync::OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(0, std::ptr::null());
        let mut info = [0u32; 28]; // JOBOBJECT_EXTENDED_LIMIT_INFORMATION
        info[4] = 0x2000; // KILL_ON_JOB_CLOSE
        SetInformationJobObject(job, 9, info.as_ptr(), 112);
        job
    });
    AssignProcessToJobObject(job, process);
}

/// Startet das Spiel im Fenster `host` (0: in einem eigenen) und wartet, bis es zu Ende ist.
pub fn play(dir: &Path, host: H) -> Result<u32, String> {
    image::identify(&dir.join("FCopLAPD.exe"))?;
    let dir = std::path::absolute(dir).map_err(|e| e.to_string())?;
    unsafe {
        let pi = reserve(&dir, host).ok_or(tr("Der Spielprozess ließ sich nicht starten: der Speicher bei 0x400000 ist belegt. Ein Neustart von Windows hilft."))?;
        tie(pi.process);
        ResumeThread(pi.thread);
        WaitForSingleObject(pi.process, u32::MAX);
        let mut code = 0;
        GetExitCodeProcess(pi.process, &mut code);
        CloseHandle(pi.thread);
        CloseHandle(pi.process);
        Ok(code)
    }
}

/// Prüft 60 Mal, ob der Speicher reserviert werden kann. Rückgabe: Zahl der Fehlschläge.
pub fn check() -> i32 {
    let dir = std::env::temp_dir();
    (0..60).filter(|_| unsafe { reserve(&dir, 0).map(|pi| stop(pi)).is_none() }).count() as i32
}

pub fn fail(text: &str) -> i32 {
    crate::log::write(text);
    if env("FC_BATCH").is_none() {
        unsafe { MessageBoxW(0, wide(text).as_ptr(), wide("Precinct Redux").as_ptr(), 0x10) };
    }
    1
}
