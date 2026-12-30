//! Verbindet die Importe des Spiels: die meisten gehen direkt an Windows, die in `ours` an uns.
//! FC_TRACE=1 schreibt jeden Aufruf ins Log.

use crate::{mem::*, native::*, *};
use std::path::PathBuf;

const GLIDE_MODULE: H = 0x0f1de000;

const QUIET: [&str; 19] = ["EnterCriticalSection", "LeaveCriticalSection", "TlsGetValue", "GetLastError", "SetLastError",
    "HeapAlloc", "HeapFree", "QueryPerformanceCounter", "timeGetTime", "GetTickCount", "GetAsyncKeyState", "PeekMessageA", "ReadFile",
    "SetFilePointer", "Sleep", "SleepEx", "InterlockedIncrement", "InterlockedDecrement", "WaitForSingleObject"];

fn ours(name: &str) -> Option<usize> {
    Some(match name {
        "GetModuleHandleA" => module_handle as usize,
        "GetModuleFileNameA" => module_file_name as usize,
        "GetCommandLineA" => command_line as usize,
        "LoadLibraryA" => load_library as usize,
        "FreeLibrary" => free_library as usize,
        "GetProcAddress" => proc_address as usize,
        "ExitProcess" => exit_process as usize,
        "TerminateProcess" => terminate_process as usize,
        "OutputDebugStringA" => debug_string as usize,
        "CreateFileA" => create_file as usize,
        "GetLogicalDrives" => logical_drives as usize,
        "GetDriveTypeA" => drive_type as usize,
        "GetVolumeInformationA" => volume_information as usize,
        "HeapAlloc" => heap_alloc as usize,
        "GlobalAlloc" => global_alloc as usize,
        "CreateThread" => create_thread as usize,
        "GetAsyncKeyState" => key_state as usize,
        "CreateWindowExA" => window::create as usize,
        "GetActiveWindow" => window::active as usize,
        "IsIconic" => window::iconic as usize,
        "SetWindowPos" => window::set_pos as usize,
        "SetWindowLongA" => window::set_long as usize,
        "GetClientRect" => window::client_rect as usize,
        "ClientToScreen" => window::to_screen as usize,
        "SetCursorPos" => window::cursor_pos as usize,
        "GetDC" => window::dc as usize,
        "DialogBoxParamA" => window::dialog as usize,
        "MessageBoxA" => message_box as usize,
        "PeekMessageA" => peek_message as usize,
        "GetMessageA" => get_message as usize,
        "CoCreateInstance" => create_instance as usize,
        "RegOpenKeyExA" => registry::open_key as usize,
        "RegCreateKeyExA" => registry::create_key as usize,
        "RegCloseKey" => registry::close_key as usize,
        "RegFlushKey" => registry::flush_key as usize,
        "RegQueryValueExA" => registry::query_value as usize,
        "RegSetValueExA" => registry::set_value as usize,
        "DirectDrawCreate" => ddraw::create as usize,
        "DirectDrawEnumerateA" => ddraw::enumerate as usize,
        _ => return None,
    })
}

/// `by`: der Name oder die Nummer, wie Windows sie haben will.
pub unsafe fn resolve(dll: &str, name: &str, by: usize) -> Result<usize, String> {
    let f = ours(name).unwrap_or_else(|| GetProcAddress(LoadLibraryA(format!("{dll}\0").as_ptr()), by));
    if f == 0 { return Err(format!("{dll}: {name} fehlt")); }
    let trace = env("FC_TRACE").is_some_and(|t| t == "1") && !QUIET.contains(&name) && name != "RtlUnwind";
    Ok(if trace { tracer(name, f) } else { f })
}

static mut TRACED: Vec<String> = vec![];

/// Ein kleines Stück Maschinencode, das den Aufruf meldet und dann weiterspringt.
unsafe fn tracer(name: &str, target: usize) -> usize {
    let c = code(32);
    TRACED.push(name.into());
    slice::<u8>(c, 7).copy_from_slice(&[0x60, 0x8d, 0x44, 0x24, 0x20, 0x50, 0x68]); // pushad; lea eax, [esp+32]; push eax; push id
    wr(c + 7, TRACED.len() as i32 - 1);
    wr(c + 11, 0xe8u8); // call on_trace
    wr(c + 12, (on_trace as usize).wrapping_sub(c + 16));
    wr(c + 16, 0x61u8); // popad
    jump(c + 17, target);
    c
}

unsafe extern "system" fn on_trace(id: i32, sp: *const [u32; 5]) {
    let e = GetLastError();
    let [from, a, b, c, d] = *sp;
    log!("  {}({a:x}, {b:x}, {c:x}, {d:x}) von {from:x}", TRACED[id as usize]);
    SetLastError(e);
}

// ---- Hilfen ------------------------------------------------------------------------------------

unsafe fn put(buf: *mut u8, s: &str, size: i32) -> i32 {
    if buf.is_null() || size <= 0 { return 0; }
    let n = s.len().min(size as usize - 1);
    std::ptr::copy_nonoverlapping(s.as_ptr(), buf, n);
    *buf.add(n) = 0;
    n as i32
}

/// Ein Pfad des Spiels ("D:\FCopLAPD\Missions\x.mis") im Spielordner. Was die CD im obersten
/// Ordner hat (Video), liegt neben dem Spielordner.
pub fn host_path(p: &str) -> PathBuf {
    if p.starts_with(r"\\.\") { return p.into(); }
    let p = if p.as_bytes().get(1) == Some(&b':') { &p[2..] } else { p };
    let p = p.trim_start_matches(['\\', '/']);
    let p = match p.get(..9) { Some(s) if s.eq_ignore_ascii_case(r"FCopLAPD\") => &p[9..], _ => p };
    let own = game::dir().join(p);
    let up = game::dir().parent().unwrap_or(game::dir()).join(p);
    if !own.is_file() && up.is_file() { up } else { own }
}

// ---- Die Funktionen ----------------------------------------------------------------------------

unsafe extern "system" fn module_handle(name: *const u8) -> H {
    if name.is_null() { image::BASE } else { GetModuleHandleA(name) }
}

const FILE_NAME: &str = "C:\\FCopLAPD\\FCopLAPD.exe\0";

unsafe extern "system" fn module_file_name(_module: H, buf: *mut u8, size: i32) -> i32 {
    put(buf, FILE_NAME.trim_end_matches('\0'), size)
}

unsafe extern "system" fn command_line() -> *const u8 {
    FILE_NAME.as_ptr()
}

unsafe extern "system" fn load_library(name: *const u8) -> H {
    let s = text(name);
    log!("LoadLibraryA({s})");
    if s.eq_ignore_ascii_case("glide2x.dll") { GLIDE_MODULE } else { LoadLibraryA(name) }
}

unsafe extern "system" fn free_library(module: H) -> i32 {
    if module == GLIDE_MODULE { 1 } else { FreeLibrary(module) }
}

unsafe extern "system" fn proc_address(module: H, name: usize) -> usize {
    if module == GLIDE_MODULE { glide::function(&text(name as *const u8)) } else { GetProcAddress(module, name) }
}

unsafe extern "system" fn exit_process(code: u32) {
    game::exit(code);
}

unsafe extern "system" fn terminate_process(_process: H, code: u32) -> i32 {
    game::exit(code);
    1
}

unsafe extern "system" fn debug_string(s: *const u8) {
    log!("Spiel: {}", text(s).trim_end());
}

unsafe extern "system" fn create_file(name: *const u8, access: u32, share: u32, _sa: H, disp: u32, flags: u32, template: H) -> isize {
    let name = text(name);
    let path = wide(&host_path(&name).to_string_lossy());
    let h = CreateFileW(path.as_ptr(), access, share, 0, disp, flags, template);
    let e = GetLastError();
    if h == -1 { log!("Datei fehlt: {name} ({e})"); }
    SetLastError(e);
    h
}

// Speicher ist immer mit Nullen gefüllt: unter Windows 98 war er das meist, und das Spiel verlässt
// sich stellenweise darauf.

unsafe extern "system" fn heap_alloc(heap: H, flags: u32, size: usize) -> usize {
    HeapAlloc(heap, flags | 8, size)
}

unsafe extern "system" fn global_alloc(flags: u32, size: usize) -> usize {
    GlobalAlloc(flags | 0x40, size)
}

unsafe extern "system" fn create_thread(sa: H, stack: usize, start: usize, arg: usize, flags: u32, id: *mut u32) -> H {
    let mut own = 0;
    let h = CreateThread(sa, stack, start, arg, flags | 4, &mut own);
    if !id.is_null() { *id = own; }
    if h == 0 { return 0; }
    SetThreadAffinityMask(h, game::CORE);
    if flags & 4 == 0 { ResumeThread(h); }
    h
}

/// In der Mission zählen Tasten und Mausknöpfe nur, wenn das Spiel vorne ist.
unsafe extern "system" fn key_state(key: i32) -> i32 {
    if controls::down(key) { 0x8000 } else { 0 }
}

pub unsafe fn key_down(key: i32) -> bool {
    if testing::ACTIVE { return testing::held(key); }
    (!mouse::in_mission() || window::front()) && GetAsyncKeyState(key) < 0
}

// Das Spiel sucht seine CD: Laufwerk D: ist immer eine.

unsafe extern "system" fn logical_drives() -> u32 {
    1 << 2 | 1 << 3
}

unsafe fn drive(root: *const u8) -> u8 {
    if root.is_null() { b'C' } else { *root & 0xdf }
}

unsafe extern "system" fn drive_type(root: *const u8) -> u32 {
    match drive(root) { b'C' => 3, b'D' => 5, _ => 1 }
}

unsafe extern "system" fn volume_information(root: *const u8, name: *mut u8, name_size: i32, serial: *mut u32, max_part: *mut u32, flags: *mut u32, fs: *mut u8, fs_size: i32) -> i32 {
    let cd = drive(root) == b'D';
    put(name, if cd { "FCOP_CD" } else { "SYSTEM" }, name_size);
    if !serial.is_null() { *serial = 0x19980001; }
    if !max_part.is_null() { *max_part = 255; }
    if !flags.is_null() { *flags = 0; }
    put(fs, if cd { "CDFS" } else { "FAT32" }, fs_size);
    1
}

unsafe extern "system" fn message_box(hwnd: H, body: *const u8, title: *const u8, kind: u32) -> i32 {
    let (body, title) = (text(body), text(title));
    log!("Meldung des Spiels: {title}: {body}");
    if std::mem::take(&mut save_page::SILENT) { return 1; }
    // im Test ohne Rückfrage weiter: Ja, sonst OK
    if env("FC_BATCH").is_some() { return if matches!(kind & 15, 3 | 4) { 6 } else { 1 }; }
    MessageBoxW(hwnd, wide(&body).as_ptr(), wide(&title).as_ptr(), kind)
}

unsafe extern "system" fn peek_message(m: *mut Msg, hwnd: H, lo: u32, hi: u32, remove: u32) -> i32 {
    ddraw::show_pending();
    PeekMessageA(m, hwnd, lo, hi, remove)
}

unsafe extern "system" fn get_message(m: *mut Msg, hwnd: H, lo: u32, hi: u32) -> i32 {
    ddraw::show_pending();
    GetMessageA(m, hwnd, lo, hi)
}

/// Videos (DirectShow); Netzwerk (DirectPlay) ist noch nicht vorhanden.
unsafe extern "system" fn create_instance(cls: *const [u32; 4], outer: usize, context: u32, iid: *const [u32; 4], result: *mut usize) -> i32 {
    if *cls == movie::FILTER_GRAPH { return movie::create(cls, outer, context, iid, result); }
    log!("CoCreateInstance({:08x}) nicht vorhanden", (*cls)[0]);
    *result = 0;
    0x80040154u32 as i32
}
