// Bong bóng chat: một cửa sổ layered nhỏ, trong suốt với chuột, nằm trên đầu con vật.
// Chữ vẽ bằng GDI (font hệ thống, có dấu tiếng Việt), khung vẽ kiểu pixel cho hợp con vật.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::sys::{self, wide};

pub const BUBBLE_CLASS: &str = "DesktopPetBubble";

const BORDER: u32 = 0xFF1E_1E1E;
const FILL: u32 = 0xFFFF_FFFF;

unsafe extern "system" fn bubble_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

pub unsafe fn register() {
    let cls = wide(BUBBLE_CLASS);
    let wc = WNDCLASSW {
        style: 0,
        lpfnWndProc: Some(bubble_wndproc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: GetModuleHandleW(null()),
        hIcon: null_mut(),
        hCursor: null_mut(),
        hbrBackground: null_mut(),
        lpszMenuName: null(),
        lpszClassName: cls.as_ptr(),
    };
    RegisterClassW(&wc);
}

pub struct Bubble {
    hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
    shown: bool,
}

impl Drop for Bubble {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
        }
    }
}

impl Bubble {
    /// Tạo bong bóng chứa `text`. `font_px` = cỡ chữ, `u` = cỡ một "ô pixel" của khung.
    pub fn new(text: &str, font_px: i32, u: i32) -> Option<Bubble> {
        unsafe {
            let u = u.max(1);
            let face = wide("Segoe UI");
            let font = CreateFontW(
                -font_px,
                0,
                0,
                0,
                FW_SEMIBOLD as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                ANTIALIASED_QUALITY as u32,
                (DEFAULT_PITCH | FF_SWISS) as u32,
                face.as_ptr(),
            );
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                DeleteObject(font);
                return None;
            }
            let old_font = SelectObject(dc, font);
            let tw16: Vec<u16> = text.encode_utf16().collect();
            let fmt = DT_CENTER | DT_WORDBREAK | DT_NOPREFIX;

            // Đo chữ (tự xuống dòng nếu quá rộng).
            let max_w = font_px * 15;
            let mut rc = RECT {
                left: 0,
                top: 0,
                right: max_w,
                bottom: 0,
            };
            DrawTextW(
                dc,
                tw16.as_ptr(),
                tw16.len() as i32,
                &mut rc,
                fmt | DT_CALCRECT,
            );
            let (tw, th) = (rc.right.max(1), rc.bottom.max(1));

            // Lưới ô: viền 1 ô, đệm ngang/dọc, đuôi 2 ô ở dưới.
            let (padx, pady) = (font_px / 2 + u, font_px / 4 + u);
            let inner_w = (tw + 2 * padx + u - 1) / u;
            let inner_h = (th + 2 * pady + u - 1) / u;
            let (cw, chb) = (inner_w + 2, inner_h + 2); // ô, kể cả viền
            let ch = chb + 2;
            let (w, h) = (cw * u, ch * u);

            let (bmp, bits) = sys::create_dib(w, h);
            if bmp.is_null() || bits.is_null() {
                SelectObject(dc, old_font);
                DeleteObject(font);
                DeleteDC(dc);
                return None;
            }
            SelectObject(dc, bmp);
            let buf = std::slice::from_raw_parts_mut(bits, (w * h) as usize);
            buf.fill(0);
            let mut cell = |i: i32, j: i32, c: u32| {
                for y in j * u..(j + 1) * u {
                    for x in i * u..(i + 1) * u {
                        buf[(y * w + x) as usize] = c;
                    }
                }
            };
            let corners = [(0, 0), (cw - 1, 0), (0, chb - 1), (cw - 1, chb - 1)];
            let inner_corners = [(1, 1), (cw - 2, 1), (1, chb - 2), (cw - 2, chb - 2)];
            for j in 0..chb {
                for i in 0..cw {
                    if corners.contains(&(i, j)) {
                        continue;
                    }
                    let edge = i == 0 || j == 0 || i == cw - 1 || j == chb - 1;
                    let c = if edge || inner_corners.contains(&(i, j)) {
                        BORDER
                    } else {
                        FILL
                    };
                    cell(i, j, c);
                }
            }
            // Đuôi chỉ xuống con vật.
            let c = cw / 2;
            cell(c, chb - 1, FILL);
            cell(c - 1, chb, BORDER);
            cell(c, chb, FILL);
            cell(c + 1, chb, BORDER);
            cell(c, chb + 1, BORDER);

            // Chữ.
            SetBkMode(dc, TRANSPARENT as i32);
            SetTextColor(dc, 0x001E_1E1E);
            let top = u + ((inner_h * u) - th) / 2;
            let mut trc = RECT {
                left: u,
                top,
                right: w - u,
                bottom: top + th,
            };
            DrawTextW(dc, tw16.as_ptr(), tw16.len() as i32, &mut trc, fmt);
            GdiFlush();
            // GDI để alpha = 0 ở chỗ có chữ: trong lòng bong bóng thì làm đục lại.
            let buf = std::slice::from_raw_parts_mut(bits, (w * h) as usize);
            for y in u..(chb - 1) * u {
                for x in u..w - u {
                    let p = &mut buf[(y * w + x) as usize];
                    if *p >> 24 == 0 {
                        *p |= 0xFF00_0000;
                    }
                }
            }
            SelectObject(dc, old_font);
            DeleteObject(font);

            let cls = wide(BUBBLE_CLASS);
            let title = wide("");
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_TRANSPARENT,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                w,
                h,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            if hwnd.is_null() {
                DeleteDC(dc);
                DeleteObject(bmp);
                return None;
            }
            Some(Bubble {
                hwnd,
                dc,
                bmp,
                bits,
                w,
                h,
                shown: false,
            })
        }
    }

    /// Đặt đuôi bong bóng ngay trên (cx, bottom), giữ trong màn hình.
    pub fn place(&mut self, cx: i32, bottom: i32, mon: &RECT, visible: bool) {
        unsafe {
            if !visible {
                if self.shown {
                    ShowWindow(self.hwnd, SW_HIDE);
                    self.shown = false;
                }
                return;
            }
            let x = (cx - self.w / 2).clamp(mon.left, (mon.right - self.w).max(mon.left));
            let y = (bottom - self.h).max(mon.top);
            let pos = POINT { x, y };
            let size = SIZE {
                cx: self.w,
                cy: self.h,
            };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            UpdateLayeredWindow(
                self.hwnd,
                null_mut(),
                &pos,
                &size,
                self.dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );
            if !self.shown {
                ShowWindow(self.hwnd, SW_SHOWNOACTIVATE);
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
                self.shown = true;
            }
        }
    }

    /// Điểm ảnh của bong bóng (dùng cho `--snapshot`).
    pub fn pixels(&self) -> Vec<u32> {
        unsafe { std::slice::from_raw_parts(self.bits, (self.w * self.h) as usize).to_vec() }
    }
}
