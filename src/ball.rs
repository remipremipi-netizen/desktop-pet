// Cuộn len: cửa sổ layered riêng, lăn nảy trên màn hình; mèo đuổi theo và vờn,
// người dùng kéo/ném được bằng chuột.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::draw::Canvas;
use crate::sys::{self, wide};

pub const BALL_CLASS: &str = "DesktopCatBall";
/// Đường kính bóng, tính bằng ô pixel.
const CELLS: i32 = 10;
const GRAVITY: f32 = 0.45;

pub struct Ball {
    pub hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    scale: i32,
    size: i32,
    /// Góc trên-trái, toạ độ màn hình.
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    angle: f32,
    area: RECT,
    dragging: bool,
    drag_off: POINT,
    drag_last: POINT,
    drag_vx: f32,
    drag_vy: f32,
    /// Số khung hình liền nằm yên (để tự cất bóng).
    pub still: u32,
    visible: bool,
}

impl Drop for Ball {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
        }
    }
}

impl Ball {
    /// Tạo bóng, tâm ở (cx, cy).
    pub fn new(scale: i32, cx: f32, cy: f32, visible: bool) -> Ball {
        unsafe {
            let size = CELLS * scale;
            let cls = wide(BALL_CLASS);
            let title = wide("");
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                cls.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                size,
                size,
                null_mut(),
                null_mut(),
                GetModuleHandleW(null()),
                null(),
            );
            let dc = CreateCompatibleDC(null_mut());
            let (bmp, bits) = sys::create_dib(size, size);
            SelectObject(dc, bmp);
            let (area, _) = sys::monitor_at(cx as i32, cy as i32);
            let mut b = Ball {
                hwnd,
                dc,
                bmp,
                bits,
                scale,
                size,
                x: cx - size as f32 / 2.0,
                y: cy - size as f32 / 2.0,
                vx: 0.0,
                vy: 0.0,
                angle: 0.0,
                area,
                dragging: false,
                drag_off: POINT { x: 0, y: 0 },
                drag_last: POINT { x: 0, y: 0 },
                drag_vx: 0.0,
                drag_vy: 0.0,
                still: 0,
                visible,
            };
            b.render();
            if visible {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            b
        }
    }

    fn sf(&self) -> f32 {
        self.scale as f32 / 4.0
    }

    pub fn r(&self) -> f32 {
        self.size as f32 / 2.0
    }

    pub fn cx(&self) -> f32 {
        self.x + self.r()
    }

    pub fn cy(&self) -> f32 {
        self.y + self.r()
    }

    pub fn set_visible(&mut self, show: bool) {
        self.visible = show;
        unsafe {
            ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }

    /// Bị đá: cộng thêm vận tốc.
    pub fn kick(&mut self, vx: f32, vy: f32) {
        if self.dragging {
            return;
        }
        self.vx = vx;
        self.vy = vy;
        self.still = 0;
    }

    pub fn update(&mut self) {
        if self.dragging {
            let c = sys::cursor_pos();
            self.drag_vx = self.drag_vx * 0.5 + (c.x - self.drag_last.x) as f32 * 0.5;
            self.drag_vy = self.drag_vy * 0.5 + (c.y - self.drag_last.y) as f32 * 0.5;
            self.drag_last = c;
            self.still = 0;
            return;
        }
        let sf = self.sf();
        let d = self.size as f32;
        let (area, _) = sys::monitor_at(self.cx() as i32, self.cy() as i32);
        self.area = area;
        self.vy += GRAVITY * sf;
        self.x += self.vx;
        self.y += self.vy;
        let (l, r) = (area.left as f32, area.right as f32 - d);
        if self.x < l || self.x > r {
            self.vx = -self.vx * 0.7;
            self.x = self.x.clamp(l, r.max(l));
        }
        if self.y < area.top as f32 {
            self.y = area.top as f32;
            self.vy = self.vy.abs() * 0.5;
        }
        let floor = area.bottom as f32 - d;
        let on_floor = self.y >= floor;
        if on_floor {
            self.y = floor;
            if self.vy > 1.5 * sf {
                self.vy = -self.vy * 0.6;
            } else {
                self.vy = 0.0;
            }
            self.vx *= 0.94;
            if self.vx.abs() < 0.05 {
                self.vx = 0.0;
            }
        } else {
            self.vx *= 0.995;
        }
        self.angle += self.vx / self.r();
        if self.vx == 0.0 && self.vy == 0.0 {
            self.still += 1;
        } else {
            self.still = 0;
        }
    }

    pub fn render(&mut self) {
        let s = self.scale;
        let n = (self.size * self.size) as usize;
        // SAFETY: `bits` trỏ tới DIB size*size pixel do quả bóng sở hữu.
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, n) };
        buf.fill(0);
        let mut cv = Canvas::new(buf, self.size, self.size, s);
        // Cuộn len: các vòng sợi chéo nhau, xoay theo góc lăn.
        let c = CELLS as f32 / 2.0;
        const YARN: u32 = 0xFFE8_5A7E;
        const YARN_DARK: u32 = 0xFFB8_3A5C;
        const YARN_LIGHT: u32 = 0xFFFF_9AB4;
        for gy in 0..CELLS {
            for gx in 0..CELLS {
                let (dx, dy) = (gx as f32 + 0.5 - c, gy as f32 + 0.5 - c);
                let dist = (dx * dx + dy * dy).sqrt();
                if dist > c {
                    continue;
                }
                let color = if dist > c - 0.9 {
                    YARN_DARK
                } else {
                    let (sa, ca) = self.angle.sin_cos();
                    let u = dx * ca + dy * sa;
                    let v = -dx * sa + dy * ca;
                    let band1 = (u * 1.6).sin() > 0.55;
                    let band2 = ((u * 0.7 + v) * 1.4).sin() > 0.7;
                    if band1 {
                        YARN_DARK
                    } else if band2 {
                        YARN_LIGHT
                    } else {
                        YARN
                    }
                };
                cv.cell(gx, gy, color);
            }
        }
        cv.cell(3, 2, YARN_LIGHT); // ánh sáng
        unsafe {
            let pos = POINT {
                x: self.x as i32,
                y: self.y as i32,
            };
            let size = SIZE {
                cx: self.size,
                cy: self.size,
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
        }
    }

    // ---------- Chuột ----------

    pub fn begin_drag(&mut self) {
        let pt = sys::cursor_pos();
        self.dragging = true;
        self.drag_last = pt;
        self.drag_vx = 0.0;
        self.drag_vy = 0.0;
        self.drag_off = POINT {
            x: pt.x - self.x as i32,
            y: pt.y - self.y as i32,
        };
    }

    pub fn drag_move(&mut self) {
        if self.dragging {
            let pt = sys::cursor_pos();
            self.x = (pt.x - self.drag_off.x) as f32;
            self.y = (pt.y - self.drag_off.y) as f32;
        }
    }

    pub fn end_drag(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        let lim = 26.0 * self.sf();
        self.vx = self.drag_vx.clamp(-lim, lim);
        self.vy = self.drag_vy.clamp(-lim, lim);
    }
}
