// Stick Duel: các võ sĩ stickman sống trên màn hình Windows, thỉnh thoảng lao vào đánh nhau.
// Chạy bằng quyền người dùng thường; cài đặt chỉ lưu trong HKCU.
//
// Chuột trái: kéo thả / ném võ sĩ (bấm nhẹ để nhảy). Chuột phải: menu võ sĩ.
// Icon khay: đấu ngay, tự động đấu, thêm võ sĩ, kích thước, thành tích, thoát.

#![windows_subsystem = "windows"]
#![allow(clippy::too_many_arguments, clippy::manual_range_contains, clippy::manual_is_multiple_of)]

mod arena;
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

use arena::{Arena, Ev, Platform, ROSTER};
use gfx::Canvas;
use sys::wide;

const STAGE_CLASS: &str = "StickDuelStage";
const TRAY_CLASS: &str = "StickDuelTray";
const WM_TRAY: u32 = WM_APP + 1;
const WM_ADD: u32 = WM_APP + 2;
const MAX_FIGHTERS: usize = 8;

// Menu khay
const M_DUEL: i32 = 1;
const M_HIDE: i32 = 2;
const M_NAMES: i32 = 3;
const M_ROAM: i32 = 4;
const M_STATS: i32 = 5;
const M_AUTOSTART: i32 = 6;
const M_QUIT: i32 = 9;
// Tự động đấu: M_AUTO + chỉ số trong AUTO_CHOICES (phút).
const M_AUTO: i32 = 10;
const AUTO_CHOICES: [u32; 5] = [0, 2, 5, 10, 20];
const M_SIZE: i32 = 20;
const SIZES: [(&str, f32); 3] = [("Nhỏ", 0.75), ("Vừa", 1.0), ("Lớn", 1.3)];
// Thêm võ sĩ: M_ADD + kiểu.
const M_ADD: i32 = 30;
// Menu võ sĩ
const M_CHALLENGE: i32 = 50;
const M_MEDITATE: i32 = 51;
const M_SHADOW: i32 = 52;
const M_WAVE: i32 = 53;
const M_STRETCH: i32 = 54;
const M_REMOVE: i32 = 55;
const M_JUMP: i32 = 56;
// Đổi kiểu: M_STYLE + kiểu.
const M_STYLE: i32 = 60;

struct App {
    tray: HWND,
    stage: HWND,
    icon: HICON,
    taskbar_msg: u32,
    arena: Arena,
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
    rng: u64,
    auto_min: u32,
    /// Khung hình tới trận tự động tiếp theo.
    auto_in: u64,
    tip: String,
    drag: Option<(u32, POINT, bool)>,
    menu_target: Option<u32>,
    last_rect: Option<(i32, i32, i32, i32)>,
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
    fn rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn hu(&self) -> f32 {
        80.0 * self.dpi as f32 / 96.0 * SIZES[self.size].1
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
        self.arena.resize(w as f32, h as f32, hu);
        self.last_rect = None;
    }

    fn save_roster(&self) {
        for k in 0..MAX_FIGHTERS {
            let v = self.arena.fighters.iter().filter(|f| !f.guest).nth(k).map(|f| f.style as u32 + 1).unwrap_or(0);
            sys::set_setting(&format!("F{}", k), v);
        }
    }

    fn add_fighter(&mut self, style: Option<usize>) {
        let n = self.arena.fighters.iter().filter(|f| !f.guest).count();
        if n >= MAX_FIGHTERS {
            return;
        }
        let s = style.unwrap_or_else(|| (self.rand() % ROSTER.len() as u64) as usize);
        self.arena.spawn(s, None, false);
        self.save_roster();
    }

    fn update_platforms(&mut self) {
        let a = self.area;
        let plats = sys::enum_windows();
        self.arena.plats = plats
            .iter()
            .enumerate()
            .filter(|(i, p)| {
                let r = p.rect;
                p.platform && r.top > a.top + 10 && r.top < a.bottom - 40 && sys::plat_ok(&plats, *i, ((r.left + r.right) / 2) as f32, &a)
            })
            .map(|(_, p)| Platform {
                key: p.hwnd as isize,
                l: (p.rect.left - a.left) as f32,
                r: (p.rect.right - a.left) as f32,
                top: (p.rect.top - a.top) as f32,
                bottom: (p.rect.bottom - a.top) as f32,
            })
            .collect();
    }

    unsafe fn apply_visibility(&mut self) {
        let show = !self.user_hidden && !self.fs_hidden;
        if show != self.shown {
            self.shown = show;
            if !show {
                ShowWindow(self.stage, SW_HIDE);
                self.last_rect = None;
            }
        }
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
            if t % 15 == 1 {
                self.update_platforms();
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
        // Trận tự động.
        if self.auto_min > 0 && !self.arena.in_duel() {
            if self.auto_in == 0 {
                self.arena.random_duel();
                let base = self.auto_min as u64 * 60 * 60;
                self.auto_in = base / 2 + self.rand() % base;
            } else {
                self.auto_in -= 1;
            }
        }
        let c = sys::cursor_pos();
        self.arena.cursor = ((c.x - self.area.left) as f32, (c.y - self.area.top) as f32);
        self.arena.update();
        let evs: Vec<Ev> = self.arena.events.drain(..).collect();
        for e in evs {
            let Ev::DuelEnd(ws, ls) = e;
            let w = sys::get_setting(&format!("W{}", ws), 0);
            sys::set_setting(&format!("W{}", ws), w + 1);
            let l = sys::get_setting(&format!("L{}", ls), 0);
            sys::set_setting(&format!("L{}", ls), l + 1);
        }
        self.present();
    }

    /// Vẽ rồi đẩy đúng vùng có hình lên cửa sổ layered.
    fn present(&mut self) {
        self.cv.clear();
        self.arena.render(&mut self.cv);
        let Some((x0, y0, x1, y1)) = self.cv.dirty else {
            if self.last_rect.is_some() {
                unsafe { ShowWindow(self.stage, SW_HIDE) };
                self.last_rect = None;
            }
            return;
        };
        let w = self.cv.w;
        // Chép vùng bẩn của lần này và lần trước sang DIB (lần trước để xoá vết cũ).
        let (mut cx0, mut cy0, mut cx1, mut cy1) = (x0, y0, x1, y1);
        if let Some((a, b, c, d)) = self.last_rect {
            cx0 = cx0.min(a);
            cy0 = cy0.min(b);
            cx1 = cx1.max(c);
            cy1 = cy1.max(d);
        }
        unsafe {
            let n = (self.cv.w * self.cv.h) as usize;
            let dst = std::slice::from_raw_parts_mut(self.bits, n);
            for y in cy0..cy1 {
                let r = (y * w) as usize;
                let (a, b) = (r + cx0 as usize, r + cx1 as usize);
                dst[a..b].copy_from_slice(&self.cv.px[a..b]);
            }
            let pos = POINT { x: self.area.left + x0, y: self.area.top + y0 };
            let size = SIZE { cx: x1 - x0, cy: y1 - y0 };
            let src = POINT { x: x0, y: y0 };
            let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.stage, null_mut(), &pos, &size, self.dc, &src, 0, &blend, ULW_ALPHA);
            if self.last_rect.is_none() {
                ShowWindow(self.stage, SW_SHOWNOACTIVATE);
                SetWindowPos(self.stage, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        self.last_rect = Some((x0, y0, x1, y1));
    }

    fn to_arena(&self, p: POINT) -> (f32, f32) {
        ((p.x - self.area.left) as f32, (p.y - self.area.top) as f32)
    }

    fn stats_text(&self) -> String {
        let mut t = String::from("THÀNH TÍCH CÁC VÕ SĨ\n\n");
        let mut rows: Vec<(usize, u32, u32)> = (0..ROSTER.len())
            .map(|i| (i, sys::get_setting(&format!("W{}", i), 0), sys::get_setting(&format!("L{}", i), 0)))
            .collect();
        rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.2.cmp(&b.2)));
        for (i, w, l) in rows {
            let st = &ROSTER[i];
            let rate = (w * 100).checked_div(w + l).unwrap_or(0);
            t += &format!("• {} ({}) — thắng {}, thua {} ({}%)\n", st.name, st.title, w, l, rate);
            t += &format!("    Chiêu: {}, {} · Kết giới: {}\n", st.skills[0].1, st.skills[1].1, st.ult.1);
        }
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

/// Icon khay: một stickman phát sáng (32x32).
unsafe fn make_icon() -> HICON {
    let size = 32;
    let mut cv = Canvas::new(size, size);
    let lk = ROSTER[0].look;
    let p = skel::IDLE;
    let j = skel::joints(&p);
    let pl = skel::Place::new(14.0, 30.0, 28.0, 1.0, &j);
    let lk = skel::Look { body: 0xE8F8FF, ..lk };
    skel::draw(&mut cv, &pl, &p, &lk, 1.0, 0.0, 0);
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

unsafe fn roster_menu(base: i32, current: Option<usize>) -> MenuBuilder {
    let mut sub = MenuBuilder::new();
    for (i, s) in ROSTER.iter().enumerate() {
        sub.item(base + i as i32, &format!("{} — {}", s.name, s.title), true, current == Some(i));
    }
    sub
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
            M_DUEL => a.arena.random_duel(),
            M_HIDE => {
                a.user_hidden = !a.user_hidden;
                unsafe { a.apply_visibility() };
            }
            M_NAMES => {
                a.arena.names = !a.arena.names;
                sys::set_setting("Names", a.arena.names as u32);
            }
            M_ROAM => {
                a.arena.roam = !a.arena.roam;
                sys::set_setting("Roam", a.arena.roam as u32);
            }
            M_AUTOSTART => sys::set_autostart(!sys::autostart_enabled()),
            c if (M_AUTO..M_AUTO + AUTO_CHOICES.len() as i32).contains(&c) => {
                a.auto_min = AUTO_CHOICES[(c - M_AUTO) as usize];
                a.auto_in = a.auto_min as u64 * 60 * 60;
                sys::set_setting("Auto", a.auto_min);
            }
            c if (M_SIZE..M_SIZE + SIZES.len() as i32).contains(&c) => {
                a.size = (c - M_SIZE) as usize;
                sys::set_setting("Size", a.size as u32);
                let hu = a.hu();
                let (w, h) = (a.arena.w, a.arena.h);
                a.arena.resize(w, h, hu);
            }
            c if (M_ADD..M_ADD + ROSTER.len() as i32).contains(&c) => a.add_fighter(Some((c - M_ADD) as usize)),
            c if (M_STYLE..M_STYLE + ROSTER.len() as i32).contains(&c) => {
                if let Some(id) = target {
                    if let Some(f) = a.arena.fighters.iter_mut().find(|f| f.id == id) {
                        f.style = (c - M_STYLE) as usize;
                    }
                    a.save_roster();
                }
            }
            M_CHALLENGE => {
                if let Some(id) = target {
                    a.arena.challenge(id);
                }
            }
            M_MEDITATE | M_SHADOW | M_WAVE | M_STRETCH => {
                if let Some(id) = target {
                    a.arena.command(id, (cmd - M_MEDITATE) as u8);
                }
            }
            M_JUMP => {
                if let Some(id) = target {
                    a.arena.poke(id);
                }
            }
            M_REMOVE => {
                if let Some(id) = target {
                    if a.arena.fighters.iter().filter(|f| !f.guest).count() > 1 {
                        a.arena.remove(id);
                        a.save_roster();
                    }
                }
            }
            _ => {}
        }
    });
}

unsafe fn show_tray_menu(tray: HWND) {
    let Some((hidden, names, roam, auto, size, in_duel, n)) = with_app(|a| {
        (a.user_hidden, a.arena.names, a.arena.roam, a.auto_min, a.size, a.arena.in_duel(), a.arena.fighters.iter().filter(|f| !f.guest).count())
    }) else {
        return;
    };
    let mut m = MenuBuilder::new();
    m.item(M_DUEL, "Đấu ngẫu nhiên ngay!", !in_duel && !hidden, false);
    let mut sub = MenuBuilder::new();
    for (i, &mins) in AUTO_CHOICES.iter().enumerate() {
        let label = if mins == 0 { "Tắt".to_string() } else { format!("Khoảng {} phút một trận", mins) };
        sub.item(M_AUTO + i as i32, &label, true, auto == mins);
    }
    m.submenu(sub, "Tự động đấu");
    m.sep();
    let add = roster_menu(M_ADD, None);
    if n < MAX_FIGHTERS {
        m.submenu(add, "Thêm võ sĩ");
    } else {
        DestroyMenu(add.menu);
        m.item(0, "Thêm võ sĩ (đã đủ 8)", false, false);
    }
    let mut sz = MenuBuilder::new();
    for (i, (name, _)) in SIZES.iter().enumerate() {
        sz.item(M_SIZE + i as i32, name, true, size == i);
    }
    m.submenu(sz, "Kích thước");
    m.item(M_ROAM, "Nhảy lên cửa sổ && leo tường", true, roam);
    m.item(M_NAMES, "Hiện tên khi rê chuột", true, names);
    m.item(M_HIDE, if hidden { "Hiện võ sĩ" } else { "Ẩn võ sĩ" }, true, false);
    m.sep();
    m.item(M_STATS, "Thành tích...", true, false);
    m.item(M_AUTOSTART, "Khởi động cùng Windows", true, sys::autostart_enabled());
    m.sep();
    m.item(M_QUIT, "Thoát", true, false);
    let cmd = m.show(tray);
    handle_cmd(cmd, tray);
}

unsafe fn show_fighter_menu(tray: HWND, id: u32) {
    let Some((style, in_duel, many)) = with_app(|a| {
        a.menu_target = Some(id);
        let f = a.arena.fighters.iter().find(|f| f.id == id);
        (f.map(|f| f.style), a.arena.in_duel(), a.arena.fighters.iter().filter(|f| !f.guest).count() > 1)
    }) else {
        return;
    };
    let Some(style) = style else { return };
    let st = &ROSTER[style];
    let mut m = MenuBuilder::new();
    m.item(0, &format!("{} — {}", st.name, st.title), false, false);
    m.sep();
    m.item(M_CHALLENGE, "Thách đấu!", !in_duel, false);
    m.item(M_JUMP, "Nhảy", true, false);
    m.item(M_MEDITATE, "Thiền (tụ linh lực)", !in_duel, false);
    m.item(M_SHADOW, "Luyện quyền", !in_duel, false);
    m.item(M_STRETCH, "Vươn vai", !in_duel, false);
    m.item(M_WAVE, "Vẫy tay", !in_duel, false);
    m.sep();
    m.submenu(roster_menu(M_STYLE, Some(style)), "Đổi võ sĩ");
    m.item(M_REMOVE, "Cho nghỉ (xoá)", many, false);
    let cmd = m.show(tray);
    handle_cmd(cmd, tray);
}

unsafe extern "system" fn stage_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let pt = sys::cursor_pos();
            let hit = with_app(|a| {
                let (x, y) = a.to_arena(pt);
                let id = a.arena.fighter_at(x, y);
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
                        let (x, y) = a.to_arena(start);
                        a.arena.grab(id, x, y);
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
                        a.arena.release();
                    } else if msg == WM_LBUTTONUP {
                        a.arena.poke(id);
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
                (a.tray, a.arena.fighter_at(x, y))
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
            with_app(|a| a.tick());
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
                a.apply_visibility();
                a.add_fighter(None);
            });
            0
        }
        WM_DESTROY => {
            KillTimer(hwnd, 1);
            with_app(|a| {
                a.tray_icon(NIM_DELETE);
                a.save_roster();
            });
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

        // Chỉ một bản chạy; chạy thêm lần nữa thì thêm một võ sĩ.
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
        let auto_min = sys::get_setting("Auto", 5);
        let mut app = App {
            tray,
            stage,
            icon,
            taskbar_msg,
            arena: Arena::new(1.0, 1.0, 80.0, seed),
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
            rng: seed,
            auto_min,
            auto_in: 60 * 60,
            tip: "Stick Duel — võ sĩ stickman".to_string(),
            drag: None,
            menu_target: None,
            last_rect: None,
        };
        app.arena.names = sys::get_setting("Names", 1) != 0;
        app.arena.roam = sys::get_setting("Roam", 1) != 0;
        app.rebuild_surface();
        app.update_platforms();
        // Võ sĩ đã lưu; lần đầu chạy: hai người ngẫu nhiên.
        let saved: Vec<usize> = (0..MAX_FIGHTERS)
            .map(|k| sys::get_setting(&format!("F{}", k), 0))
            .filter(|&v| v > 0 && (v as usize) <= ROSTER.len())
            .map(|v| v as usize - 1)
            .collect();
        if saved.is_empty() {
            app.add_fighter(None);
            app.add_fighter(None);
        } else {
            for s in saved {
                app.arena.spawn(s, None, false);
            }
        }
        app.tray_icon(NIM_ADD);
        APP.with(|c| *c.borrow_mut() = Some(app));

        SetTimer(tray, 1, 16, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        let app = APP.with(|c| c.borrow_mut().take());
        if let Some(a) = app {
            DestroyWindow(a.stage);
            DeleteDC(a.dc);
            DeleteObject(a.bmp);
        }
    }
}
