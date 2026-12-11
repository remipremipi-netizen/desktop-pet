// Stick Duel: hai võ sĩ stickman nét mực đánh nhau liên tục trên taskbar Windows.
// Chạy bằng quyền người dùng thường; cài đặt chỉ lưu trong HKCU.
//
// Chuột trái: kéo thả / ném võ sĩ (bấm nhẹ để lộn nhào). Chuột phải: menu võ sĩ (tung chiêu).
// Icon khay: tạm dừng, kích thước, thành tích, thoát.

#![windows_subsystem = "windows"]
#![allow(clippy::too_many_arguments, clippy::manual_range_contains, clippy::manual_is_multiple_of)]

mod fight;
mod gfx;
mod skel;
#[allow(dead_code)]
mod sys;

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use fight::{Duel, NAMES, SKILLS};
use gfx::Canvas;
use sys::wide;

const STAGE_CLASS: &str = "StickDuelStage";
const TRAY_CLASS: &str = "StickDuelTray";
const WM_TRAY: u32 = WM_APP + 1;
const WM_ADD: u32 = WM_APP + 2;

// Menu khay
const M_PAUSE: i32 = 1;
const M_HIDE: i32 = 2;
const M_STATS: i32 = 5;
const M_AUTOSTART: i32 = 6;
const M_RESET: i32 = 7;
const M_HPBAR: i32 = 8;
const M_JOLT: i32 = 10;
const M_QUIT: i32 = 9;
const M_SIZE: i32 = 20;
const SIZES: [(&str, f32); 4] = [("Rất nhỏ", 0.45), ("Nhỏ", 0.6), ("Vừa", 0.8), ("Lớn", 1.05)];
// Menu võ sĩ
const M_FLIP: i32 = 50;
// Tung chiêu: M_SKILL + chỉ số trong SKILLS.
const M_SKILL: i32 = 60;
/// Một bước mô phỏng (60 Hz).
const STEP: f64 = 1.0 / 60.0;

struct App {
    tray: HWND,
    stage: HWND,
    icon: HICON,
    taskbar_msg: u32,
    duel: Duel,
    cv: Canvas,
    dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    /// Vùng làm việc (trừ taskbar) của màn hình đang dùng.
    area: RECT,
    dpi: i32,
    size: usize,
    user_hidden: bool,
    fs_hidden: bool,
    shown: bool,
    tick: u64,
    tip: String,
    drag: Option<(usize, POINT, bool)>,
    menu_target: Option<usize>,
    /// Cửa sổ đang bị rung: (hwnd, vị trí gốc, khung đã chạy, biên độ px).
    shakes: Vec<(HWND, RECT, i32, f32)>,
    jolt_on: bool,
    /// Lần cập nhật tới phải đẩy cả cửa sổ (mới hiện / đổi kích thước).
    full_next: bool,
    last_rect: Option<(i32, i32, i32, i32)>,
    last: std::time::Instant,
    acc: f64,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Chạy `f` với App nếu đang không bị mượn (tránh panic khi gọi lồng nhau từ wndproc).
fn with_app<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| match cell.try_borrow_mut() {
        Ok(mut b) => b.as_mut().map(f),
        Err(_) => None,
    })
}

impl App {
    fn hu(&self) -> f32 {
        90.0 * self.dpi as f32 / 96.0 * SIZES[self.size].1
    }

    /// Tạo lại bộ đệm vẽ theo vùng làm việc hiện tại.
    unsafe fn rebuild_surface(&mut self) {
        let w = (self.area.right - self.area.left).max(1);
        let h = (self.area.bottom - self.area.top).max(1);
        if !self.bmp.is_null() {
            DeleteObject(self.bmp);
        }
        let (bmp, bits) = sys::create_dib(w, h);
        SelectObject(self.dc, bmp);
        self.bmp = bmp;
        self.bits = bits;
        self.cv = Canvas::new(w, h);
        let hu = self.hu();
        self.duel.resize(w as f32, h as f32, hu);
        self.last_rect = None;
        self.full_next = true;
    }

    unsafe fn apply_visibility(&mut self) {
        let show = !self.user_hidden && !self.fs_hidden;
        if show != self.shown {
            self.shown = show;
            if !show {
                // Giữ last_rect: lần hiện lại sẽ xoá nốt hình cũ trong bộ đệm.
                ShowWindow(self.stage, SW_HIDE);
                self.full_next = true;
            }
        }
    }

    /// Nóc các cửa sổ đang mở thành chỗ đứng / leo (phần mép trên không bị che).
    /// Bắt đầu rung một cửa sổ (đang rung thì chỉ tăng biên độ, không đọc lại vị trí).
    fn start_shake(&mut self, hwnd: HWND, k: f32) {
        let amp = (self.hu() * 0.07 * k).clamp(2.0, 9.0);
        if let Some(s) = self.shakes.iter_mut().find(|s| s.0 == hwnd) {
            s.2 = 0;
            s.3 = s.3.max(amp);
            return;
        }
        unsafe {
            if IsWindow(hwnd) == 0 || IsZoomed(hwnd) != 0 || IsIconic(hwnd) != 0 {
                return;
            }
            let mut r: RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut r) == 0 {
                return;
            }
            self.shakes.push((hwnd, r, 0, amp));
        }
    }

    /// Mỗi khung: lắc qua lại tắt dần, xong thì trả cửa sổ về đúng chỗ cũ.
    fn run_shakes(&mut self) {
        let flags = SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS;
        for s in self.shakes.iter_mut() {
            s.2 += 1;
            let t = s.2 as f32;
            let done = s.2 >= 14;
            let (dx, dy) = if done { (0, 0) } else {
                let d = s.3 * (1.0 - t / 14.0);
                ((d * (t * 2.3).sin()).round() as i32, (d * 0.5 * (t * 3.1).cos()).round() as i32)
            };
            unsafe {
                SetWindowPos(s.0, null_mut(), s.1.left + dx, s.1.top + dy, 0, 0, flags);
            }
        }
        self.shakes.retain(|s| s.2 < 14);
    }

    fn update_platforms(&mut self) {
        let wins = sys::enum_windows();
        let a = self.area;
        let mut out = Vec::new();
        for (i, p) in wins.iter().enumerate() {
            let r = p.rect;
            if !p.platform || r.top <= a.top + 10 || r.top >= a.bottom - 40 || r.right <= a.left || r.left >= a.right {
                continue;
            }
            // Đoạn dài nhất của mép trên không bị cửa sổ khác che.
            let (mut best, mut run): ((i32, i32), Option<i32>) = ((0, 0), None);
            let x1 = r.right.min(a.right);
            let mut x = r.left.max(a.left);
            while x <= x1 {
                let ok = x < x1 && sys::plat_ok(&wins, i, x as f32, &a);
                match (ok, run) {
                    (true, None) => run = Some(x),
                    (false, Some(s0)) => {
                        if x - s0 > best.1 - best.0 {
                            best = (s0, x);
                        }
                        run = None;
                    }
                    _ => {}
                }
                x += 8;
            }
            if best.1 - best.0 < 80 {
                continue;
            }
            out.push(fight::Plat {
                key: p.hwnd as isize,
                l: (best.0 - a.left) as f32,
                r: (best.1 - a.left) as f32,
                top: (r.top - a.top) as f32,
                bottom: (r.bottom.min(a.bottom) - a.top) as f32,
            });
            if out.len() >= 16 {
                break;
            }
        }
        self.duel.set_plats(out);
    }

    fn tick(&mut self) {
        self.tick += 1;
        let t = self.tick;
        unsafe {
            if t % 30 == 0 {
                self.fs_hidden = sys::foreground_fullscreen();
                self.apply_visibility();
            }
            if !self.shown {
                return;
            }
            // Đổi độ phân giải / taskbar dời chỗ.
            if t % 120 == 0 {
                let (area, _) = sys::monitor_at(self.area.left + 10, self.area.top + 10);
                if area.left != self.area.left || area.top != self.area.top || area.right != self.area.right || area.bottom != self.area.bottom {
                    self.area = area;
                    self.rebuild_surface();
                }
                SetWindowPos(self.stage, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        if t % 15 == 1 {
            self.update_platforms();
        }
        let c = sys::cursor_pos();
        self.duel.cursor = ((c.x - self.area.left) as f32, (c.y - self.area.top) as f32);
        self.duel.update();
        let jolts: Vec<(isize, f32)> = self.duel.jolts.drain(..).collect();
        if self.jolt_on {
            for (key, k) in jolts {
                self.start_shake(key as HWND, k);
            }
        }
        self.run_shakes();
        let evs: Vec<usize> = self.duel.events.drain(..).collect();
        for w in evs {
            sys::set_setting(&format!("W{}", w), self.duel.f[w].wins);
        }
    }

    /// Chạy mô phỏng đúng 60 bước/giây theo đồng hồ thật, vẽ một lần sau mỗi lượt có bước mới.
    fn pump(&mut self) {
        let now = std::time::Instant::now();
        let dt = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        self.acc = (self.acc + dt).min(0.1);
        let mut n = 0;
        while self.acc >= STEP {
            self.acc -= STEP;
            self.tick();
            n += 1;
        }
        if n > 0 && self.shown {
            self.present();
        }
    }

    /// Vẽ rồi đẩy lên cửa sổ layered. Cửa sổ giữ nguyên kích thước toàn vùng làm việc
    /// (không đổi cỡ mỗi khung - việc đổi cỡ liên tục làm DWM cấp lại bộ đệm và gây giật);
    /// chỉ báo cho DWM phần bẩn (vùng có hình lần này hợp với lần trước).
    fn present(&mut self) {
        self.cv.clear();
        self.duel.render(&mut self.cv);
        let w = self.cv.w;
        let cur = self.cv.dirty;
        let Some((cx0, cy0, cx1, cy1)) = (match (cur, self.last_rect) {
            (Some((a, b, c, d)), Some((e, f, g, h))) => Some((a.min(e), b.min(f), c.max(g), d.max(h))),
            (Some(r), None) | (None, Some(r)) => Some(r),
            (None, None) => None,
        }) else {
            return;
        };
        unsafe {
            let n = (self.cv.w * self.cv.h) as usize;
            let dst = std::slice::from_raw_parts_mut(self.bits, n);
            for y in cy0..cy1 {
                let r = (y * w) as usize;
                let (a, b) = (r + cx0 as usize, r + cx1 as usize);
                dst[a..b].copy_from_slice(&self.cv.px[a..b]);
            }
            if cur.is_none() {
                // Không còn gì để vẽ: bộ đệm đã sạch, ẩn cửa sổ.
                ShowWindow(self.stage, SW_HIDE);
                self.last_rect = None;
                self.full_next = true;
                return;
            }
            let pos = POINT { x: self.area.left, y: self.area.top };
            let size = SIZE { cx: self.cv.w, cy: self.cv.h };
            let src = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            let dirty = RECT { left: cx0, top: cy0, right: cx1, bottom: cy1 };
            let info = UPDATELAYEREDWINDOWINFO {
                cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
                hdcDst: null_mut(),
                pptDst: &pos,
                psize: &size,
                hdcSrc: self.dc,
                pptSrc: &src,
                crKey: 0,
                pblend: &blend,
                dwFlags: ULW_ALPHA,
                prcDirty: if self.full_next { std::ptr::null() } else { &dirty },
            };
            if UpdateLayeredWindowIndirect(self.stage, &info) == 0 && !self.full_next {
                // Lỡ lệch kích thước (đổi độ phân giải...): cập nhật cả cửa sổ.
                let info = UPDATELAYEREDWINDOWINFO { prcDirty: std::ptr::null(), ..info };
                UpdateLayeredWindowIndirect(self.stage, &info);
            }
            if self.full_next {
                ShowWindow(self.stage, SW_SHOWNOACTIVATE);
                SetWindowPos(self.stage, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
            self.full_next = false;
        }
        self.last_rect = cur;
    }

    fn to_arena(&self, p: POINT) -> (f32, f32) {
        ((p.x - self.area.left) as f32, (p.y - self.area.top) as f32)
    }

    fn stats_text(&self) -> String {
        let (a, b) = (self.duel.f[0].wins, self.duel.f[1].wins);
        let mut t = String::from("THÀNH TÍCH\n\n");
        t += &format!("• {} (khăn đỏ): thắng {} trận\n", NAMES[0], a);
        t += &format!("• {} (khăn xanh): thắng {} trận\n\n", NAMES[1], b);
        t += "Kỹ năng (mỗi lần tung chiêu chọn ngẫu nhiên):\n";
        for (_, name, _) in SKILLS.iter() {
            t += &format!("   – {}\n", name);
        }
        t += &format!("   – {} (tự động khi sắp trúng đòn)\n", fight::SUBST_NAME);
        t
    }

    unsafe fn tray_icon(&self, msg: u32) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.tray;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = self.icon;
        copy_wide(&mut nid.szTip, &self.tip);
        Shell_NotifyIconW(msg, &nid);
    }
}

fn copy_wide(dst: &mut [u16], s: &str) {
    let mut n = 0;
    for c in s.encode_utf16() {
        if n + 1 >= dst.len() {
            break;
        }
        dst[n] = c;
        n += 1;
    }
    dst[n] = 0;
}

/// Icon khay: một võ sĩ khăn đỏ (32x32).
unsafe fn make_icon() -> HICON {
    let size = 32;
    let mut cv = Canvas::new(size, size);
    fight::draw_icon(&mut cv, 16.0, 31.0, 30.0);
    let (color, bits) = sys::create_dib(size, size);
    std::ptr::copy_nonoverlapping(cv.px.as_ptr(), bits, (size * size) as usize);
    let mask = CreateBitmap(size, size, 1, 1, null());
    let ii = ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color };
    let icon = CreateIconIndirect(&ii);
    DeleteObject(mask);
    DeleteObject(color);
    icon
}

struct MenuBuilder {
    menu: HMENU,
    labels: Vec<Vec<u16>>,
}

impl MenuBuilder {
    unsafe fn new() -> Self {
        MenuBuilder { menu: CreatePopupMenu(), labels: Vec::new() }
    }
    unsafe fn item(&mut self, id: i32, text: &str, enabled: bool, checked: bool) {
        let label = wide(text);
        let mut flags = MF_STRING;
        if !enabled {
            flags |= MF_GRAYED;
        }
        if checked {
            flags |= MF_CHECKED;
        }
        AppendMenuW(self.menu, flags, id as usize, label.as_ptr());
        self.labels.push(label);
    }
    unsafe fn sep(&mut self) {
        AppendMenuW(self.menu, MF_SEPARATOR, 0, null());
    }
    unsafe fn submenu(&mut self, sub: MenuBuilder, text: &str) {
        let label = wide(text);
        AppendMenuW(self.menu, MF_POPUP, sub.menu as usize, label.as_ptr());
        self.labels.push(label);
        self.labels.extend(sub.labels);
    }
    /// Hiện menu tại con trỏ, trả về id được chọn (0 nếu huỷ).
    unsafe fn show(self, owner: HWND) -> i32 {
        let pt = sys::cursor_pos();
        SetForegroundWindow(owner);
        let cmd = TrackPopupMenu(self.menu, TPM_RETURNCMD | TPM_RIGHTBUTTON, pt.x, pt.y, 0, owner, null());
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(self.menu);
        cmd
    }
}

fn handle_cmd(cmd: i32, tray: HWND) {
    if cmd == 0 {
        return;
    }
    if cmd == M_QUIT {
        unsafe { DestroyWindow(tray) };
        return;
    }
    if cmd == M_STATS {
        let text = with_app(|a| a.stats_text()).unwrap_or_default();
        unsafe {
            let t = wide(&text);
            let title = wide("Stick Duel — Thành tích");
            MessageBoxW(null_mut(), t.as_ptr(), title.as_ptr(), MB_OK | MB_ICONINFORMATION);
        }
        return;
    }
    with_app(|a| {
        let target = a.menu_target.take();
        match cmd {
            M_PAUSE => {
                a.duel.paused = !a.duel.paused;
                sys::set_setting("Paused", a.duel.paused as u32);
            }
            M_HIDE => {
                a.user_hidden = !a.user_hidden;
                unsafe { a.apply_visibility() };
            }
            M_RESET => {
                for i in 0..2 {
                    a.duel.f[i].wins = 0;
                    sys::set_setting(&format!("W{}", i), 0);
                }
            }
            M_AUTOSTART => sys::set_autostart(!sys::autostart_enabled()),
            M_JOLT => {
                a.jolt_on = !a.jolt_on;
                sys::set_setting("Jolt", a.jolt_on as u32);
            }
            M_HPBAR => {
                a.duel.show_hp = !a.duel.show_hp;
                sys::set_setting("HpBar", a.duel.show_hp as u32);
            }
            c if (M_SIZE..M_SIZE + SIZES.len() as i32).contains(&c) => {
                a.size = (c - M_SIZE) as usize;
                sys::set_setting("Size", a.size as u32);
                let hu = a.hu();
                let (w, h) = (a.duel.w, a.duel.h);
                a.duel.resize(w, h, hu);
            }
            M_FLIP => {
                if let Some(i) = target {
                    a.duel.poke(i);
                }
            }
            c if (M_SKILL..M_SKILL + SKILLS.len() as i32).contains(&c) => {
                if let Some(i) = target {
                    a.duel.paused = false;
                    a.duel.force_skill(i, SKILLS[(c - M_SKILL) as usize].0);
                }
            }
            _ => {}
        }
    });
}

unsafe fn show_tray_menu(tray: HWND) {
    let Some((hidden, paused, size, bars, jolt)) = with_app(|a| (a.user_hidden, a.duel.paused, a.size, a.duel.show_hp, a.jolt_on)) else {
        return;
    };
    let mut m = MenuBuilder::new();
    m.item(M_PAUSE, if paused { "Tiếp tục đánh" } else { "Tạm dừng (cho nghỉ)" }, true, false);
    let mut sz = MenuBuilder::new();
    for (i, (name, _)) in SIZES.iter().enumerate() {
        sz.item(M_SIZE + i as i32, name, true, size == i);
    }
    m.submenu(sz, "Kích thước");
    m.item(M_HIDE, if hidden { "Hiện võ sĩ" } else { "Ẩn võ sĩ" }, true, false);
    m.item(M_HPBAR, "Hiện thanh máu", true, bars);
    m.item(M_JOLT, "Rung cửa sổ khi trúng đòn", true, jolt);
    m.sep();
    m.item(M_STATS, "Thành tích...", true, false);
    m.item(M_RESET, "Xoá thành tích", true, false);
    m.item(M_AUTOSTART, "Khởi động cùng Windows", true, sys::autostart_enabled());
    m.sep();
    m.item(M_QUIT, "Thoát", true, false);
    let cmd = m.show(tray);
    handle_cmd(cmd, tray);
}

unsafe fn show_fighter_menu(tray: HWND, i: usize) {
    let Some((wins, paused, bars)) = with_app(|a| {
        a.menu_target = Some(i);
        (a.duel.f[i].wins, a.duel.paused, a.duel.show_hp)
    }) else {
        return;
    };
    let mut m = MenuBuilder::new();
    m.item(0, &format!("{} — thắng {} trận", NAMES[i], wins), false, false);
    m.sep();
    let mut sub = MenuBuilder::new();
    for (k, (_, name, _)) in SKILLS.iter().enumerate() {
        sub.item(M_SKILL + k as i32, name, true, false);
    }
    m.submenu(sub, "Tung chiêu");
    m.item(M_FLIP, "Lộn nhào", true, false);
    m.item(M_HPBAR, "Hiện thanh máu", true, bars);
    m.sep();
    m.item(M_PAUSE, if paused { "Tiếp tục đánh" } else { "Tạm dừng (cho nghỉ)" }, true, false);
    let cmd = m.show(tray);
    handle_cmd(cmd, tray);
}

unsafe extern "system" fn stage_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let pt = sys::cursor_pos();
            let hit = with_app(|a| {
                let (x, y) = a.to_arena(pt);
                let id = a.duel.fighter_at(x, y);
                if let Some(id) = id {
                    a.drag = Some((id, pt, false));
                }
                id.is_some()
            })
            .unwrap_or(false);
            if hit {
                SetCapture(hwnd);
            }
            0
        }
        WM_MOUSEMOVE => {
            let pt = sys::cursor_pos();
            with_app(|a| {
                if let Some((id, start, moved)) = a.drag {
                    if !moved && (pt.x - start.x).abs() + (pt.y - start.y).abs() > 5 {
                        a.duel.grab(id);
                        a.drag = Some((id, start, true));
                    }
                }
            });
            0
        }
        WM_LBUTTONUP | WM_CAPTURECHANGED => {
            with_app(|a| {
                if let Some((id, _, moved)) = a.drag.take() {
                    if moved {
                        a.duel.release();
                    } else if msg == WM_LBUTTONUP {
                        a.duel.poke(id);
                    }
                }
            });
            if msg == WM_LBUTTONUP {
                ReleaseCapture();
            }
            0
        }
        WM_RBUTTONUP => {
            let pt = sys::cursor_pos();
            if let Some((tray, Some(id))) = with_app(|a| {
                let (x, y) = a.to_arena(pt);
                (a.tray, a.duel.fighter_at(x, y))
            }) {
                show_fighter_menu(tray, id);
            }
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE as LRESULT,
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

unsafe extern "system" fn tray_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_TIMER => {
            with_app(|a| a.pump());
            0
        }
        WM_TRAY => {
            let ev = (lp as u32) & 0xFFFF;
            if ev == WM_RBUTTONUP || ev == WM_LBUTTONUP {
                show_tray_menu(hwnd);
            }
            0
        }
        WM_ADD => {
            with_app(|a| {
                a.user_hidden = false;
                a.duel.paused = false;
                a.apply_visibility();
            });
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            with_app(|a| a.tray_icon(NIM_DELETE));
            PostQuitMessage(0);
            0
        }
        _ => {
            let is_taskbar_created = with_app(|a| a.taskbar_msg == msg).unwrap_or(false);
            if is_taskbar_created && msg != 0 {
                with_app(|a| a.tray_icon(NIM_ADD));
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

fn main() {
    unsafe {
        SetProcessDPIAware();

        // Chỉ một bản chạy; chạy thêm lần nữa thì hiện lại võ sĩ.
        let mutex_name = wide("Local\\StickDuelSingleInstance");
        let _mutex = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let cls = wide(TRAY_CLASS);
            let other = FindWindowW(cls.as_ptr(), null());
            if !other.is_null() {
                PostMessageW(other, WM_ADD, 0, 0);
            }
            return;
        }

        let hinst = GetModuleHandleW(null());
        let icon = make_icon();
        let stage_cls = wide(STAGE_CLASS);
        let tray_cls = wide(TRAY_CLASS);
        for (cls, proc_) in [
            (&stage_cls, stage_wndproc as unsafe extern "system" fn(_, _, _, _) -> _),
            (&tray_cls, tray_wndproc),
        ] {
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(proc_),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: icon,
                hCursor: LoadCursorW(null_mut(), IDC_HAND),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: cls.as_ptr(),
            };
            RegisterClassW(&wc);
        }
        let title = wide("Stick Duel");
        let tray = CreateWindowExW(0, tray_cls.as_ptr(), title.as_ptr(), WS_OVERLAPPED, 0, 0, 0, 0, null_mut(), null_mut(), hinst, null());
        let stage = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            stage_cls.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            null_mut(),
            null_mut(),
            hinst,
            null(),
        );
        let tb = wide("TaskbarCreated");
        let taskbar_msg = RegisterWindowMessageW(tb.as_ptr());
        let screen = GetDC(null_mut());
        let dpi = GetDeviceCaps(screen, LOGPIXELSX as i32);
        ReleaseDC(null_mut(), screen);
        // Màn hình chính.
        let (area, _) = sys::monitor_at(0, 0);
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        let size = (sys::get_setting("Size", 1) as usize).min(SIZES.len() - 1);
        let mut app = App {
            tray,
            stage,
            icon,
            taskbar_msg,
            duel: Duel::new(1.0, 1.0, 90.0, seed),
            cv: Canvas::new(1, 1),
            dc: CreateCompatibleDC(null_mut()),
            bmp: null_mut(),
            bits: null_mut(),
            area,
            dpi,
            size,
            user_hidden: false,
            fs_hidden: false,
            shown: true,
            tick: 0,
            tip: "Stick Duel — 2 võ sĩ đánh nhau".to_string(),
            drag: None,
            menu_target: None,
            shakes: Vec::new(),
            jolt_on: true,
            full_next: true,
            last_rect: None,
            last: std::time::Instant::now(),
            acc: 0.0,
        };
        app.rebuild_surface();
        // Bắt đầu ở giữa màn hình.
        let (w, h, hu) = (app.duel.w, app.duel.h, app.duel.hu);
        app.duel = Duel::new(w, h, hu, seed);
        app.duel.paused = sys::get_setting("Paused", 0) != 0;
        app.duel.show_hp = sys::get_setting("HpBar", 0) != 0;
        app.jolt_on = sys::get_setting("Jolt", 1) != 0;
        for i in 0..2 {
            app.duel.f[i].wins = sys::get_setting(&format!("W{}", i), 0);
        }
        app.tray_icon(NIM_ADD);
        APP.with(|c| *c.borrow_mut() = Some(app));

        // Tăng độ phân giải hẹn giờ của Windows (mặc định ~15,6 ms làm SetTimer(16) chỉ chạy ~32 khung/giây).
        windows_sys::Win32::Media::timeBeginPeriod(1);
        SetTimer(tray, 1, 5, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        windows_sys::Win32::Media::timeEndPeriod(1);
        let app = APP.with(|c| c.borrow_mut().take());
        if let Some(a) = app {
            DestroyWindow(a.stage);
            DeleteDC(a.dc);
            DeleteObject(a.bmp);
        }
    }
}
