//! OpenGL: Kontext in einem Fenster und die Funktionen, die Glide braucht.
#![allow(non_snake_case, clippy::too_many_arguments)]

use crate::native::*;
use std::ffi::c_void;

#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(dc: H) -> H;
    pub fn wglDeleteContext(rc: H) -> i32;
    pub fn wglGetCurrentContext() -> H;
    pub fn wglMakeCurrent(dc: H, rc: H) -> i32;
    fn wglGetProcAddress(name: *const u8) -> usize;
    fn glGetString(n: u32) -> *const u8;
    pub fn glViewport(x: i32, y: i32, w: i32, h: i32);
    pub fn glScissor(x: i32, y: i32, w: i32, h: i32);
    pub fn glEnable(c: u32);
    pub fn glDisable(c: u32);
    pub fn glClearColor(r: f32, g: f32, b: f32, a: f32);
    pub fn glClear(m: u32);
    pub fn glBlendFunc(s: u32, d: u32);
    pub fn glDrawArrays(mode: u32, first: i32, n: i32);
    pub fn glGenTextures(n: i32, t: *mut u32);
    pub fn glBindTexture(target: u32, t: u32);
    pub fn glTexParameteri(target: u32, n: u32, v: i32);
    pub fn glTexImage2D(target: u32, level: i32, format: i32, w: i32, h: i32, border: i32, f: u32, t: u32, p: *const u32);
    pub fn glGetError() -> u32;
    pub fn glReadPixels(x: i32, y: i32, w: i32, h: i32, f: u32, t: u32, p: *mut u32);
}

macro_rules! loaded {
    ($($name:ident($($p:ident: $t:ty),*) $(-> $r:ty)?;)*) => {
        #[allow(non_upper_case_globals)]
        mod at { $(pub static mut $name: usize = 0;)* }
        $(pub unsafe fn $name($($p: $t),*) $(-> $r)? {
            std::mem::transmute::<usize, unsafe extern "system" fn($($t),*) $(-> $r)?>(at::$name)($($p),*)
        })*
        unsafe fn load() -> Result<(), String> {
            $(at::$name = wglGetProcAddress(concat!(stringify!($name), "\0").as_ptr());
            if at::$name == 0 { return Err(format!("OpenGL: {} fehlt", stringify!($name))); })*
            Ok(())
        }
    };
}

loaded! {
    glCreateShader(kind: u32) -> u32;
    glShaderSource(s: u32, n: i32, text: *const *const u8, len: *const i32);
    glCompileShader(s: u32);
    glLinkProgram(p: u32);
    glUseProgram(p: u32);
    glBindVertexArray(v: u32);
    glEnableVertexAttribArray(i: u32);
    glGetShaderiv(s: u32, what: u32, v: *mut i32);
    glGetProgramiv(p: u32, what: u32, v: *mut i32);
    glGetShaderInfoLog(s: u32, n: i32, len: *mut i32, text: *mut u8);
    glGetProgramInfoLog(p: u32, n: i32, len: *mut i32, text: *mut u8);
    glCreateProgram() -> u32;
    glAttachShader(p: u32, s: u32);
    glBindBuffer(target: u32, b: u32);
    glBindFramebuffer(target: u32, b: u32);
    glBindRenderbuffer(target: u32, b: u32);
    glGetUniformLocation(p: u32, name: *const u8) -> i32;
    glUniform4f(at: i32, x: f32, y: f32, z: f32, w: f32);
    glUniform1i(at: i32, v: i32);
    glGenBuffers(n: i32, b: *mut u32);
    glGenVertexArrays(n: i32, b: *mut u32);
    glGenFramebuffers(n: i32, b: *mut u32);
    glGenRenderbuffers(n: i32, b: *mut u32);
    glBufferData(target: u32, size: isize, data: *const c_void, usage: u32);
    glVertexAttribPointer(i: u32, n: i32, kind: u32, norm: u8, stride: i32, at: usize);
    glVertexAttribIPointer(i: u32, n: i32, kind: u32, stride: i32, at: usize);
    glTexImage3D(target: u32, level: i32, format: i32, w: i32, h: i32, d: i32, border: i32, f: u32, t: u32, p: *const u32);
    glTexSubImage3D(target: u32, level: i32, x: i32, y: i32, z: i32, w: i32, h: i32, d: i32, f: u32, t: u32, p: *const u32);
    glRenderbufferStorageMultisample(target: u32, samples: i32, format: u32, w: i32, h: i32);
    glFramebufferRenderbuffer(target: u32, slot: u32, kind: u32, b: u32);
    glBlitFramebuffer(x0: i32, y0: i32, x1: i32, y1: i32, a0: i32, b0: i32, a1: i32, b1: i32, mask: u32, filter: u32);
    glFramebufferTexture2D(target: u32, slot: u32, kind: u32, t: u32, level: i32);
}

/// Ein neues Objekt: `make(glGenBuffers)`.
pub unsafe fn make(f: unsafe fn(i32, *mut u32)) -> u32 {
    let mut id = 0;
    f(1, &mut id);
    id
}
pub unsafe fn texture() -> u32 {
    make(|n, t| glGenTextures(n, t))
}

pub unsafe fn open(dc: H) -> Result<H, String> {
    // PIXELFORMATDESCRIPTOR: Größe, Version 1, Fenster + OpenGL + zwei Puffer, RGBA mit 32 Bit
    let mut f = [0u8; 40];
    (f[0], f[2], f[4], f[9]) = (40, 1, 0x25, 32);
    SetPixelFormat(dc, ChoosePixelFormat(dc, f.as_ptr()), f.as_ptr());
    let rc = wglCreateContext(dc);
    if rc == 0 || wglMakeCurrent(dc, rc) == 0 { return Err("OpenGL lässt sich nicht öffnen".into()); }
    log!("OpenGL {}, {}", text(glGetString(0x1f02)), text(glGetString(0x1f01)));
    load()?;
    let interval = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr().cast());
    if interval != 0 { std::mem::transmute::<usize, extern "system" fn(i32) -> i32>(interval)(1); }
    Ok(rc)
}

pub unsafe fn program(vertex: &str, fragment: &str) -> Result<u32, String> {
    let p = glCreateProgram();
    for (kind, source) in [(0x8b31, vertex), (0x8b30, fragment)] {
        let s = glCreateShader(kind);
        glShaderSource(s, 1, &source.as_ptr(), &(source.len() as i32));
        glCompileShader(s);
        check(s, glGetShaderiv, 0x8b81, glGetShaderInfoLog)?;
        glAttachShader(p, s);
    }
    glLinkProgram(p);
    check(p, glGetProgramiv, 0x8b82, glGetProgramInfoLog)?;
    Ok(p)
}

unsafe fn check(o: u32, get: unsafe fn(u32, u32, *mut i32), what: u32, info: unsafe fn(u32, i32, *mut i32, *mut u8)) -> Result<(), String> {
    let mut ok = 0;
    get(o, what, &mut ok);
    if ok != 0 { return Ok(()); }
    let mut t = [0u8; 2048];
    info(o, 2048, std::ptr::null_mut(), t.as_mut_ptr());
    Err(format!("Shader: {}", text(t.as_ptr())))
}

pub unsafe fn uniform(p: u32, name: &std::ffi::CStr) -> i32 {
    glGetUniformLocation(p, name.as_ptr().cast())
}
