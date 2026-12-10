// Con mồi cho mèo săn: chuột chạy dưới đất, bướm bay lượn, ruồi vo ve.
// Mỗi con là một cửa sổ layered nhỏ, xuyên chuột (không chặn click của người dùng).

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::draw::{self, Canvas};
use crate::sys::{self, wide};

pub const PREY_CLASS: &str = "DesktopCatPrey";
/// Lưới vẽ của con mồi (ô).
const CW: i32 = 16;
const CH: i32 = 9;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Mouse,
    Butterfly,
    Fly,
}

impl Kind {
    pub fn code(self) -> u8 {
        match self {
            Kind::Mouse => 0,
            Kind::Butterfly => 1,
            Kind::Fly => 2,
        }
    }
}

/// Thông tin con mồi gửi cho mèo.
#[derive(Clone, Copy)]
pub struct PreyInfo {
    pub id: u32,
    pub kind: Kind,
    pub cx: f32,
    pub cy: f32,
    /// Chạm đất (chuột) hay đang bay.
    pub ground: bool,
}

pub struct Prey {
    pub id: u32,
    pub kind: Kind,
    hwnd: HWND,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    scale: i32,
    w: i32,
    h: i32,
    /// Tâm (x) và đáy (y) của con mồi, toạ độ màn hình.
    x: f32,
    y: f32,
    vx: f32,
    dir: i32,
    tick: u64,
    rng: u64,
    area: RECT,
    /// Đứng yên (đánh hơi) thêm bao nhiêu khung hình.
    pause: i32,
    /// Hết giờ này thì bỏ đi (chạy ra khỏi màn hình / bay mất).
    life: i32,
    leaving: bool,
    /// Đang hoảng sợ chạy trốn.
    scared: i32,
    pub gone: bool,
    color: u32,
    last: Option<(u64, i32, i32)>,
    visible: bool,
}

impl Drop for Prey {
    fn drop(&mut self) {
        unsafe {
            DestroyWindow(self.hwnd);
            DeleteDC(self.dc);
            DeleteObject(self.bmp);
        }
    }
}

impl Prey {
    /// Thả con mồi gần (near_x) trên màn hình chứa điểm đó.
    pub fn new(id: u32, kind: Kind, cat_scale: i32, near_x: f32, near_y: f32, seed: u64, visible: bool) -> Prey {
        let scale = (cat_scale * 2 / 3).max(1);
        let (w, h) = (CW * scale, CH * scale);
        unsafe {
            let cls = wide(PREY_CLASS);
            let title = wide("");
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TRANSPARENT,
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
            let dc = CreateCompatibleDC(null_mut());
            let (bmp, bits) = sys::create_dib(w, h);
            SelectObject(dc, bmp);
            let (area, _) = sys::monitor_at(near_x as i32, near_y as i32);
            let mut p = Prey {
                id,
                kind,
                hwnd,
                dc,
                bmp,
                bits,
                scale,
                w,
                h,
                x: 0.0,
                y: 0.0,
                vx: 0.0,
                dir: 1,
                tick: 0,
                rng: seed | 1,
                area,
                pause: 0,
                life: 60 * 90,
                leaving: false,
                scared: 0,
                gone: false,
                color: 0,
                last: None,
                visible,
            };
            p.color = p.rand(0, 3) as u32;
            let sf = p.sf();
            match kind {
                Kind::Mouse => {
                    // Chui ra từ mép màn hình gần nhất, chạy vào.
                    let left = near_x - area.left as f32 <= area.right as f32 - near_x;
                    p.dir = if left { 1 } else { -1 };
                    p.x = if left { area.left as f32 - 10.0 } else { area.right as f32 + 10.0 };
                    p.y = area.bottom as f32;
                }
                _ => {
                    p.x = near_x + p.randf(-200.0, 200.0) * sf;
                    p.x = p.x.clamp(area.left as f32 + 40.0, (area.right as f32 - 40.0).max(area.left as f32 + 41.0));
                    p.y = area.bottom as f32 - p.randf(120.0, 220.0) * sf;
                    p.dir = if p.rand(0, 2) == 0 { -1 } else { 1 };
                }
            }
            p.render();
            if visible {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            p
        }
    }

    fn sf(&self) -> f32 {
        self.scale as f32 * 1.5 / 4.0
    }

    fn next(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn rand(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next() % (hi - lo).max(1) as u64) as i32
    }

    fn randf(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next() % 10_000) as f32 / 10_000.0 * (hi - lo)
    }

    pub fn info(&self) -> PreyInfo {
        let cy = match self.kind {
            Kind::Mouse => self.y - 2.0 * self.scale as f32,
            _ => self.y - 4.0 * self.scale as f32,
        };
        PreyInfo {
            id: self.id,
            kind: self.kind,
            cx: self.x,
            cy,
            ground: self.kind == Kind::Mouse,
        }
    }

    pub fn set_visible(&mut self, show: bool) {
        self.visible = show;
        unsafe {
            ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
    }

    /// Cập nhật; `cats` = (tâm x, chân y) của các con mèo.
    pub fn update(&mut self, cats: &[(f32, f32)]) {
        self.tick += 1;
        let sf = self.sf();
        let a = self.area;
        let (l, r) = (a.left as f32, a.right as f32);
        self.life -= 1;
        if self.life <= 0 {
            self.leaving = true;
        }
        // Mèo gần quá thì hoảng.
        let me = self.info();
        let near = cats
            .iter()
            .map(|&(cx, feet)| ((cx - me.cx).abs(), cx, feet))
            .filter(|&(dx, _, feet)| dx < 50.0 * sf && (feet - me.cy).abs() < 120.0 * sf)
            .min_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        if let Some((_, cx, _)) = near {
            if self.scared == 0 {
                self.dir = if cx > self.x { -1 } else { 1 };
            }
            self.scared = 40;
        } else if self.scared > 0 {
            self.scared -= 1;
        }
        match self.kind {
            Kind::Mouse => {
                self.y = a.bottom as f32;
                if self.pause > 0 && self.scared == 0 && !self.leaving {
                    self.pause -= 1;
                } else {
                    let sp = if self.scared > 0 || self.leaving { 2.8 } else { 1.0 } * sf;
                    self.x += self.dir as f32 * sp;
                    if !self.leaving && self.scared == 0 && self.rand(0, 140) == 0 {
                        self.pause = self.rand(30, 120);
                        if self.rand(0, 3) == 0 {
                            self.dir = -self.dir;
                        }
                    }
                }
                if !self.leaving {
                    if self.x < l + 20.0 {
                        self.dir = 1;
                    } else if self.x > r - 20.0 {
                        self.dir = -1;
                    }
                } else if self.x < l - 60.0 || self.x > r + 60.0 {
                    self.gone = true;
                }
            }
            Kind::Butterfly | Kind::Fly => {
                let fly = self.kind == Kind::Fly;
                let base = if fly { 1.6 } else { 0.7 } * sf;
                let sp = if self.scared > 0 { base * 2.2 } else { base };
                // Hướng ngang đổi ngẫu nhiên, dao động lên xuống.
                if self.rand(0, if fly { 50 } else { 160 }) == 0 {
                    self.dir = -self.dir;
                }
                self.vx = self.vx * 0.9 + self.dir as f32 * sp * 0.1;
                let wobble = (self.tick as f32 * if fly { 0.4 } else { 0.08 }).sin() * if fly { 1.6 } else { 0.9 } * sf;
                let lift = if self.scared > 0 || self.leaving { -1.4 * sf } else { 0.0 };
                let top = a.bottom as f32 - 260.0 * sf;
                let bottom = a.bottom as f32 - 30.0 * sf;
                let pull = if self.y > bottom { -0.6 * sf } else if self.y < top && !self.leaving { 0.6 * sf } else { 0.0 };
                self.x += self.vx;
                self.y += wobble * 0.5 + lift + pull;
                if !self.leaving {
                    if self.x < l + 30.0 {
                        self.dir = 1;
                    } else if self.x > r - 30.0 {
                        self.dir = -1;
                    }
                } else if self.y < a.top as f32 - 40.0 {
                    self.gone = true;
                }
            }
        }
        self.render();
    }

    fn render(&mut self) {
        let n = (self.w * self.h) as usize;
        // SAFETY: `bits` trỏ tới DIB w*h pixel do con mồi sở hữu.
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, n) };
        buf.fill(0);
        let mut cv = Canvas::new(buf, self.w, self.h, self.scale);
        let moving = self.pause == 0 || self.scared > 0;
        let frame = match self.kind {
            Kind::Mouse => {
                if moving {
                    (self.tick / 4) as u32
                } else {
                    0
                }
            }
            _ => self.color,
        };
        let wing = (self.tick / if self.kind == Kind::Fly { 2 } else { 7 }) as u32;
        draw::prey(&mut cv, self.kind.code(), self.dir < 0, frame, wing);
        // Vị trí cửa sổ: tâm ngang = x, đáy = y (chuột), bướm/ruồi lấy giữa.
        let px = self.x as i32 - self.w / 2;
        let py = match self.kind {
            Kind::Mouse => self.y as i32 - 7 * self.scale,
            _ => self.y as i32 - 5 * self.scale,
        };
        // SAFETY: như trên.
        let frame_buf = unsafe { std::slice::from_raw_parts(self.bits, n) };
        sys::present(self.hwnd, self.dc, px, py, self.w, self.h, frame_buf, &mut self.last);
    }
}
