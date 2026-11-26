//! Fast cropped screen-region capture via Windows GDI (`BitBlt` + `GetDIBits`),
//! returning top-down raw BGRA8 pixel buffers without full-monitor copies.

use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

pub struct CapturaBgra {
    pub width: u32,
    pub height: u32,
    /// Top-down `width * height * 4` bytes in `B, G, R, A` layout.
    pub pixels: Vec<u8>,
}

struct ScreenDcGuard(isize);
impl Drop for ScreenDcGuard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                ReleaseDC(0 as _, self.0 as _);
            }
        }
    }
}

struct MemDcGuard(isize);
impl Drop for MemDcGuard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                DeleteDC(self.0 as _);
            }
        }
    }
}

struct BitmapGuard(isize);
impl Drop for BitmapGuard {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                DeleteObject(self.0 as _);
            }
        }
    }
}

/// Captures only the requested rectangle in virtual desktop screen coordinates.
/// Automatically clamps to virtual screen bounds across multi-monitor setups.
pub fn capturar_regiao_bgra(left: i32, top: i32, width: u32, height: u32) -> Option<CapturaBgra> {
    if width == 0 || height == 0 {
        return None;
    }

    let vx_min = unsafe { GetSystemMetrics(SM_XVIRTUALSCREEN) };
    let vy_min = unsafe { GetSystemMetrics(SM_YVIRTUALSCREEN) };
    let vw = unsafe { GetSystemMetrics(SM_CXVIRTUALSCREEN) };
    let vh = unsafe { GetSystemMetrics(SM_CYVIRTUALSCREEN) };

    if vw <= 0 || vh <= 0 {
        return None;
    }

    let vx_max = vx_min + vw;
    let vy_max = vy_min + vh;

    let clamped_left = left.max(vx_min);
    let clamped_top = top.max(vy_min);
    let clamped_right = left.saturating_add(width as i32).min(vx_max);
    let clamped_bottom = top.saturating_add(height as i32).min(vy_max);

    let cap_w = clamped_right - clamped_left;
    let cap_h = clamped_bottom - clamped_top;
    if cap_w <= 0 || cap_h <= 0 {
        return None;
    }

    unsafe {
        let hdc_screen_raw = GetDC(0 as _) as isize;
        if hdc_screen_raw == 0 {
            return None;
        }
        let _screen_guard = ScreenDcGuard(hdc_screen_raw);

        let hdc_mem_raw = CreateCompatibleDC(hdc_screen_raw as _) as isize;
        if hdc_mem_raw == 0 {
            return None;
        }
        let _mem_guard = MemDcGuard(hdc_mem_raw);

        let hbm_raw = CreateCompatibleBitmap(hdc_screen_raw as _, cap_w, cap_h) as isize;
        if hbm_raw == 0 {
            return None;
        }
        let _bm_guard = BitmapGuard(hbm_raw);

        let old_obj = SelectObject(hdc_mem_raw as _, hbm_raw as _);
        let blt_ok = BitBlt(
            hdc_mem_raw as _,
            0,
            0,
            cap_w,
            cap_h,
            hdc_screen_raw as _,
            clamped_left,
            clamped_top,
            SRCCOPY,
        );
        SelectObject(hdc_mem_raw as _, old_obj);

        if blt_ok == 0 {
            return None;
        }

        let mut bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: cap_w,
                biHeight: -cap_h, // Negative height = top-down row order
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                biSizeImage: 0,
                biXPelsPerMeter: 0,
                biYPelsPerMeter: 0,
                biClrUsed: 0,
                biClrImportant: 0,
            },
            bmiColors: [std::mem::zeroed(); 1],
        };

        let byte_len = (cap_w as usize) * (cap_h as usize) * 4;
        let mut pixels = vec![0u8; byte_len];

        let scanlines = GetDIBits(
            hdc_mem_raw as _,
            hbm_raw as _,
            0,
            cap_h as u32,
            pixels.as_mut_ptr() as *mut _,
            &mut bmi,
            DIB_RGB_COLORS,
        );

        if scanlines == 0 {
            return None;
        }

        Some(CapturaBgra {
            width: cap_w as u32,
            height: cap_h as u32,
            pixels,
        })
    }
}