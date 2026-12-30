//! Die Windows-Funktionen, die wir selbst brauchen. Handles sind einfache Zahlen.
#![allow(non_snake_case, clippy::too_many_arguments)]

use std::ffi::c_void;

pub type H = usize;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Rect { pub l: i32, pub t: i32, pub r: i32, pub b: i32 }

impl Rect {
    pub fn w(&self) -> i32 { self.r - self.l }
    pub fn h(&self) -> i32 { self.b - self.t }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point { pub x: i32, pub y: i32 }

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Msg { pub hwnd: H, pub id: u32, pub w: usize, pub l: isize, pub time: u32, pub pt: Point }

#[repr(C)]
pub struct StartupInfo {
    pub cb: u32, pub reserved: H, pub desktop: H, pub title: H,
    pub rest: [u32; 8], pub show: [u16; 2], pub reserved2: H, pub std: [H; 3],
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct ProcessInfo { pub process: H, pub thread: H, pub pid: u32, pub tid: u32 }

#[repr(C)]
pub struct RawDevice { pub page: u16, pub usage: u16, pub flags: u32, pub target: H }

#[repr(C)]
pub struct WndClass {
    pub style: u32, pub proc_: usize, pub a: i32, pub b: i32, pub inst: H, pub icon: H, pub cursor: H, pub back: H,
    pub menu: *const u16, pub name: *const u16,
}

#[repr(C)]
pub struct Paint { pub dc: H, pub erase: i32, pub r: Rect, pub rest: [u8; 40] }

#[repr(C)]
#[derive(Default)]
pub struct SystemTime { pub year: u16, pub month: u16, pub dow: u16, pub day: u16, pub hour: u16, pub minute: u16, pub second: u16, pub ms: u16 }

pub const MEM_COMMIT: u32 = 0x1000;
pub const MEM_RESERVE: u32 = 0x2000;
pub const PAGE_RWX: u32 = 0x40;

#[link(name = "kernel32")]
extern "system" {
    pub fn CreateProcessW(app: *const u16, cmd: *mut u16, pa: H, ta: H, inherit: i32, flags: u32, env: H, dir: *const u16, si: *const StartupInfo, pi: *mut ProcessInfo) -> i32;
    pub fn VirtualAllocEx(process: H, at: usize, size: usize, kind: u32, protect: u32) -> usize;
    pub fn VirtualAlloc(at: usize, size: usize, kind: u32, protect: u32) -> usize;
    pub fn CreateJobObjectW(sa: H, name: *const u16) -> H;
    pub fn SetInformationJobObject(job: H, what: i32, info: *const u32, size: u32) -> i32;
    pub fn AssignProcessToJobObject(job: H, process: H) -> i32;
    pub fn ResumeThread(thread: H) -> u32;
    pub fn TerminateProcess(process: H, code: u32) -> i32;
    pub fn GetCurrentProcess() -> H;
    pub fn WaitForSingleObject(h: H, ms: u32) -> u32;
    pub fn GetExitCodeProcess(h: H, code: *mut u32) -> i32;
    pub fn CloseHandle(h: H) -> i32;
    pub fn GetProcAddress(module: H, name: usize) -> usize;
    pub fn AddVectoredExceptionHandler(first: u32, handler: usize) -> usize;
    pub fn CreateFileW(name: *const u16, access: u32, share: u32, sa: H, disp: u32, flags: u32, template: H) -> isize;
    pub fn GetModuleHandleA(name: *const u8) -> H;
    pub fn LoadLibraryA(name: *const u8) -> H;
    pub fn FreeLibrary(module: H) -> i32;
    pub fn HeapAlloc(heap: H, flags: u32, size: usize) -> usize;
    pub fn GlobalAlloc(flags: u32, size: usize) -> usize;
    pub fn CreateThread(sa: H, stack: usize, start: usize, arg: usize, flags: u32, id: *mut u32) -> H;
    pub fn GetCurrentThread() -> H;
    pub fn SetThreadAffinityMask(thread: H, mask: usize) -> usize;
    pub fn GetLastError() -> u32;
    pub fn SetLastError(e: u32);
    pub fn GetTickCount64() -> u64;
    pub fn QueryPerformanceCounter(n: *mut i64) -> i32;
    pub fn QueryPerformanceFrequency(n: *mut i64) -> i32;
    pub fn GetLocalTime(t: *mut SystemTime);
    pub fn InitializeCriticalSection(c: *mut c_void);
    pub fn EnterCriticalSection(c: *mut c_void);
    pub fn LeaveCriticalSection(c: *mut c_void);
}

#[link(name = "user32")]
extern "system" {
    pub fn GetClientRect(hwnd: H, r: *mut Rect) -> i32;
    pub fn GetWindowRect(hwnd: H, r: *mut Rect) -> i32;
    pub fn ClientToScreen(hwnd: H, p: *mut Point) -> i32;
    pub fn GetDC(hwnd: H) -> H;
    pub fn ReleaseDC(hwnd: H, dc: H) -> i32;
    pub fn GetSystemMetrics(i: i32) -> i32;
    pub fn GetForegroundWindow() -> H;
    pub fn GetActiveWindow() -> H;
    pub fn GetWindow(hwnd: H, which: u32) -> H;
    pub fn GetAncestor(hwnd: H, kind: u32) -> H;
    pub fn IsIconic(hwnd: H) -> i32;
    pub fn IsZoomed(hwnd: H) -> i32;
    pub fn ShowWindow(hwnd: H, how: i32) -> i32;
    pub fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    pub fn GetAsyncKeyState(key: i32) -> i16;
    pub fn ClipCursor(r: *const Rect) -> i32;
    pub fn SetCursorPos(x: i32, y: i32) -> i32;
    pub fn PeekMessageA(m: *mut Msg, hwnd: H, lo: u32, hi: u32, remove: u32) -> i32;
    pub fn GetMessageA(m: *mut Msg, hwnd: H, lo: u32, hi: u32) -> i32;
    pub fn DispatchMessageA(m: *const Msg) -> isize;
    pub fn PeekMessageW(m: *mut Msg, hwnd: H, lo: u32, hi: u32, remove: u32) -> i32;
    pub fn GetMessageW(m: *mut Msg, hwnd: H, lo: u32, hi: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn PostMessageA(hwnd: H, msg: u32, w: usize, l: isize) -> i32;
    pub fn PostMessageW(hwnd: H, msg: u32, w: usize, l: isize) -> i32;
    pub fn SendMessageA(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn CreateWindowExW(ex: u32, cls: *const u16, name: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: H) -> H;
    pub fn CreateWindowExA(ex: u32, cls: *const u8, name: *const u8, style: u32, x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, inst: H, p: H) -> H;
    pub fn RegisterClassW(c: *const WndClass) -> u16;
    pub fn LoadCursorW(inst: H, id: usize) -> H;
    pub fn DefWindowProcW(hwnd: H, msg: u32, w: usize, l: isize) -> isize;
    pub fn CallWindowProcA(f: usize, hwnd: H, msg: u32, w: usize, l: isize) -> isize;
    pub fn SetWindowLongA(hwnd: H, index: i32, value: isize) -> isize;
    pub fn GetWindowLongA(hwnd: H, index: i32) -> isize;
    pub fn SetWindowPos(hwnd: H, after: H, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    pub fn MoveWindow(hwnd: H, x: i32, y: i32, w: i32, h: i32, repaint: i32) -> i32;
    pub fn DestroyWindow(hwnd: H) -> i32;
    pub fn SetFocus(hwnd: H) -> H;
    pub fn SetCapture(hwnd: H) -> H;
    pub fn ReleaseCapture() -> i32;
    pub fn InvalidateRect(hwnd: H, r: H, erase: i32) -> i32;
    pub fn BeginPaint(hwnd: H, p: *mut Paint) -> H;
    pub fn EndPaint(hwnd: H, p: *const Paint) -> i32;
    pub fn FillRect(dc: H, r: *const Rect, brush: H) -> i32;
    pub fn DrawTextW(dc: H, s: *const u16, n: i32, r: *mut Rect, flags: u32) -> i32;
    pub fn SystemParametersInfoA(what: u32, p: u32, r: *mut Rect, flags: u32) -> i32;
    pub fn SetProcessDpiAwarenessContext(context: isize) -> i32;
    pub fn SetThreadDpiAwarenessContext(context: isize) -> isize;
    pub fn DialogBoxParamA(inst: H, template: usize, parent: H, f: usize, p: isize) -> isize;
    pub fn MessageBoxW(hwnd: H, text: *const u16, title: *const u16, kind: u32) -> i32;
    pub fn RegisterRawInputDevices(d: *const RawDevice, n: u32, size: u32) -> i32;
    pub fn GetRawInputData(h: isize, cmd: u32, data: *mut c_void, size: *mut u32, header: u32) -> u32;
    pub fn GetLastActivePopup(hwnd: H) -> H;
    pub fn PrintWindow(hwnd: H, dc: H, flags: u32) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    pub fn StretchDIBits(dc: H, x: i32, y: i32, w: i32, h: i32, sx: i32, sy: i32, sw: i32, sh: i32, bits: *const u32, info: *const i32, usage: u32, rop: u32) -> i32;
    pub fn SetStretchBltMode(dc: H, mode: i32) -> i32;
    pub fn GetStockObject(i: i32) -> H;
    pub fn SetMapMode(dc: H, mode: i32) -> i32;
    pub fn SetWindowExtEx(dc: H, x: i32, y: i32, old: H) -> i32;
    pub fn SetViewportExtEx(dc: H, x: i32, y: i32, old: H) -> i32;
    pub fn SetViewportOrgEx(dc: H, x: i32, y: i32, old: H) -> i32;
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    pub fn CreateDIBSection(dc: H, info: *const i32, usage: u32, bits: *mut *mut u32, section: H, offset: u32) -> H;
    pub fn SelectObject(dc: H, o: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn BitBlt(dc: H, x: i32, y: i32, w: i32, h: i32, from: H, sx: i32, sy: i32, rop: u32) -> i32;
    pub fn SetTextCharacterExtra(dc: H, extra: i32) -> i32;
    pub fn SetBkMode(dc: H, mode: i32) -> i32;
    pub fn SetTextColor(dc: H, color: u32) -> u32;
    pub fn GdiFlush() -> i32;
    pub fn GetDeviceCaps(dc: H, index: i32) -> i32;
    pub fn CreateFontW(h: i32, w: i32, esc: i32, ori: i32, weight: i32, italic: u32, under: u32, strike: u32, charset: u32, outp: u32, clip: u32, quality: u32, pitch: u32, face: *const u16) -> H;
    pub fn ChoosePixelFormat(dc: H, f: *const u8) -> i32;
    pub fn SetPixelFormat(dc: H, n: i32, f: *const u8) -> i32;
    pub fn SwapBuffers(dc: H) -> i32;
}

#[link(name = "winmm")]
extern "system" {
    pub fn timeBeginPeriod(ms: u32) -> u32;
}

#[link(name = "ole32")]
extern "system" {
    pub fn CoCreateInstance(cls: *const [u32; 4], outer: usize, context: u32, iid: *const [u32; 4], result: *mut usize) -> i32;
    pub fn CoInitializeEx(reserved: usize, kind: u32) -> i32;
}

// ---- Hilfen ------------------------------------------------------------------------------------

/// Text für Windows, mit Null am Ende.
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// Ein Text des Spiels (Latin-1, mit Null am Ende).
pub unsafe fn text(p: *const u8) -> String {
    if p.is_null() { return String::new(); }
    std::ffi::CStr::from_ptr(p.cast()).to_bytes().iter().map(|&b| b as char).collect()
}

pub unsafe fn client(hwnd: H) -> Rect {
    let mut r = Rect::default();
    GetClientRect(hwnd, &mut r);
    r
}

pub fn ticks() -> i64 {
    let mut n = 0;
    unsafe { QueryPerformanceCounter(&mut n) };
    n
}

pub fn frequency() -> i64 {
    static F: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *F.get_or_init(|| {
        let mut n = 0;
        unsafe { QueryPerformanceFrequency(&mut n) };
        n.max(1)
    })
}

/// Sekunden seit irgendwann.
pub fn seconds() -> f64 {
    ticks() as f64 / frequency() as f64
}

pub fn now_ms() -> i64 {
    unsafe { GetTickCount64() as i64 }
}

/// Die Beschreibung eines 32-Bit-Bildes für GDI; negative Höhe heißt oberste Zeile zuerst.
pub fn bitmap_info(w: i32, h: i32) -> [i32; 11] {
    let mut i = [0; 11];
    (i[0], i[1], i[2], i[3]) = (40, w, h, 1 | 32 << 16);
    i
}

/// Eine Umgebungsvariable; leer gilt als nicht gesetzt.
pub fn env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}
