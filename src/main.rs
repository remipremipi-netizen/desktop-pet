// Desktop pet: những con pixel màu cam sống trên màn hình Windows.
// Chạy bằng quyền người dùng thường (không cần admin); cài đặt/tự khởi động chỉ dùng HKCU.
//
// Chuột trái: kéo thả / ném (bấm nhẹ để nhảy). Chuột phải: menu hành động.
// Kéo file thả vào con vật: nó "ăn" (chỉ là hoạt ảnh, file KHÔNG bị đụng tới).
// Icon ở khay hệ thống: thêm con, ẩn/hiện, kích thước, khởi động cùng Windows, thoát.

#![windows_subsystem = "windows"]

mod audio;
mod draw;
mod pet;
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

use pet::{Action, Event, Pet, PetInfo, State, World, PET_CLASS};
use sys::{wide, Plat};

const TRAY_CLASS: &str = "DesktopPetTray";
const WM_TRAY: u32 = WM_APP + 1;
const WM_ADD_PET: u32 = WM_APP + 2;
const MAX_PETS: usize = 10;

// Menu con vật
const M_ROCKET: i32 = 1;
const M_PARACHUTE: i32 = 2;
const M_JUMP: i32 = 3;
const M_CLIMB: i32 = 4;
const M_JUMP_WINDOW: i32 = 5;
const M_HIDE: i32 = 6;
const M_CHASE: i32 = 7;
const M_FISH: i32 = 8;
const M_READ: i32 = 9;
const M_COFFEE: i32 = 10;
const M_SNEEZE: i32 = 11;
const M_WAVE: i32 = 12;
const M_SWEEP: i32 = 13;
const M_SLEEP: i32 = 14;
const M_ADD: i32 = 50;
const M_BABY: i32 = 51;
const M_REMOVE: i32 = 52;
// Menu khay
const M_TOGGLE_HIDE: i32 = 60;
const M_SIZE_S: i32 = 61;
const M_SIZE_M: i32 = 62;
const M_SIZE_L: i32 = 63;
const M_AUTOSTART: i32 = 64;
const M_QUIT: i32 = 99;

struct App {
    tray: HWND,
    icon: HICON,
    taskbar_msg: u32,
    pets: Vec<Pet>,
    next_id: u32,
    base_size: i32,
    dpi: i32,
    user_hidden: bool,
    fs_hidden: bool,
    shown: bool,
    meter: audio::Meter,
    music_score: f32,
    music: bool,
    cpu: sys::Cpu,
    heavy: bool,
    plats: Vec<Plat>,
    hour: i32,
    minute: i32,
    tick: u64,
    rng: u64,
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

    fn scale_for(&self, baby: bool) -> i32 {
        let sc = ((self.base_size * self.dpi + 48) / 96).max(1);
        if baby {
            (sc * 2 / 3).max(1)
        } else {
            sc
        }
    }

    fn add_pet(&mut self) {
        if self.pets.len() >= MAX_PETS {
            return;
        }
        let id = self.next_id;
        self.next_id += 1;
        let seed = self.rand();
        let scale = self.scale_for(false);
        let mut p = Pet::new(id, None, scale, 0.0, 0.0, seed, self.shown);
        p.respawn_top();
        self.pets.push(p);
    }

    fn add_baby(&mut self, parent: u32) {
        if self.pets.len() >= MAX_PETS || self.pets.iter().any(|p| p.parent == Some(parent)) {
            return;
        }
        let Some(par) = self.pets.iter().find(|p| p.id == parent) else {
            return;
        };
        let (cx, feet) = (par.cx(), par.feet());
        let id = self.next_id;
        self.next_id += 1;
        let seed = self.rand();
        let scale = self.scale_for(true);
        let mut b = Pet::new(id, Some(parent), scale, cx, feet, seed, self.shown);
        b.jump();
        b.spawn_heart();
        self.pets.push(b);
    }

    fn remove_pet(&mut self, hwnd: HWND) {
        if self.pets.len() <= 1 {
            return;
        }
        if let Some(i) = self.pets.iter().position(|p| p.hwnd == hwnd) {
            let id = self.pets[i].id;
            self.pets.remove(i); // Drop huỷ cửa sổ
            for p in &mut self.pets {
                if p.parent == Some(id) {
                    p.parent = None; // con mồ côi lớn lên thành con thường
                }
            }
        }
    }

    fn set_size(&mut self, base: i32) {
        self.base_size = base;
        sys::set_setting("Size", base as u32);
        let (adult, baby) = (self.scale_for(false), self.scale_for(true));
        for p in &mut self.pets {
            p.set_scale(if p.parent.is_some() { baby } else { adult });
        }
    }

    fn apply_visibility(&mut self) {
        let show = !self.user_hidden && !self.fs_hidden;
        if show != self.shown {
            self.shown = show;
            for p in &self.pets {
                unsafe {
                    ShowWindow(p.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
                }
            }
        }
    }

    fn infos(&self) -> Vec<PetInfo> {
        self.pets.iter().map(|p| p.info()).collect()
    }

    fn tick(&mut self) {
        self.tick += 1;
        let t = self.tick;
        if t % 30 == 0 {
            self.fs_hidden = sys::foreground_fullscreen();
            self.apply_visibility();
        }
        if !self.shown {
            return; // đang ẩn: nghỉ cho nhẹ máy
        }
        if t % 10 == 1 {
            self.plats = sys::enum_windows();
        }
        if t % 6 == 0 {
            let peak = self.meter.peak();
            let loud = if peak > 0.02 { 1.0 } else { 0.0 };
            self.music_score = self.music_score * 0.85 + loud * 0.15;
            if !self.music && self.music_score > 0.7 {
                self.music = true;
            } else if self.music && self.music_score < 0.25 {
                self.music = false;
            }
        }
        if t % 60 == 1 {
            let cpu = self.cpu.sample();
            let ram = sys::ram_load();
            self.heavy = cpu > 0.85 || ram > 0.92;
            let (h, m) = sys::local_time();
            self.hour = h;
            self.minute = m;
        }

        let infos = self.infos();
        let mut events = Vec::new();
        {
            let world = World {
                cursor: sys::cursor_pos(),
                plats: &self.plats,
                pets: &infos,
                heavy: self.heavy,
                music: self.music,
                night: self.hour >= 22 || self.hour < 6,
                hour: self.hour,
                minute: self.minute,
            };
            for p in &mut self.pets {
                if let Some(e) = p.update(&world) {
                    events.push(e);
                }
            }
        }
        for e in events {
            match e {
                Event::SpawnBaby(pid) => self.add_baby(pid),
            }
        }
        self.social();
        for p in &mut self.pets {
            p.render();
        }
    }

    /// Tương tác giữa các con: chào nhau, đuổi bắt.
    fn social(&mut self) {
        let n = self.pets.len();
        for i in 0..n {
            for j in i + 1..n {
                let (lo, hi) = self.pets.split_at_mut(j);
                let (a, b) = (&mut lo[i], &mut hi[0]);
                let sf = (a.scale + b.scale) as f32 / 8.0;
                let dist = (a.cx() - b.cx()).abs();
                let level = (a.feet() - b.feet()).abs() < 6.0;
                let a_chases = a.state == State::Chase && a.target == Some(b.id);
                let b_chases = b.state == State::Chase && b.target == Some(a.id);
                if (a_chases || b_chases) && level && dist < 16.0 * sf {
                    a.celebrate();
                    b.celebrate();
                    continue;
                }
                if a_chases && b.is_free() {
                    b.flee_from(a.id);
                }
                if b_chases && a.is_free() {
                    a.flee_from(b.id);
                }
                if level
                    && dist < 50.0 * sf
                    && a.is_free()
                    && b.is_free()
                    && a.social_cd == 0
                    && b.social_cd == 0
                    && a.support_key() == b.support_key()
                {
                    let (acx, bcx) = (a.cx(), b.cx());
                    a.greet(bcx);
                    b.greet(acx);
                }
            }
        }
    }

    unsafe fn tray_icon(&self, msg: u32) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.tray;
        nid.uID = 1;
        nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        nid.uCallbackMessage = WM_TRAY;
        nid.hIcon = self.icon;
        for (i, c) in "Desktop Pet".encode_utf16().enumerate() {
            nid.szTip[i] = c;
        }
        Shell_NotifyIconW(msg, &nid);
    }
}

/// Icon khay vẽ từ chính con vật (32x32).
unsafe fn make_icon() -> HICON {
    let size = 32;
    let (color, bits) = sys::create_dib(size, size);
    let buf = std::slice::from_raw_parts_mut(bits, (size * size) as usize);
    buf.fill(0);
    let mut cv = draw::Canvas::new(buf, size, size, 2);
    cv.ox = 2;
    cv.oy = 6;
    draw::front(&mut cv, &draw::LEGS_A, false, draw::Eyes::Open(0), draw::Mouth::None);
    let mask = CreateBitmap(size, size, 1, 1, null());
    let ii = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: mask,
        hbmColor: color,
    };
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
        MenuBuilder {
            menu: CreatePopupMenu(),
            labels: Vec::new(),
        }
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
        // Không giữ borrow APP ở đây: menu có vòng lặp riêng và vẫn nhận WM_TIMER.
        let cmd = TrackPopupMenu(
            self.menu,
            TPM_RETURNCMD | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            0,
            owner,
            null(),
        );
        PostMessageW(owner, WM_NULL, 0, 0);
        DestroyMenu(self.menu);
        cmd
    }
}

fn add_size_menu(m: &mut MenuBuilder, base: i32) {
    unsafe {
        let mut sub = MenuBuilder::new();
        sub.item(M_SIZE_S, "Nhỏ", true, base == 2);
        sub.item(M_SIZE_M, "Vừa", true, base == 3);
        sub.item(M_SIZE_L, "Lớn", true, base == 4);
        m.submenu(sub, "Kích thước");
    }
}

fn handle_common(cmd: i32, tray: HWND) {
    match cmd {
        M_ADD => {
            with_app(|a| a.add_pet());
        }
        M_SIZE_S | M_SIZE_M | M_SIZE_L => {
            with_app(|a| a.set_size(cmd - M_SIZE_S + 2));
        }
        M_TOGGLE_HIDE => {
            with_app(|a| {
                a.user_hidden = !a.user_hidden;
                a.apply_visibility();
            });
        }
        M_AUTOSTART => sys::set_autostart(!sys::autostart_enabled()),
        M_QUIT => unsafe {
            DestroyWindow(tray);
        },
        _ => {}
    }
}

unsafe fn show_pet_menu(hwnd: HWND) {
    let Some((tray, count, is_baby, can_baby, base)) = with_app(|a| {
        let p = a.pets.iter().find(|p| p.hwnd == hwnd)?;
        let has_baby = a.pets.iter().any(|q| q.parent == Some(p.id));
        Some((
            a.tray,
            a.pets.len(),
            p.parent.is_some(),
            p.parent.is_none() && !has_baby && a.pets.len() < MAX_PETS,
            a.base_size,
        ))
    })
    .flatten() else {
        return;
    };

    let mut m = MenuBuilder::new();
    let actions: [(i32, &str); 14] = [
        (M_ROCKET, "Bay tên lửa"),
        (M_PARACHUTE, "Nhảy dù"),
        (M_JUMP, "Nhảy lên"),
        (M_JUMP_WINDOW, "Nhảy lên cửa sổ"),
        (M_CLIMB, "Leo tường"),
        (M_HIDE, "Trốn sau taskbar"),
        (M_CHASE, "Đuổi theo chuột"),
        (M_FISH, "Câu cá"),
        (M_READ, "Đọc sách"),
        (M_COFFEE, "Uống cà phê"),
        (M_SNEEZE, "Hắt hơi"),
        (M_WAVE, "Vẫy tay"),
        (M_SWEEP, "Quét nhà"),
        (M_SLEEP, "Đi ngủ"),
    ];
    for (id, text) in actions {
        m.item(id, text, true, false);
    }
    m.sep();
    m.item(M_ADD, "Thêm một con", count < MAX_PETS, false);
    if !is_baby {
        m.item(M_BABY, "Đẻ con", can_baby, false);
    }
    m.item(M_REMOVE, "Cho con này về", count > 1, false);
    add_size_menu(&mut m, base);
    m.sep();
    m.item(M_QUIT, "Thoát", true, false);

    let cmd = m.show(hwnd);
    let action = match cmd {
        M_ROCKET => Some(Action::Rocket),
        M_PARACHUTE => Some(Action::Parachute),
        M_JUMP => Some(Action::Jump),
        M_JUMP_WINDOW => Some(Action::JumpWindow),
        M_CLIMB => Some(Action::Climb),
        M_HIDE => Some(Action::Hide),
        M_CHASE => Some(Action::ChaseCursor),
        M_FISH => Some(Action::Fish),
        M_READ => Some(Action::Read),
        M_COFFEE => Some(Action::Coffee),
        M_SNEEZE => Some(Action::Sneeze),
        M_WAVE => Some(Action::Wave),
        M_SWEEP => Some(Action::Sweep),
        M_SLEEP => Some(Action::Sleep),
        _ => None,
    };
    if let Some(act) = action {
        with_app(|a| {
            let infos = a.infos();
            if let Some(p) = a.pets.iter_mut().find(|p| p.hwnd == hwnd) {
                p.command(act, &a.plats, &infos);
            }
        });
        return;
    }
    match cmd {
        M_BABY => {
            with_app(|a| {
                let id = a.pets.iter_mut().find(|p| p.hwnd == hwnd).map(|p| {
                    p.start_baby_wave();
                    p.id
                });
                if let Some(id) = id {
                    a.add_baby(id);
                }
            });
        }
        M_REMOVE => {
            with_app(|a| a.remove_pet(hwnd));
        }
        other => handle_common(other, tray),
    }
}

unsafe fn show_tray_menu(tray: HWND) {
    let Some((hidden, base, count)) = with_app(|a| (a.user_hidden, a.base_size, a.pets.len()))
    else {
        return;
    };
    let mut m = MenuBuilder::new();
    m.item(M_ADD, "Thêm một con", count < MAX_PETS, false);
    m.item(
        M_TOGGLE_HIDE,
        if hidden { "Hiện lại" } else { "Ẩn tất cả" },
        true,
        false,
    );
    add_size_menu(&mut m, base);
    m.item(M_AUTOSTART, "Khởi động cùng Windows", true, sys::autostart_enabled());
    m.sep();
    m.item(M_QUIT, "Thoát", true, false);
    let cmd = m.show(tray);
    handle_common(cmd, tray);
}

fn with_pet(hwnd: HWND, f: impl FnOnce(&mut Pet)) {
    with_app(|a| {
        if let Some(p) = a.pets.iter_mut().find(|p| p.hwnd == hwnd) {
            f(p);
        }
    });
}

unsafe extern "system" fn pet_wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            with_pet(hwnd, |p| p.begin_drag());
            SetCapture(hwnd);
            0
        }
        WM_MOUSEMOVE => {
            with_pet(hwnd, |p| p.drag_move());
            0
        }
        WM_LBUTTONUP => {
            with_pet(hwnd, |p| p.end_drag());
            ReleaseCapture();
            0
        }
        WM_CAPTURECHANGED => {
            with_pet(hwnd, |p| p.end_drag());
            0
        }
        WM_RBUTTONUP => {
            show_pet_menu(hwnd);
            0
        }
        WM_DROPFILES => {
            // Chỉ là hoạt ảnh "ăn" — không đọc, không sửa, không xoá file.
            DragFinish(wp as HDROP);
            with_pet(hwnd, |p| p.start_eat());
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
        WM_ADD_PET => {
            // Chạy exe thêm lần nữa -> thêm một con vào app đang chạy.
            with_app(|a| {
                a.user_hidden = false;
                a.apply_visibility();
                a.add_pet();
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
                // Explorer khởi động lại -> gắn lại icon khay.
                with_app(|a| a.tray_icon(NIM_ADD));
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

/// `desktop-pet.exe --snapshot file.bmp`: vẽ mọi tư thế ra một ảnh để kiểm tra.
unsafe fn snapshot(path: &str) {
    let mut p = Pet::new(1, None, 3, 400.0, 400.0, 7, false);
    let poses = [
        (State::Idle, false, false),
        (State::Walk, false, false),
        (State::Fall, false, false),
        (State::Rocket, false, false),
        (State::Parachute, false, false),
        (State::Sleep, false, false),
        (State::Wave, false, false),
        (State::Sweep, false, false),
        (State::Dizzy, false, false),
        (State::Climb, false, false),
        (State::Ceiling, false, false),
        (State::Hide, false, false),
        (State::Eat, false, false),
        (State::Dance, false, false),
        (State::Fish, false, false),
        (State::Read, false, false),
        (State::Coffee, false, false),
        (State::Sneeze, false, false),
        (State::Sign, false, false),
        (State::Idle, true, false),
        (State::Walk, true, false),
        (State::Idle, false, true),
        (State::Drag, false, false),
        (State::Land, false, false),
    ];
    let cols = 6;
    let rows = poses.len().div_ceil(cols);
    let (mut tw, mut th) = (0, 0);
    let mut tiles = Vec::new();
    for (st, night, heavy) in poses {
        let (w, h, buf) = p.snapshot(st, night, heavy);
        tw = w;
        th = h;
        tiles.push(buf);
    }
    let (sw, sh) = (tw * cols as i32, th * rows as i32);
    let mut sheet = vec![0xFF20_2024u32; (sw * sh) as usize];
    for (i, buf) in tiles.iter().enumerate() {
        let (ox, oy) = ((i % cols) as i32 * tw, (i / cols) as i32 * th);
        let bg = if (i % cols + i / cols) % 2 == 0 { 0xFF20_2024 } else { 0xFF2A_2A30 };
        for y in 0..th {
            for x in 0..tw {
                let c = buf[(y * tw + x) as usize];
                let a = c >> 24;
                let out = if a == 0 { bg } else { c | 0xFF00_0000 };
                sheet[((oy + y) * sw + ox + x) as usize] = out;
            }
        }
    }
    // BMP 32-bit, top-down.
    let mut f = Vec::new();
    let data_len = (sw * sh * 4) as u32;
    f.extend_from_slice(b"BM");
    f.extend_from_slice(&(54 + data_len).to_le_bytes());
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&54u32.to_le_bytes());
    f.extend_from_slice(&40u32.to_le_bytes());
    f.extend_from_slice(&sw.to_le_bytes());
    f.extend_from_slice(&(-sh).to_le_bytes());
    f.extend_from_slice(&1u16.to_le_bytes());
    f.extend_from_slice(&32u16.to_le_bytes());
    f.extend_from_slice(&[0u8; 24]);
    for px in sheet {
        f.extend_from_slice(&px.to_le_bytes());
    }
    let _ = std::fs::write(path, f);
}

fn main() {
    unsafe {
        // Tự xử lý DPI để pixel art không bị Windows kéo giãn mờ.
        SetProcessDPIAware();

        let args: Vec<String> = std::env::args().collect();
        if args.len() >= 3 && args[1] == "--snapshot" {
            let hinst = GetModuleHandleW(null());
            let cls = wide(PET_CLASS);
            let wc = WNDCLASSW {
                style: 0,
                lpfnWndProc: Some(pet_wndproc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinst,
                hIcon: null_mut(),
                hCursor: null_mut(),
                hbrBackground: null_mut(),
                lpszMenuName: null(),
                lpszClassName: cls.as_ptr(),
            };
            RegisterClassW(&wc);
            snapshot(&args[2]);
            return;
        }

        // Chỉ một bản chạy; chạy thêm lần nữa thì thêm một con vào bản đang chạy.
        let mutex_name = wide("Local\\DesktopPetSingleInstance");
        let _mutex = CreateMutexW(null(), 0, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let cls = wide(TRAY_CLASS);
            let other = FindWindowW(cls.as_ptr(), null());
            if !other.is_null() {
                PostMessageW(other, WM_ADD_PET, 0, 0);
            }
            return;
        }

        let hinst = GetModuleHandleW(null());
        let icon = make_icon();
        let pet_cls = wide(PET_CLASS);
        let tray_cls = wide(TRAY_CLASS);
        for (cls, proc_) in [
            (&pet_cls, pet_wndproc as unsafe extern "system" fn(_, _, _, _) -> _),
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

        // Cửa sổ ẩn nhận timer + sự kiện icon khay.
        let title = wide("Desktop Pet");
        let tray = CreateWindowExW(
            0,
            tray_cls.as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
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

        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        let (hour, minute) = sys::local_time();
        let mut app = App {
            tray,
            icon,
            taskbar_msg,
            pets: Vec::new(),
            next_id: 1,
            base_size: sys::get_setting("Size", 3).clamp(2, 4) as i32,
            dpi,
            user_hidden: false,
            fs_hidden: false,
            shown: true,
            meter: audio::Meter::new(),
            music_score: 0.0,
            music: false,
            cpu: sys::Cpu::new(),
            heavy: false,
            plats: sys::enum_windows(),
            hour,
            minute,
            tick: 0,
            rng: seed,
        };
        app.add_pet();
        app.tray_icon(NIM_ADD);
        APP.with(|c| *c.borrow_mut() = Some(app));

        SetTimer(tray, 1, 16, None);

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Dọn dẹp: huỷ hết cửa sổ con vật.
        let app = APP.with(|c| c.borrow_mut().take());
        drop(app);
    }
}
