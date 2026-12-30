//! Zeichenfläche unserer Menüs: Angaben in 640x480 in der Mitte, gezeichnet in echten Bildpunkten;
//! im Breitbild ist daneben noch Platz. Flächen und Bilder zeichnet GDI+ mit weichen Kanten, Schrift GDI.

use crate::{native::*, overlay::Button, window};

// Farben als 0xAARRGGBB
pub const BACK: u32 = 0xff060b10;
pub const PANEL: u32 = 0xff0b151c;
pub const RAISED: u32 = 0xff132731;
pub const LINE: u32 = 0xff2b4a55;
pub const ACTIVE: u32 = 0xff38d998;
pub const WHITE: u32 = 0xffeaf6f4;
pub const GREY: u32 = 0xff8fa8ae;
pub const DARK: u32 = 0xff04150e;
pub const WARM: u32 = 0xffff9a4a;

#[derive(Clone, Copy)]
pub enum Align { Left, Center, Right }
pub use Align::*;

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const [u32; 4], output: usize) -> i32;
    fn GdipCreateFromHDC(dc: H, g: *mut usize) -> i32;
    fn GdipDeleteGraphics(g: usize) -> i32;
    fn GdipSetSmoothingMode(g: usize, mode: i32) -> i32;
    fn GdipSetInterpolationMode(g: usize, mode: i32) -> i32;
    fn GdipSetPixelOffsetMode(g: usize, mode: i32) -> i32;
    fn GdipFlush(g: usize, sync: i32) -> i32;
    fn GdipCreateSolidFill(color: u32, b: *mut usize) -> i32;
    fn GdipCreateLineBrush(a: *const [f32; 2], b: *const [f32; 2], from: u32, to: u32, wrap: i32, r: *mut usize) -> i32;
    fn GdipDeleteBrush(b: usize) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, p: *mut usize) -> i32;
    fn GdipDeletePen(p: usize) -> i32;
    fn GdipCreatePath(mode: i32, p: *mut usize) -> i32;
    fn GdipDeletePath(p: usize) -> i32;
    fn GdipAddPathPolygon(p: usize, points: *const [f32; 2], n: i32) -> i32;
    fn GdipFillPath(g: usize, b: usize, p: usize) -> i32;
    fn GdipDrawPath(g: usize, pen: usize, p: usize) -> i32;
    fn GdipCreateBitmapFromScan0(w: i32, h: i32, stride: i32, format: i32, px: *const u32, r: *mut usize) -> i32;
    fn GdipDisposeImage(i: usize) -> i32;
    fn GdipDrawImageRectRect(g: usize, i: usize, x: f32, y: f32, w: f32, h: f32, sx: f32, sy: f32, sw: f32, sh: f32, unit: i32, attributes: usize, callback: usize, data: usize) -> i32;
}

/// Ein Bild für die Zeichenfläche; die Bildpunkte (0xAARRGGBB, oberste Zeile zuerst) gehören dazu.
pub struct Image { handle: usize, _px: Vec<u32> }

impl Image {
    pub fn new(px: Vec<u32>, w: i32) -> Self {
        let mut handle = 0;
        let h = px.len() as i32 / w;
        unsafe {
            start();
            GdipCreateBitmapFromScan0(w, h, w * 4, 0x26200a /* 32 Bit mit Deckung */, px.as_ptr(), &mut handle);
        }
        Image { handle, _px: px }
    }
}
impl Drop for Image {
    fn drop(&mut self) {
        unsafe { GdipDisposeImage(self.handle); }
    }
}

unsafe fn start() {
    static mut TOKEN: usize = 0;
    if TOKEN == 0 { GdiplusStartup(&raw mut TOKEN, &[1, 0, 0, 0], 0); }
}

pub fn alpha(color: u32, a: u32) -> u32 {
    color & 0xffffff | a << 24
}

pub struct Canvas { dc: H, bmp: H, old: H, g: usize, w: i32, h: i32, left: i32, scale: f64 }

impl Canvas {
    pub unsafe fn new(screen: H, w: i32, h: i32) -> Self {
        start();
        let dc = CreateCompatibleDC(screen);
        let bmp = CreateCompatibleBitmap(screen, w, h);
        let old = SelectObject(dc, bmp);
        let mut g = 0;
        GdipCreateFromHDC(dc, &mut g);
        GdipSetSmoothingMode(g, 4);
        GdipSetInterpolationMode(g, 7);
        GdipSetPixelOffsetMode(g, 4);
        SetBkMode(dc, 1);
        Canvas { dc, bmp, old, g, w, h, left: (w - h * window::W / window::H_) / 2, scale: h as f64 / window::H_ as f64 }
    }

    fn s(&self, v: f64) -> i32 {
        (v * self.scale).round_ties_even() as i32
    }
    fn real(&self, x: i32, y: i32, w: i32, h: i32) -> Rect {
        let s = |v: i32| self.s(v as f64);
        Rect { l: self.left + s(x), t: s(y), r: self.left + s(x + w), b: s(y + h) }
    }
    /// So viel Platz ist links und rechts neben den 640.
    fn side(&self) -> f32 {
        self.left as f32 / self.scale as f32
    }
    /// Die ganze Fläche.
    pub fn whole(&self) -> [(f32, f32); 4] {
        let s = self.side() + 1.0;
        [(-s, 0.0), (640.0 + s, 0.0), (640.0 + s, 481.0), (-s, 481.0)]
    }

    /// Unser Hintergrund: fast schwarz, weites Raster mit Kreuzen, Winkel in den Ecken.
    pub fn backdrop(&self) {
        self.shape(&self.whole(), 0xff0c1c24, 0xff04080c);
        let side = self.side();
        let more = (side / 64.0).ceil() as i32;
        let columns = 1 - more..10 + more;
        for i in columns.clone() { self.line(i as f32 * 64.0, 0.0, 0.5, 480.0, 0x0e8fe0d0); }
        for i in 1..8 { self.line(-side, i as f32 * 64.0 - 16.0, 640.0 + 2.0 * side, 0.5, 0x0e8fe0d0); }
        for x in columns { for y in 1..8 {
            let (x, y) = (x as f32 * 64.0, y as f32 * 64.0 - 16.0);
            self.line(x - 2.5, y, 5.5, 0.5, 0x388fe0d0);
            self.line(x, y - 2.5, 0.5, 5.5, 0x388fe0d0);
        } }
        let side = side as i32;
        self.corners(8 - side, 8, 624 + 2 * side, 464, 14, alpha(ACTIVE, 110));
    }

    /// Dünner Strich.
    pub fn line(&self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.shape(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)], color, color);
    }

    /// Nur die Ecken eines Rahmens.
    pub fn corners(&self, x: i32, y: i32, w: i32, h: i32, long: i32, color: u32) {
        let (l, t, r, b, n) = (x as f32, y as f32, (x + w) as f32, (y + h) as f32, long as f32);
        const D: f32 = 1.2;
        for y in [t, b - D] { for x in [l, r - n] { self.line(x, y, n, D, color); } }
        for y in [t + D, b - n] { for x in [l, r - D] { self.line(x, y, D, n - D, color); } }
    }

    /// Feld mit schräg abgeschnittenen Ecken oben links und unten rechts.
    #[allow(clippy::too_many_arguments)]
    pub fn cut(&self, x: i32, y: i32, w: i32, h: i32, corner: i32, top: u32, bottom: u32, border: u32) {
        let r = self.real(x, y, w, h);
        let (l, t, e, b, k) = (r.l as f32, r.t as f32, r.r as f32, r.b as f32, self.s(corner as f64) as f32);
        self.polygon(&[[l + k, t], [e, t], [e, b - k], [e - k, b], [l, b], [l, t + k]], r, top, bottom, border);
    }

    /// Anzeige aus schrägen Segmenten, 0 bis 1.
    #[allow(clippy::too_many_arguments)]
    pub fn meter(&self, x: i32, y: i32, w: i32, h: i32, n: i32, part: f32, color: u32) {
        let (step, h) = (w as f32 / n as f32, h as f32);
        let lit = (part * n as f32).ceil() as i32;
        for i in 0..n {
            let (x, y, e) = (x as f32 + i as f32 * step, y as f32, step - 1.3);
            let c = if i < lit { color } else { alpha(LINE, 120) };
            self.shape(&[(x + h * 0.35, y), (x + e + h * 0.35, y), (x + e, y + h), (x, y + h)], c, c);
        }
    }

    /// Ein Bild in voller Höhe, unterste Zeile zuerst.
    pub fn picture(&self, px: &[u32], w: i32, h: i32) {
        unsafe {
            GdipFlush(self.g, 1);
            SetStretchBltMode(self.dc, 4 /* HALFTONE */);
            let wide = self.h * w / h;
            // auf den Bildpunkt gleich breit gilt als gleich
            let wide = if (wide - self.w).abs() <= 2 { self.w } else { wide };
            StretchDIBits(self.dc, (self.w - wide) / 2, 0, wide, self.h, 0, 0, w, h, px.as_ptr(), bitmap_info(w, h).as_ptr(), 0, 0xcc0020);
        }
    }

    /// Ein Ausschnitt eines Bildes, weich vergrößert.
    pub fn image(&self, i: &Image, x: i32, y: i32, w: i32, h: i32, from: (f32, f32, f32, f32)) {
        let r = self.real(x, y, w, h);
        unsafe { GdipDrawImageRectRect(self.g, i.handle, r.l as f32, r.t as f32, r.w() as f32, r.h() as f32, from.0, from.1, from.2, from.3, 2, 0, 0, 0); }
    }

    unsafe fn paint(&self, path: usize, r: Rect, top: u32, bottom: u32, border: u32) {
        if (top | bottom) >> 24 != 0 {
            let mut b = 0;
            if top == bottom { GdipCreateSolidFill(top, &mut b); } else {
                GdipCreateLineBrush(&[0.0, r.t as f32 - 1.0], &[0.0, r.b as f32 + 1.0], top, bottom, 0, &mut b);
            }
            GdipFillPath(self.g, b, path);
            GdipDeleteBrush(b);
        }
        if border >> 24 != 0 {
            let mut p = 0;
            GdipCreatePen1(border, (self.scale as f32 * 0.7).max(1.0), 2, &mut p);
            GdipDrawPath(self.g, p, path);
            GdipDeletePen(p);
        }
    }

    /// Vieleck, von oben nach unten verlaufend.
    pub fn shape(&self, points: &[(f32, f32)], top: u32, bottom: u32) {
        let k = self.scale as f32;
        let p: Vec<_> = points.iter().map(|(x, y)| [self.left as f32 + x * k, y * k]).collect();
        let (lo, hi) = p.iter().fold((f32::MAX, f32::MIN), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        self.polygon(&p, Rect { l: 0, t: lo as i32, r: 0, b: hi as i32 }, top, bottom, 0);
    }

    fn polygon(&self, p: &[[f32; 2]], r: Rect, top: u32, bottom: u32, border: u32) {
        unsafe {
            let mut path = 0;
            GdipCreatePath(0, &mut path);
            GdipAddPathPolygon(path, p.as_ptr(), p.len() as i32);
            self.paint(path, r, top, bottom, border);
            GdipDeletePath(path);
        }
    }

    pub fn boxed(&self, x: i32, y: i32, w: i32, h: i32, color: u32, border: u32) {
        self.cut(x, y, w, h, (w.min(h) / 4).min(10), color, color, border);
    }

    /// Spitze Klammer nach links oder rechts, um einen Punkt.
    pub fn chevron(&self, x: f32, y: f32, size: f32, right: bool, color: u32) {
        let d = if right { size } else { -size };
        let t = d * 0.55;
        self.shape(&[(x - d * 0.5 - t * 0.3, y - size), (x + d * 0.5, y), (x - d * 0.5 - t * 0.3, y + size), (x - d * 0.5 + t * 0.6, y + size), (x + d * 0.5 + t * 0.9, y), (x - d * 0.5 + t * 0.6, y - size)], color, color);
    }

    pub fn pill(&self, k: &Button, hot: bool, size: i32) {
        let (top, bottom, border, text) = if hot { (0xff5cebb1, 0xff2cc386, 0, DARK) } else { (alpha(RAISED, 235), alpha(PANEL, 235), LINE, WHITE) };
        self.cut(k.x, k.y, k.w, k.h, k.h / 4, top, bottom, border);
        self.text(&k.text, k.x, k.y, k.w, k.h, text, Center, size);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, s: &str, x: i32, y: i32, w: i32, h: i32, color: u32, align: Align, size: i32) {
        self.write("Bahnschrift", if size > 14 { 600 } else { 400 }, 0.02, s, (x, y, w, h), color, align, size);
    }

    /// Überschriften und Zahlen, in Großbuchstaben etwas gesperrt.
    #[allow(clippy::too_many_arguments)]
    pub fn title(&self, s: &str, x: i32, y: i32, w: i32, h: i32, color: u32, align: Align, size: i32) {
        self.write("Bahnschrift", 700, 0.04, s, (x, y, w, h), color, align, size);
    }

    /// Kleine Beschriftung in gesperrten Großbuchstaben.
    #[allow(clippy::too_many_arguments)]
    pub fn label(&self, s: &str, x: i32, y: i32, w: i32, h: i32, color: u32, align: Align, size: i32) {
        self.write("Bahnschrift", 600, 0.1, &s.to_uppercase(), (x, y, w, h), color, align, size);
    }

    #[allow(clippy::too_many_arguments)]
    fn write(&self, face: &str, weight: i32, spread: f64, s: &str, at: (i32, i32, i32, i32), color: u32, align: Align, size: i32) {
        let mut r = self.real(at.0, at.1, at.2, at.3);
        unsafe {
            GdipFlush(self.g, 1);
            let font = CreateFontW(-self.s(size as f64), 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 4, 0, wide(face).as_ptr());
            let old = SelectObject(self.dc, font);
            let extra = self.s(size as f64 * spread);
            SetTextCharacterExtra(self.dc, extra);
            // DrawText rechnet die Sperrung beim Ausrichten nicht mit
            let more = extra * (s.chars().count() as i32 - 1).max(0);
            match align { Left => {} Center => { r.l -= more; } Right => { r.l -= more; r.r -= more; } }
            SetTextColor(self.dc, color >> 16 & 255 | color & 0xff00 | (color & 255) << 16);
            DrawTextW(self.dc, wide(s).as_ptr(), -1, &mut r, align as u32 | 0x24 | 0x8000 | 0x800 | if matches!(align, Left) { 0 } else { 0x100 }); // einzeilig, mittig, notfalls mit Auslassungspunkten
            SelectObject(self.dc, old);
            DeleteObject(font);
        }
    }

    /// Übernimmt eine gleich große Fläche.
    pub unsafe fn copy(&self, from: &Canvas) {
        GdipFlush(from.g, 1);
        BitBlt(self.dc, 0, 0, self.w, self.h, from.dc, 0, 0, 0xcc0020);
    }

    /// Kopiert nach (x, y) im Fenster.
    pub unsafe fn show(&self, screen: H, x: i32, y: i32) {
        GdipFlush(self.g, 1);
        BitBlt(screen, x, y, self.w, self.h, self.dc, 0, 0, 0xcc0020);
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            GdipDeleteGraphics(self.g);
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
