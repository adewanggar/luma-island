use std::{
    collections::HashMap,
    ffi::c_void,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

type Gp = *mut c_void;
#[repr(C)]
struct Startup {
    version: u32,
    callback: *mut c_void,
    no_thread: i32,
    no_codecs: i32,
}
#[repr(C)]
struct RectF {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}
#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(token: *mut usize, input: *const Startup, output: *mut c_void) -> i32;
    fn GdiplusShutdown(token: usize);
    fn GdipCreateBitmapFromScan0(
        w: i32,
        h: i32,
        stride: i32,
        format: i32,
        data: *mut u8,
        image: *mut Gp,
    ) -> i32;
    fn GdipCreateBitmapFromStream(stream: *mut c_void, image: *mut Gp) -> i32;
    fn GdipCreateBitmapFromHICON(icon: HICON, image: *mut Gp) -> i32;
    fn GdipBitmapGetPixel(bitmap: Gp, x: i32, y: i32, color: *mut u32) -> i32;
    fn GdipGetImageWidth(image: Gp, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: Gp, height: *mut u32) -> i32;
    fn GdipGetImageGraphicsContext(image: Gp, g: *mut Gp) -> i32;
    fn GdipDisposeImage(image: Gp) -> i32;
    fn GdipDeleteGraphics(g: Gp) -> i32;
    fn GdipGraphicsClear(g: Gp, color: u32) -> i32;
    fn GdipSetSmoothingMode(g: Gp, mode: i32) -> i32;
    fn GdipSetTextRenderingHint(g: Gp, hint: i32) -> i32;
    fn GdipScaleWorldTransform(g: Gp, x: f32, y: f32, order: i32) -> i32;
    fn GdipCreateSolidFill(color: u32, brush: *mut Gp) -> i32;
    fn GdipDeleteBrush(brush: Gp) -> i32;
    fn GdipFillRectangle(g: Gp, brush: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipFillEllipse(g: Gp, brush: Gp, x: f32, y: f32, w: f32, h: f32) -> i32;
    fn GdipCreatePen1(color: u32, width: f32, unit: i32, pen: *mut Gp) -> i32;
    fn GdipDeletePen(pen: Gp) -> i32;
    fn GdipDrawArc(g: Gp, pen: Gp, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipDrawLine(g: Gp, pen: Gp, x: f32, y: f32, x2: f32, y2: f32) -> i32;
    fn GdipCreatePath(mode: i32, path: *mut Gp) -> i32;
    fn GdipDeletePath(path: Gp) -> i32;
    fn GdipAddPathArc(path: Gp, x: f32, y: f32, w: f32, h: f32, start: f32, sweep: f32) -> i32;
    fn GdipAddPathLine(path: Gp, x: f32, y: f32, x2: f32, y2: f32) -> i32;
    fn GdipAddPathBezier(
        path: Gp,
        x: f32,
        y: f32,
        x2: f32,
        y2: f32,
        x3: f32,
        y3: f32,
        x4: f32,
        y4: f32,
    ) -> i32;
    fn GdipClosePathFigure(path: Gp) -> i32;
    fn GdipFillPath(g: Gp, brush: Gp, path: Gp) -> i32;
    fn GdipDrawPath(g: Gp, pen: Gp, path: Gp) -> i32;
    fn GdipCreateFontFamilyFromName(name: *const u16, collection: Gp, family: *mut Gp) -> i32;
    fn GdipDeleteFontFamily(family: Gp) -> i32;
    fn GdipCreateFont(family: Gp, size: f32, style: i32, unit: i32, font: *mut Gp) -> i32;
    fn GdipDeleteFont(font: Gp) -> i32;
    fn GdipCreateStringFormat(flags: i32, language: u16, format: *mut Gp) -> i32;
    fn GdipSetStringFormatTrimming(format: Gp, trimming: i32) -> i32;
    fn GdipSetStringFormatAlign(format: Gp, align: i32) -> i32;
    fn GdipDeleteStringFormat(format: Gp) -> i32;
    fn GdipDrawString(
        g: Gp,
        text: *const u16,
        len: i32,
        font: Gp,
        rect: *const RectF,
        format: Gp,
        brush: Gp,
    ) -> i32;
    fn GdipMeasureString(
        g: Gp,
        text: *const u16,
        len: i32,
        font: Gp,
        rect: *const RectF,
        format: Gp,
        bounds: *mut RectF,
        fitted: *mut i32,
        lines: *mut i32,
    ) -> i32;
    fn GdipCreateImageAttributes(attr: *mut Gp) -> i32;
    fn GdipDisposeImageAttributes(attr: Gp) -> i32;
    fn GdipSetImageAttributesColorMatrix(
        attr: Gp,
        kind: i32,
        on: i32,
        matrix: *const f32,
        gray: *const f32,
        flags: i32,
    ) -> i32;
    fn GdipDrawImageRectRectI(
        g: Gp,
        image: Gp,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        sx: i32,
        sy: i32,
        sw: i32,
        sh: i32,
        unit: i32,
        attr: Gp,
        callback: Gp,
        data: Gp,
    ) -> i32;
    fn GdipCreatePathGradientFromPath(path: Gp, brush: *mut Gp) -> i32;
    fn GdipSetPathGradientCenterColor(brush: Gp, color: u32) -> i32;
    fn GdipSetPathGradientSurroundColorsWithCount(
        brush: Gp,
        colors: *const u32,
        count: *mut i32,
    ) -> i32;
    fn GdipDrawImageRectI(g: Gp, image: Gp, x: i32, y: i32, w: i32, h: i32) -> i32;
    fn GdipSaveGraphics(g: Gp, state: *mut u32) -> i32;
    fn GdipRestoreGraphics(g: Gp, state: u32) -> i32;
    fn GdipSetClipRect(g: Gp, x: f32, y: f32, w: f32, h: f32, mode: i32) -> i32;
    fn GdipSetClipPath(g: Gp, path: Gp, mode: i32) -> i32;
    fn GdipFlush(g: Gp, intention: i32) -> i32;
    fn GdipSaveImageToFile(
        image: Gp,
        path: *const u16,
        encoder: *const windows_sys::core::GUID,
        params: *const c_void,
    ) -> i32;
}
#[link(name = "shlwapi")]
extern "system" {
    fn SHCreateMemStream(data: *const u8, len: u32) -> *mut c_void;
}

pub const WHITE: u32 = 0xffffffff;
pub const DIM: u32 = 0xffa0a0aa;
pub const MINT: u32 = 0xff7debd5;
pub const BLUE: u32 = 0xff69caff;
pub const RED: u32 = 0xffff5265;
pub struct Renderer {
    pub accent: u32,
    pub album_color: Option<u32>,
    mixer_keys: std::collections::HashSet<String>,
    pub theme_enabled: bool,
    pub width: i32,
    pub height: i32,
    pub scale: f32,
    pub pixels: *mut u8,
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bitmap: Gp,
    g: Gp,
    token: usize,
    measured_title: Option<(String, f32, f32)>,
    fonts: HashMap<(i32, bool), Gp>,
    family: Gp,
    format: Gp,
    wrapped: Gp,
    images: HashMap<String, (Gp, *mut c_void)>,
    pub ox: f32,
    pub oy: f32,
}
impl Renderer {
    pub unsafe fn new(width: i32, height: i32, scale: f32) -> Result<Self, String> {
        let mut token = 0;
        let start = Startup {
            version: 1,
            callback: null_mut(),
            no_thread: 0,
            no_codecs: 0,
        };
        if GdiplusStartup(&mut token, &start, null_mut()) != 0 {
            return Err("GDI+ startup failed".into());
        }
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        info.bmiHeader.biWidth = width;
        info.bmiHeader.biHeight = -height;
        info.bmiHeader.biPlanes = 1;
        info.bmiHeader.biBitCount = 32;
        info.bmiHeader.biCompression = BI_RGB;
        let mut bits = null_mut();
        let dib = CreateDIBSection(screen, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        ReleaseDC(null_mut(), screen);
        if dib.is_null() {
            return Err("DIB allocation failed".into());
        }
        let old = SelectObject(dc, dib);
        let (mut bitmap, mut g) = (null_mut(), null_mut());
        GdipCreateBitmapFromScan0(
            width,
            height,
            width * 4,
            0x000e200b,
            bits.cast(),
            &mut bitmap,
        );
        GdipGetImageGraphicsContext(bitmap, &mut g);
        if g.is_null() {
            return Err("GDI+ render surface failed".into());
        }
        GdipSetSmoothingMode(g, 4);
        GdipSetTextRenderingHint(g, 4);
        GdipScaleWorldTransform(g, scale, scale, 0);
        let mut family = null_mut();
        GdipCreateFontFamilyFromName(crate::wide("Segoe UI").as_ptr(), null_mut(), &mut family);
        let mut format = null_mut();
        GdipCreateStringFormat(0x1800, 0, &mut format);
        GdipSetStringFormatTrimming(format, 3);
        // Native wrapping keeps shaping and line breaks intact for non-Latin lyrics.
        let mut wrapped = null_mut();
        GdipCreateStringFormat(0x2000, 0, &mut wrapped);
        GdipSetStringFormatTrimming(wrapped, 3);
        let mut out = Self {
            accent: crate::theme::DEFAULT,
            album_color: None,
            mixer_keys: Default::default(),
            theme_enabled: true,
            width,
            height,
            scale,
            pixels: bits.cast(),
            dc,
            dib,
            old,
            bitmap,
            g,
            token,
            measured_title: None,
            fonts: HashMap::new(),
            family,
            format,
            wrapped,
            images: HashMap::new(),
            ox: 0.0,
            oy: 0.0,
        };
        out.load_image("artwork", include_bytes!("../../assets/luma-artwork.png"));
        Ok(out)
    }
    pub unsafe fn clear(&mut self) {
        GdipGraphicsClear(self.g, 0);
        self.ox = 0.0;
        self.oy = 0.0;
    }
    pub unsafe fn save(&self) -> u32 {
        let mut state = 0;
        GdipSaveGraphics(self.g, &mut state);
        state
    }
    pub unsafe fn restore(&self, state: u32) {
        GdipRestoreGraphics(self.g, state);
    }
    pub unsafe fn clip(&self, x: f32, y: f32, w: f32, h: f32) {
        GdipSetClipRect(self.g, x, y, w, h, 1);
    }
    unsafe fn brush(&self, color: u32) -> Gp {
        let mut b = null_mut();
        GdipCreateSolidFill(
            if self.theme_enabled {
                crate::theme::map(color, self.accent)
            } else {
                color
            },
            &mut b,
        );
        b
    }
    unsafe fn pen(&self, color: u32, width: f32) -> Gp {
        let mut p = null_mut();
        GdipCreatePen1(
            if self.theme_enabled {
                crate::theme::map(color, self.accent)
            } else {
                color
            },
            width,
            2,
            &mut p,
        );
        p
    }
    pub unsafe fn rect(&self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let b = self.brush(color);
        GdipFillRectangle(self.g, b, x + self.ox, y + self.oy, w, h);
        GdipDeleteBrush(b);
    }
    pub unsafe fn ellipse(&self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        let b = self.brush(color);
        GdipFillEllipse(self.g, b, x + self.ox, y + self.oy, w, h);
        GdipDeleteBrush(b);
    }
    pub unsafe fn triangle(&self, points: [(f32, f32); 3], color: u32) {
        self.polygon(&points, color);
    }
    pub unsafe fn polygon(&self, points: &[(f32, f32)], color: u32) {
        let mut path = null_mut();
        GdipCreatePath(0, &mut path);
        for i in 0..points.len() {
            let (x, y) = points[i];
            let (next_x, next_y) = points[(i + 1) % points.len()];
            GdipAddPathLine(
                path,
                x + self.ox,
                y + self.oy,
                next_x + self.ox,
                next_y + self.oy,
            );
        }
        GdipClosePathFigure(path);
        let brush = self.brush(color);
        GdipFillPath(self.g, brush, path);
        GdipDeleteBrush(brush);
        GdipDeletePath(path);
    }
    pub unsafe fn line(&self, x: f32, y: f32, x2: f32, y2: f32, color: u32, width: f32) {
        let p = self.pen(color, width);
        GdipDrawLine(
            self.g,
            p,
            x + self.ox,
            y + self.oy,
            x2 + self.ox,
            y2 + self.oy,
        );
        GdipDeletePen(p);
    }
    pub unsafe fn ring(
        &self,
        cx: f32,
        cy: f32,
        r: f32,
        fraction: f32,
        color: u32,
        width: f32,
        gauge: bool,
    ) {
        let p = self.pen(if gauge { 0xff153343 } else { 0xff25252b }, width);
        let (start, sweep) = if gauge {
            (140.0, 260.0)
        } else {
            (-90.0, 360.0)
        };
        GdipDrawArc(
            self.g,
            p,
            cx - r + self.ox,
            cy - r + self.oy,
            r * 2.0,
            r * 2.0,
            start,
            sweep,
        );
        GdipDeletePen(p);
        let p = self.pen(color, width);
        if fraction > 0.0 {
            GdipDrawArc(
                self.g,
                p,
                cx - r + self.ox,
                cy - r + self.oy,
                r * 2.0,
                r * 2.0,
                start,
                sweep * fraction.clamp(0.0, 1.0),
            );
        }
        GdipDeletePen(p);
    }
    unsafe fn rounded_path(&self, x: f32, y: f32, w: f32, h: f32, r: f32) -> Gp {
        let mut path = null_mut();
        GdipCreatePath(0, &mut path);
        let d = (r * 2.0).min(w).min(h);
        GdipAddPathArc(path, x, y, d, d, 180.0, 90.0);
        GdipAddPathArc(path, x + w - d, y, d, d, 270.0, 90.0);
        GdipAddPathArc(path, x + w - d, y + h - d, d, d, 0.0, 90.0);
        GdipAddPathArc(path, x, y + h - d, d, d, 90.0, 90.0);
        GdipClosePathFigure(path);
        path
    }
    pub unsafe fn round_rect(
        &self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        r: f32,
        color: u32,
        outline: Option<u32>,
    ) {
        if color >> 24 == 0 && outline.is_none() {
            return;
        }
        let path = self.rounded_path(x + self.ox, y + self.oy, w, h, r);
        let b = self.brush(color);
        GdipFillPath(self.g, b, path);
        GdipDeleteBrush(b);
        if let Some(c) = outline {
            let p = self.pen(c, 1.0);
            GdipDrawPath(self.g, p, path);
            GdipDeletePen(p);
        }
        GdipDeletePath(path);
    }
    unsafe fn notch_path(&self, x: f32, w: f32, h: f32, r: f32) -> Gp {
        let mut p = null_mut();
        GdipCreatePath(0, &mut p);
        let e = 10. + 12. * crate::motion::glide((h - 30.) / 100.);
        GdipAddPathLine(p, x - e, 0.0, x + w + e, 0.0);
        GdipAddPathBezier(
            p,
            x + w + e,
            0.0,
            x + w + e * 0.3,
            0.0,
            x + w,
            e * 0.3,
            x + w,
            e,
        );
        GdipAddPathLine(p, x + w, e, x + w, h - r);
        GdipAddPathArc(p, x + w - r * 2.0, h - r * 2.0, r * 2.0, r * 2.0, 0.0, 90.0);
        GdipAddPathLine(p, x + w - r, h, x + r, h);
        GdipAddPathArc(p, x, h - r * 2.0, r * 2.0, r * 2.0, 90.0, 90.0);
        GdipAddPathLine(p, x, h - r, x, e);
        GdipAddPathBezier(p, x, e, x, e * 0.3, x - e * 0.3, 0.0, x - e, 0.0);
        GdipClosePathFigure(p);
        p
    }
    pub unsafe fn clip_notch(&self, x: f32, w: f32, h: f32, r: f32) {
        let p = self.notch_path(x, w, h, r);
        GdipSetClipPath(self.g, p, 1);
        GdipDeletePath(p);
    }
    pub unsafe fn circle_outline(&self, x: f32, y: f32, radius: f32, color: u32, width: f32) {
        let pen = self.pen(color, width);
        GdipDrawArc(
            self.g,
            pen,
            x - radius + self.ox,
            y - radius + self.oy,
            radius * 2.,
            radius * 2.,
            0.,
            360.,
        );
        GdipDeletePen(pen);
    }
    pub unsafe fn notch(&self, x: f32, w: f32, h: f32, r: f32) {
        let p = self.notch_path(x, w, h, r);
        let b = self.brush(0xff000000);
        GdipFillPath(self.g, b, p);
        GdipDeleteBrush(b);
        GdipDeletePath(p);
    }
    // Media title measurement is stable between frames, including during scrolling.
    pub unsafe fn title_width(&mut self, text: &str, size: f32) -> f32 {
        if let Some((title, font, width)) = &self.measured_title {
            if title == text && *font == size {
                return *width;
            }
        }
        let width = self.text_width(text, size, true);
        self.measured_title = Some((text.to_owned(), size, width));
        width
    }
    unsafe fn font(&mut self, size: f32, bold: bool) -> Gp {
        let key = ((size * 10.0) as i32, bold);
        *self.fonts.entry(key).or_insert_with(|| {
            let mut f = null_mut();
            GdipCreateFont(self.family, size, if bold { 1 } else { 0 }, 2, &mut f);
            f
        })
    }
    pub unsafe fn wrapped_height(&mut self, text: &str, w: f32, max_h: f32, size: f32) -> f32 {
        let font = self.font(size, true);
        let utf: Vec<_> = text.encode_utf16().collect();
        let rect = RectF {
            x: 0.,
            y: 0.,
            w,
            h: max_h,
        };
        let mut bounds = RectF {
            x: 0.,
            y: 0.,
            w: 0.,
            h: 0.,
        };
        GdipMeasureString(
            self.g,
            utf.as_ptr(),
            utf.len() as i32,
            font,
            &rect,
            self.wrapped,
            &mut bounds,
            null_mut(),
            null_mut(),
        );
        bounds.h.clamp(size, max_h)
    }
    // Keep the line breaks fixed while the highlighted verse grows into place.
    pub unsafe fn wrapped_text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        size: f32,
        scale: f32,
        color: u32,
    ) {
        let font = self.font(size, true);
        let utf: Vec<_> = text.encode_utf16().collect();
        let b = self.brush(color);
        let state = self.save();
        GdipScaleWorldTransform(self.g, scale, scale, 0);
        let rect = RectF {
            x: (x + self.ox) / scale,
            y: (y + self.oy) / scale,
            w,
            h,
        };
        GdipDrawString(
            self.g,
            utf.as_ptr(),
            utf.len() as i32,
            font,
            &rect,
            self.wrapped,
            b,
        );
        self.restore(state);
        GdipDeleteBrush(b);
    }
    pub unsafe fn text_width(&mut self, text: &str, size: f32, bold: bool) -> f32 {
        if text.is_empty() {
            return 0.0;
        }
        let font = self.font(size, bold);
        let utf: Vec<u16> = text.encode_utf16().collect();
        let layout = RectF {
            x: 0.0,
            y: 0.0,
            w: 100_000.0,
            h: size * 2.0,
        };
        let mut bounds = RectF {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        };
        GdipMeasureString(
            self.g,
            utf.as_ptr(),
            utf.len() as i32,
            font,
            &layout,
            self.format,
            &mut bounds,
            null_mut(),
            null_mut(),
        );
        (bounds.w - size / 3.0).max(0.0)
    }
    pub unsafe fn centered_text(
        &mut self,
        text: &str,
        center_x: f32,
        y: f32,
        width: f32,
        size: f32,
        bold: bool,
        color: u32,
    ) {
        GdipSetStringFormatAlign(self.format, 1);
        self.text(text, center_x - width / 2.0, y, width, size, bold, color);
        GdipSetStringFormatAlign(self.format, 0);
    }
    pub unsafe fn text(
        &mut self,
        text: &str,
        x: f32,
        y: f32,
        w: f32,
        size: f32,
        bold: bool,
        color: u32,
    ) {
        if text.is_empty() || color >> 24 == 0 || w <= 0. {
            return;
        }
        let font = self.font(size, bold);
        let utf: Vec<u16> = text.encode_utf16().collect();
        let b = self.brush(color);
        let rect = RectF {
            x: x + self.ox,
            y: y + self.oy,
            w,
            h: size * 1.65,
        };
        GdipDrawString(
            self.g,
            utf.as_ptr(),
            utf.len() as i32,
            font,
            &rect,
            self.format,
            b,
        );
        GdipDeleteBrush(b);
    }
    pub fn has_album(&self) -> bool {
        self.images.contains_key("album")
    }
    pub unsafe fn retain_cover(&mut self) {
        self.remove_image("prior_cover");
        if let Some(entry) = self.images.remove("album") {
            self.images.insert("prior_cover".into(), entry);
        }
    }
    pub unsafe fn cover_glow(&self, x: f32, y: f32, color: u32) {
        let path = self.rounded_path(self.ox + x - 86., self.oy + y - 44., 172., 88., 44.);
        let mut brush = null_mut();
        if GdipCreatePathGradientFromPath(path, &mut brush) == 0 {
            let edge = color & 0xffffff;
            let mut count = 1;
            GdipSetPathGradientCenterColor(brush, edge | 0x34000000);
            GdipSetPathGradientSurroundColorsWithCount(brush, &edge, &mut count);
            GdipFillPath(self.g, brush, path);
            GdipDeleteBrush(brush);
        }
        GdipDeletePath(path);
    }
    pub unsafe fn blend_cover(&self, x: f32, y: f32, size: f32, alpha: f32) {
        let Some(&(image, _)) = self.images.get("prior_cover") else {
            return;
        };
        let mut attr = null_mut();
        if GdipCreateImageAttributes(&mut attr) != 0 {
            return;
        }
        let mut matrix = [0f32; 25];
        for i in [0, 6, 12, 24] {
            matrix[i] = 1.;
        }
        matrix[18] = alpha.clamp(0., 1.);
        let (mut w, mut h) = (0, 0);
        GdipGetImageWidth(image, &mut w);
        GdipGetImageHeight(image, &mut h);
        let state = self.save();
        let path = self.rounded_path(x + self.ox, y + self.oy, size, size, 10.);
        GdipSetClipPath(self.g, path, 1);
        GdipDeletePath(path);
        if GdipSetImageAttributesColorMatrix(attr, 1, 1, matrix.as_ptr(), null(), 0) == 0 {
            GdipDrawImageRectRectI(
                self.g,
                image,
                (x + self.ox) as i32,
                (y + self.oy) as i32,
                size as i32,
                size as i32,
                0,
                0,
                w as i32,
                h as i32,
                2,
                attr,
                null_mut(),
                null_mut(),
            );
        }
        self.restore(state);
        GdipDisposeImageAttributes(attr);
    }
    pub unsafe fn image(&self, key: &str, x: f32, y: f32, w: f32, h: f32, r: f32) {
        if let Some((image, _)) = self.images.get(key) {
            let state = self.save();
            if r > 0.0 {
                let path = self.rounded_path(x + self.ox, y + self.oy, w, h, r);
                GdipSetClipPath(self.g, path, 1);
                GdipDeletePath(path);
            }
            GdipDrawImageRectI(
                self.g,
                *image,
                (x + self.ox) as i32,
                (y + self.oy) as i32,
                w as i32,
                h as i32,
            );
            self.restore(state);
        }
    }
    // Cache successful and missing icons, and release them when a session leaves.
    pub unsafe fn mixer_icons(&mut self, rows: &[crate::mixer::Row]) {
        let expired: Vec<_> = self
            .mixer_keys
            .iter()
            .filter(|id| !rows.iter().any(|row| row.id == **id))
            .cloned()
            .collect();
        for id in expired {
            self.remove_image(&id);
            self.mixer_keys.remove(&id);
        }
    }
    pub unsafe fn app_icon(&mut self, id: &str, x: f32, y: f32) -> bool {
        let Some(path) = id.strip_prefix("app:") else {
            return false;
        };
        if !self.mixer_keys.contains(id) {
            self.mixer_keys.insert(id.into());
            let mut icon = null_mut();
            windows_sys::Win32::UI::Shell::ExtractIconExW(
                crate::wide(path).as_ptr(),
                0,
                &mut icon,
                null_mut(),
                1,
            );
            if !icon.is_null() {
                let mut image = null_mut();
                let status = GdipCreateBitmapFromHICON(icon, &mut image);
                DestroyIcon(icon);
                if status == 0 && !image.is_null() {
                    self.images.insert(id.into(), (image, null_mut()));
                }
            }
        }
        if !self.images.contains_key(id) {
            return false;
        }
        self.image(id, x, y, 24., 24., 0.);
        true
    }
    // Pick a saturated midtone once per cover. Lift dark channels for a black surface.
    unsafe fn cover_color(image: Gp, width: u32, height: u32) -> Option<u32> {
        let mut choice = None;
        let mut score = 0;
        for i in 0..6 {
            for j in 0..6 {
                let mut pixel = 0;
                if GdipBitmapGetPixel(
                    image,
                    ((2 * i + 1) * width / 12) as i32,
                    ((2 * j + 1) * height / 12) as i32,
                    &mut pixel,
                ) != 0
                    || pixel >> 24 < 192
                {
                    continue;
                }
                let [_, r, g, b] = pixel.to_be_bytes();
                let high = r.max(g).max(b);
                let chroma = high - r.min(g).min(b);
                if chroma < 32 {
                    continue;
                }
                let rank = u16::from(chroma) * 2 + u16::from(high);
                if rank > score {
                    score = rank;
                    let lift = |v: u8| 98 + (u16::from(v) * 157 / u16::from(high)) as u8;
                    choice = Some(u32::from_be_bytes([255, lift(r), lift(g), lift(b)]));
                }
            }
        }
        choice
    }
    pub unsafe fn remove_image(&mut self, key: &str) {
        if key == "album" {
            self.album_color = None;
        }
        if let Some((image, stream)) = self.images.remove(key) {
            GdipDisposeImage(image);
            release(stream);
        }
    }
    pub unsafe fn load_image(&mut self, key: &str, bytes: &[u8]) {
        self.remove_image(key);
        let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
        if stream.is_null() {
            return;
        }
        let mut image = null_mut();
        if GdipCreateBitmapFromStream(stream, &mut image) != 0 || image.is_null() {
            release(stream);
            return;
        }
        let (mut width, mut height) = (0, 0);
        GdipGetImageWidth(image, &mut width);
        GdipGetImageHeight(image, &mut height);
        if width > 256 || height > 256 {
            let factor = 256.0 / width.max(height) as f32;
            let (w, h) = (
                (width as f32 * factor).round().max(1.0) as i32,
                (height as f32 * factor).round().max(1.0) as i32,
            );
            let mut small = null_mut();
            let mut graphics = null_mut();
            if GdipCreateBitmapFromScan0(w, h, 0, 0x000e200b, null_mut(), &mut small) == 0
                && GdipGetImageGraphicsContext(small, &mut graphics) == 0
            {
                GdipDrawImageRectI(graphics, image, 0, 0, w, h);
                GdipDeleteGraphics(graphics);
                GdipDisposeImage(image);
                release(stream);
                if key == "album" {
                    self.album_color = Self::cover_color(small, w as u32, h as u32);
                }
                self.images.insert(key.into(), (small, null_mut()));
                return;
            }
            if !small.is_null() {
                GdipDisposeImage(small);
            }
        }
        if key == "album" {
            self.album_color = Self::cover_color(image, width, height);
        }
        self.images.insert(key.into(), (image, stream));
    }
    pub unsafe fn present(&self, hwnd: HWND, left: i32) {
        GdipFlush(self.g, 0);
        if hwnd.is_null() {
            return;
        }
        let destination = POINT { x: left, y: 0 };
        let source = POINT { x: 0, y: 0 };
        let size = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        UpdateLayeredWindow(
            hwnd,
            null_mut(),
            &destination,
            &size,
            self.dc,
            &source,
            0,
            &blend,
            ULW_ALPHA,
        );
    }
    pub unsafe fn save_png(&self, path: &std::path::Path) -> Result<(), String> {
        GdipFlush(self.g, 1);
        let png = windows_sys::core::GUID {
            data1: 0x557cf406,
            data2: 0x1a04,
            data3: 0x11d3,
            data4: [0x9a, 0x73, 0, 0, 0xf8, 0x1e, 0xf3, 0x2e],
        };
        let status = GdipSaveImageToFile(
            self.bitmap,
            crate::wide(path.as_os_str()).as_ptr(),
            &png,
            null(),
        );
        if status == 0 {
            Ok(())
        } else {
            Err(format!("PNG save: {status}"))
        }
    }
}
unsafe fn release(p: *mut c_void) {
    if !p.is_null() {
        let table = *(p as *mut *mut *mut c_void);
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(*table.add(2));
        f(p);
    }
}
impl Drop for Renderer {
    fn drop(&mut self) {
        unsafe {
            for (_, f) in self.fonts.drain() {
                GdipDeleteFont(f);
            }
            for (_, (image, stream)) in self.images.drain() {
                GdipDisposeImage(image);
                release(stream);
            }
            GdipDeleteStringFormat(self.format);
            GdipDeleteStringFormat(self.wrapped);
            GdipDeleteFontFamily(self.family);
            GdipDeleteGraphics(self.g);
            GdipDisposeImage(self.bitmap);
            SelectObject(self.dc, self.old);
            DeleteObject(self.dib);
            DeleteDC(self.dc);
            GdiplusShutdown(self.token);
        }
    }
}
