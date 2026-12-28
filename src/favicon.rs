use std::ffi::c_void;
use std::sync::Once;
use windows::core::Interface;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, SelectObject, HBITMAP, HDC,
};
use windows::Win32::System::Com::IStream;

#[repr(C)]
struct GdiplusStartupInput {
    gdiplus_version: u32,
    debug_event_callback: usize,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[repr(C)]
struct BlendFunction {
    blend_op: u8,
    blend_flags: u8,
    source_constant_alpha: u8,
    alpha_format: u8,
}

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E200B;
const INTERPOLATION_HIGH_QUALITY_BICUBIC: i32 = 7;

#[link(name = "gdiplus")]
extern "system" {
    fn GdiplusStartup(
        token: *mut usize,
        input: *const GdiplusStartupInput,
        output: *mut c_void,
    ) -> i32;
    fn GdipCreateBitmapFromStream(stream: *mut c_void, bitmap: *mut *mut c_void) -> i32;
    fn GdipCreateBitmapFromScan0(
        width: i32,
        height: i32,
        stride: i32,
        format: i32,
        scan0: *mut u8,
        bitmap: *mut *mut c_void,
    ) -> i32;
    fn GdipGetImageGraphicsContext(image: *mut c_void, graphics: *mut *mut c_void) -> i32;
    fn GdipSetInterpolationMode(graphics: *mut c_void, mode: i32) -> i32;
    fn GdipDrawImageRectI(
        graphics: *mut c_void,
        image: *mut c_void,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
    ) -> i32;
    fn GdipDeleteGraphics(graphics: *mut c_void) -> i32;
    fn GdipCreateHBITMAPFromBitmap(
        bitmap: *mut c_void,
        hbm_return: *mut HBITMAP,
        background: u32,
    ) -> i32;
    fn GdipDisposeImage(image: *mut c_void) -> i32;
}

#[link(name = "msimg32")]
extern "system" {
    fn AlphaBlend(
        hdc_dest: HDC,
        xorigin_dest: i32,
        yorigin_dest: i32,
        w_dest: i32,
        h_dest: i32,
        hdc_src: HDC,
        xorigin_src: i32,
        yorigin_src: i32,
        w_src: i32,
        h_src: i32,
        ftn: BlendFunction,
    ) -> i32;
}

static GDIPLUS_INIT: Once = Once::new();

fn ensure_gdiplus() {
    GDIPLUS_INIT.call_once(|| unsafe {
        let mut token: usize = 0;
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: 0,
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        let _ = GdiplusStartup(&mut token, &input, std::ptr::null_mut());
    });
}

/// Decodes a PNG/ICO/JPEG COM `IStream` (from WebView2 `GetFavicon`) into a
/// premultiplied 32-bit ARGB `HBITMAP` scaled cleanly to `size x size`.
pub fn decode_istream_to_hbitmap(stream: &IStream, size: i32) -> Option<HBITMAP> {
    ensure_gdiplus();
    unsafe {
        let mut src_bmp: *mut c_void = std::ptr::null_mut();
        if GdipCreateBitmapFromStream(stream.as_raw(), &mut src_bmp) != 0 || src_bmp.is_null() {
            return None;
        }

        let mut dst_bmp: *mut c_void = std::ptr::null_mut();
        let ok_dst = GdipCreateBitmapFromScan0(
            size,
            size,
            0,
            PIXEL_FORMAT_32BPP_PARGB,
            std::ptr::null_mut(),
            &mut dst_bmp,
        ) == 0
            && !dst_bmp.is_null();

        if !ok_dst {
            let _ = GdipDisposeImage(src_bmp);
            return None;
        }

        let mut gfx: *mut c_void = std::ptr::null_mut();
        if GdipGetImageGraphicsContext(dst_bmp, &mut gfx) == 0 && !gfx.is_null() {
            let _ = GdipSetInterpolationMode(gfx, INTERPOLATION_HIGH_QUALITY_BICUBIC);
            let _ = GdipDrawImageRectI(gfx, src_bmp, 0, 0, size, size);
            let _ = GdipDeleteGraphics(gfx);
        }

        let mut hbmp = HBITMAP::default();
        let status = GdipCreateHBITMAPFromBitmap(dst_bmp, &mut hbmp, 0);
        let _ = GdipDisposeImage(dst_bmp);
        let _ = GdipDisposeImage(src_bmp);

        if status == 0 && !hbmp.is_invalid() {
            Some(hbmp)
        } else {
            None
        }
    }
}

/// Draws a premultiplied 32-bit ARGB favicon `HBITMAP` with smooth alpha blending.
pub unsafe fn draw_favicon(dst_dc: HDC, hbmp: HBITMAP, x: i32, y: i32, dst_size: i32, src_size: i32) {
    let src_dc = CreateCompatibleDC(dst_dc);
    let old = SelectObject(src_dc, hbmp);
    let bf = BlendFunction {
        blend_op: 0,       // AC_SRC_OVER
        blend_flags: 0,
        source_constant_alpha: 255,
        alpha_format: 1,   // AC_SRC_ALPHA
    };
    let _ = AlphaBlend(dst_dc, x, y, dst_size, dst_size, src_dc, 0, 0, src_size, src_size, bf);
    SelectObject(src_dc, old);
    let _ = DeleteDC(src_dc);
}
