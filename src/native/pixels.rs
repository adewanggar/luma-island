//! Owned BGRA pixels used only while copying an image or capturing the screen.
use crate::*;
use std::ffi::c_void;
type Gp = *mut c_void;
const FORMAT: i32 = 0x0026200a; // PixelFormat32bppARGB (straight BGRA in memory).
pub const MAX_IMAGE_BYTES: usize = 64 * 1024 * 1024;
#[repr(C)]
struct Startup {
    version: u32,
    callback: *mut c_void,
    no_thread: i32,
    no_codecs: i32,
}
#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    format: i32,
    scan: *mut u8,
    reserved: usize,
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
    fn GdipDisposeImage(image: Gp) -> i32;
    fn GdipGetImageWidth(image: Gp, width: *mut u32) -> i32;
    fn GdipGetImageHeight(image: Gp, height: *mut u32) -> i32;
    fn GdipBitmapLockBits(
        image: Gp,
        rect: *const RECT,
        flags: u32,
        format: i32,
        data: *mut BitmapData,
    ) -> i32;
    fn GdipBitmapUnlockBits(image: Gp, data: *mut BitmapData) -> i32;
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
struct Session(usize);
impl Session {
    unsafe fn new() -> Result<Self, String> {
        let mut token = 0;
        let s = Startup {
            version: 1,
            callback: null_mut(),
            no_thread: 0,
            no_codecs: 0,
        };
        if GdiplusStartup(&mut token, &s, null_mut()) != 0 {
            return Err("Image encoder is unavailable".into());
        }
        Ok(Self(token))
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        unsafe { GdiplusShutdown(self.0) }
    }
}
pub struct Pixels {
    pub width: u32,
    pub height: u32,
    pub bgra: Vec<u8>,
}
pub fn byte_len(width: u32, height: u32) -> Result<usize, String> {
    let size = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4));
    match size {
        Some(n)
            if width > 0
                && height > 0
                && width <= 32768
                && height <= 32768
                && n <= MAX_IMAGE_BYTES =>
        {
            Ok(n)
        }
        _ => Err("Image is too large (maximum 64 MiB decoded)".into()),
    }
}
impl Pixels {
    pub fn save_png(&mut self, path: &std::path::Path) -> Result<(), String> {
        if byte_len(self.width, self.height)? != self.bgra.len() {
            return Err("Invalid image buffer".into());
        }
        unsafe {
            let _session = Session::new()?;
            let mut image = null_mut();
            if GdipCreateBitmapFromScan0(
                self.width as i32,
                self.height as i32,
                self.width as i32 * 4,
                FORMAT,
                self.bgra.as_mut_ptr(),
                &mut image,
            ) != 0
            {
                return Err("Unable to encode image".into());
            }
            let png = windows_sys::core::GUID::from_u128(0x557cf406_1a04_11d3_9a73_0000f81ef32e);
            let status = GdipSaveImageToFile(image, wide(path.as_os_str()).as_ptr(), &png, null());
            GdipDisposeImage(image);
            if status == 0 {
                Ok(())
            } else {
                Err(format!("PNG save failed ({status})"))
            }
        }
    }
    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        if bytes.len() > MAX_IMAGE_BYTES || bytes.is_empty() {
            return Err("Image data is too large or empty".into());
        }
        unsafe {
            let _session = Session::new()?;
            let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as u32);
            if stream.is_null() {
                return Err("Cannot open image".into());
            }
            let mut image = null_mut();
            let result = (|| {
                if GdipCreateBitmapFromStream(stream, &mut image) != 0 {
                    return Err("Unsupported clipboard image".into());
                }
                let (mut width, mut height) = (0, 0);
                GdipGetImageWidth(image, &mut width);
                GdipGetImageHeight(image, &mut height);
                let len = byte_len(width, height)?;
                let mut lock: BitmapData = std::mem::zeroed();
                if GdipBitmapLockBits(image, null(), 1, FORMAT, &mut lock) != 0 {
                    return Err("Cannot decode image pixels".into());
                }
                let mut bgra = vec![0; len];
                for y in 0..height as usize {
                    std::ptr::copy_nonoverlapping(
                        lock.scan.offset(y as isize * lock.stride as isize),
                        bgra.as_mut_ptr().add(y * width as usize * 4),
                        width as usize * 4,
                    );
                }
                GdipBitmapUnlockBits(image, &mut lock);
                Ok(Self {
                    width,
                    height,
                    bgra,
                })
            })();
            if !image.is_null() {
                GdipDisposeImage(image);
            }
            let table = *(stream as *mut *mut *mut c_void);
            let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*table.add(2));
            release(stream);
            result
        }
    }
    pub fn dib(&self) -> Vec<u8> {
        // A top-down BITMAPV5HEADER preserves alpha for modern paste targets.
        let mut out = vec![0; 124];
        for (offset, value) in [
            (0, 124u32),
            (4, self.width),
            (8, (-(self.height as i32)) as u32),
            (16, 3),
            (20, self.bgra.len() as u32),
            (40, 0x00ff0000),
            (44, 0x0000ff00),
            (48, 0x000000ff),
            (52, 0xff000000),
            (56, 0x73524742),
        ] {
            out[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
        }
        out[12..14].copy_from_slice(&1u16.to_le_bytes());
        out[14..16].copy_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&self.bgra);
        out
    }
}
pub fn dib_as_bmp(dib: &[u8]) -> Result<Vec<u8>, String> {
    if dib.len() < 40 || dib.len() > MAX_IMAGE_BYTES {
        return Err("Invalid clipboard bitmap".into());
    }
    let get = |at: usize| u32::from_le_bytes(dib[at..at + 4].try_into().unwrap());
    let header = get(0) as usize;
    if !(40..=124).contains(&header) || dib.len() < header {
        return Err("Unsupported bitmap header".into());
    }
    let width = get(4) as i32;
    let height = (get(8) as i32).unsigned_abs();
    byte_len(
        width.try_into().map_err(|_| "Invalid bitmap width")?,
        height,
    )?;
    let bits = u16::from_le_bytes(dib[14..16].try_into().unwrap());
    if ![1, 4, 8, 16, 24, 32].contains(&bits) {
        return Err("Unsupported bitmap depth".into());
    }
    let colors = if get(32) > 0 {
        get(32) as usize
    } else if bits <= 8 {
        1usize << bits
    } else {
        0
    };
    let masks = if header == 40 && [3, 6].contains(&get(16)) {
        if get(16) == 6 {
            16
        } else {
            12
        }
    } else {
        0
    };
    let offset = header
        .checked_add(colors.checked_mul(4).ok_or("Invalid palette")?)
        .and_then(|n| n.checked_add(masks))
        .filter(|n| *n < dib.len())
        .ok_or("Invalid bitmap offset")?;
    let mut bmp = vec![0; 14];
    bmp[..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&((dib.len() + 14) as u32).to_le_bytes());
    bmp[10..14].copy_from_slice(&((offset + 14) as u32).to_le_bytes());
    bmp.extend_from_slice(dib);
    Ok(bmp)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_oversized_and_invalid_images() {
        assert!(byte_len(u32::MAX, 2).is_err());
        assert!(byte_len(0, 5).is_err());
        assert!(dib_as_bmp(&[0; 39]).is_err());
    }
    #[test]
    fn bitmap_alpha_roundtrip() {
        let p = Pixels {
            width: 2,
            height: 2,
            bgra: vec![19, 44, 80, 255, 7, 90, 3, 128, 4, 1, 2, 255, 9, 8, 7, 255],
        };
        let bmp = dib_as_bmp(&p.dib()).unwrap();
        let d = Pixels::decode(&bmp).unwrap();
        assert_eq!((d.width, d.height), (2, 2));
        assert_eq!(d.bgra, p.bgra);
    }
}
