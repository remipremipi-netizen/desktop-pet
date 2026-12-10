// Desktop pet: những con pixel màu cam sống trên màn hình Windows.
// Chạy bằng quyền người dùng thường (không cần admin); cài đặt/tự khởi động chỉ dùng HKCU.
//
// Chuột trái: kéo thả / ném (bấm nhẹ để nhảy). Chuột phải: menu hành động.
// Kéo file thả vào con vật: nó "ăn" (chỉ là hoạt ảnh, file KHÔNG bị đụng tới).
// Icon ở khay hệ thống: thêm con, ẩn/hiện, kích thước, màu, bong bóng chat,
// nhắc nghỉ ngơi, Pomodoro, khởi động cùng Windows, thoát.

#![windows_subsystem = "windows"]

mod audio;
mod bubble;
mod draw;
mod pet;
mod sys;

use std::cell::RefCell;
use std::mem::{size_of, zeroed};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use pet::{Action, Event, Notice, Pet, PetInfo, State, World, PET_CLASS};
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
const M_BEACH: i32 = 15;
const M_ADD: i32 = 50;
const M_BABY: i32 = 51;
const M_REMOVE: i32 = 52;
// Menu khay
const M_TOGGLE_HIDE: i32 = 60;
const M_SIZE_S: i32 = 61;
const M_SIZE_M: i32 = 62;
const M_SIZE_L: i32 = 63;
const M_AUTOSTART: i32 = 64;
const M_CHAT: i32 = 65;
const M_QUIT: i32 = 99;
// Nhắc nghỉ ngơi: M_REMIND + chỉ số trong REMIND_CHOICES.
const M_REMIND: i32 = 100;
const REMIND_CHOICES: [u32; 5] = [0, 20, 30, 45, 60];
const M_POMO_START: i32 = 110;
const M_POMO_SKIP: i32 = 111;
const M_POMO_STOP: i32 = 112;
// Màu cho tất cả (khay): M_COLOR_ALL + chỉ số; "mỗi con một màu" = M_COLOR_ALL + COLORS.len().
const M_COLOR_ALL: i32 = 120;
// Màu riêng một con (menu chuột phải).
const M_COLOR_ONE: i32 = 140;

const POMO_WORK: u64 = 25 * 60;
const POMO_BREAK: u64 = 5 * 60;
const POMO_LONG_BREAK: u64 = 15 * 60;

const REMIND_TEXTS: [&str; 5] = [
    "Uống nước đi bạn ơi!",
    "Nghỉ mắt chút nhé: nhìn ra xa 20 giây!",
    "Đứng dậy vươn vai một chút nào!",
    "Thả lỏng vai cổ đi bạn~",
    "Ngồi thẳng lưng lên nào!",
];

#[derive(Clone, Copy)]
struct Pomo {
    work: bool,
    end: Instant,
    /// Số phiên làm việc đã xong.
    done: u32,
    warned: bool,
}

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
    /// 0..COLORS.len()-1: màu cố định; COLORS.len(): mỗi con một màu ngẫu nhiên.
    color_mode: usize,
    chat: bool,
    remind_min: u32,
    remind_next: Instant,
    pomo: Option<Pomo>,
    tip: String,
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

    fn new_color(&mut self) -> usize {
        if self.color_mode < draw::COLORS.len() {
            self.color_mode
        } else {
            (self.rand() % draw::COLORS.len() as u64) as usize
        }
    }

    fn set_color_mode(&mut self, mode: usize) {
        self.color_mode = mode.min(draw::COLORS.len());
        sys::set_setting("Color", self.color_mode as u32);
        for i in 0..self.pets.len() {
            if self.pets[i].parent.is_none() {
                let c = self.new_color();
                self.pets[i].set_color(c);
            }
        }
        // Con nhỏ mang màu bố mẹ.
        for i in 0..self.pets.len() {
            if let Some(pid) = self.pets[i].parent {
                if let Some(c) = self.pets.iter().find(|p| p.id == pid).map(|p| p.color) {
                    self.pets[i].set_color(c);
                }
            }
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
        let color = self.new_color();
        let mut p = Pet::new(id, None, scale, 0.0, 0.0, seed, self.shown, color);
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
        let (cx, feet, color) = (par.cx(), par.feet(), par.color);
        let id = self.next_id;
        self.next_id += 1;
        let seed = self.rand();
        let scale = self.scale_for(true);
        let mut b = Pet::new(id, Some(parent), scale, cx, feet, seed, self.shown, color);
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
            for p in &mut self.pets {
                p.set_visible(show);
            }
        }
    }

    fn infos(&self) -> Vec<PetInfo> {
        self.pets.iter().map(|p| p.info()).collect()
    }

    fn lead(&mut self) -> Option<&mut Pet> {
        self.pets.iter_mut().find(|p| p.parent.is_none())
    }

    fn set_remind(&mut self, minutes: u32) {
        self.remind_min = minutes;
        sys::set_setting("Remind", minutes);
        self.remind_next = Instant::now() + Duration::from_secs(minutes as u64 * 60);
    }

    fn pomo_start(&mut self) {
        self.pomo = Some(Pomo {
            work: true,
            end: Instant::now() + Duration::from_secs(POMO_WORK),
            done: 0,
            warned: false,
        });
        self.announce(Notice::Tomato, "Pomodoro", "Bắt đầu 25 phút tập trung nào!");
        self.update_tip();
    }

    fn pomo_stop(&mut self) {
        self.pomo = None;
        self.update_tip();
    }

    /// Chuyển sang giai đoạn tiếp theo (hết giờ hoặc bấm "Bỏ qua").
    fn pomo_next(&mut self) {
        let Some(mut p) = self.pomo else {
            return;
        };
        let now = Instant::now();
        let msg = if p.work {
            p.done += 1;
            let long = p.done % 4 == 0;
            let secs = if long { POMO_LONG_BREAK } else { POMO_BREAK };
            p.work = false;
            p.end = now + Duration::from_secs(secs);
            format!("Xong phiên thứ {}! Nghỉ {} phút nào.", p.done, secs / 60)
        } else {
            p.work = true;
            p.warned = false;
            p.end = now + Duration::from_secs(POMO_WORK);
            "Hết giờ nghỉ rồi, làm tiếp thôi!".to_string()
        };
        self.pomo = Some(p);
        self.announce(Notice::Tomato, "Pomodoro", &msg);
        self.update_tip();
    }

    /// Báo cho người dùng: con vật giơ biển nếu đang hiện, kèm thông báo Windows.
    fn announce(&mut self, kind: Notice, title: &str, text: &str) {
        let shown = self.shown;
        if shown {
            if let Some(p) = self.lead() {
                p.notify(kind, text);
            }
        }
        if !shown || kind == Notice::Tomato {
            unsafe { self.balloon(title, text) };
        }
    }

    /// Kiểm tra hẹn giờ (mỗi giây).
    fn timers(&mut self) {
        let now = Instant::now();
        if self.remind_min > 0 && now >= self.remind_next && !self.fs_hidden {
            self.remind_next = now + Duration::from_secs(self.remind_min as u64 * 60);
            let k = (self.rand() % REMIND_TEXTS.len() as u64) as usize;
            self.announce(Notice::Water, "Nhắc nghỉ ngơi", REMIND_TEXTS[k]);
        }
        if let Some(p) = self.pomo {
            if now >= p.end {
                self.pomo_next();
            } else if p.work && !p.warned && p.end - now <= Duration::from_secs(5 * 60) {
                if let Some(pp) = self.pomo.as_mut() {
                    pp.warned = true;
                }
                if self.shown {
                    if let Some(l) = self.lead() {
                        l.say("Còn 5 phút nữa, cố lên!");
                    }
                }
            }
            self.update_tip();
        }
    }

    fn pomo_status(&self) -> Option<String> {
        let p = self.pomo?;
        let left = p.end.saturating_duration_since(Instant::now()).as_secs();
        let what = if p.work { "Đang làm việc" } else { "Đang nghỉ" };
        Some(format!("{}: còn {}:{:02}", what, left / 60, left % 60))
    }

    fn update_tip(&mut self) {
        let tip = match self.pomo_status() {
            Some(st) => format!("Desktop Pet\nPomodoro – {}", st),
            None => "Desktop Pet".to_string(),
        };
        if tip != self.tip {
            self.tip = tip;
            unsafe { self.tray_icon(NIM_MODIFY) };
        }
    }

    fn tick(&mut self) {
        self.tick += 1;
        let t = self.tick;
        if t % 30 == 0 {
            self.fs_hidden = sys::foreground_fullscreen();
            self.apply_visibility();
        }
        if t % 60 == 0 {
            self.timers();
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
                chat: self.chat,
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
        copy_wide(&mut nid.szTip, &self.tip);
        Shell_NotifyIconW(msg, &nid);
    }

    /// Thông báo kiểu bong bóng của Windows từ icon khay.
    unsafe fn balloon(&self, title: &str, text: &str) {
        let mut nid: NOTIFYICONDATAW = zeroed();
        nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        nid.hWnd = self.tray;
        nid.uID = 1;
        nid.uFlags = NIF_INFO;
        nid.dwInfoFlags = NIIF_INFO;
        copy_wide(&mut nid.szInfoTitle, title);
        copy_wide(&mut nid.szInfo, text);
        Shell_NotifyIconW(NIM_MODIFY, &nid);
    }
}

/// Chép chuỗi vào mảng UTF-16 cố định (cắt bớt nếu dài, luôn kết thúc bằng 0).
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

fn add_color_menu(m: &mut MenuBuilder, base_id: i32, current: Option<usize>, with_random: bool, title: &str) {
    unsafe {
        let mut sub = MenuBuilder::new();
        for (i, (name, _, _)) in draw::COLORS.iter().enumerate() {
            sub.item(base_id + i as i32, name, true, current == Some(i));
        }
        if with_random {
            sub.sep();
            let n = draw::COLORS.len();
            sub.item(base_id + n as i32, "Mỗi con một màu", true, current == Some(n));
        }
        m.submenu(sub, title);
    }
}

fn handle_common(cmd: i32, tray: HWND) {
    let n_colors = draw::COLORS.len() as i32;
    match cmd {
        M_CHAT => {
            with_app(|a| {
                a.chat = !a.chat;
                sys::set_setting("Chat", a.chat as u32);
            });
        }
        c if (M_REMIND..M_REMIND + REMIND_CHOICES.len() as i32).contains(&c) => {
            with_app(|a| a.set_remind(REMIND_CHOICES[(c - M_REMIND) as usize]));
        }
        M_POMO_START => {
            with_app(|a| a.pomo_start());
        }
        M_POMO_SKIP => {
            with_app(|a| a.pomo_next());
        }
        M_POMO_STOP => {
            with_app(|a| a.pomo_stop());
        }
        c if (M_COLOR_ALL..=M_COLOR_ALL + n_colors).contains(&c) => {
            with_app(|a| a.set_color_mode((c - M_COLOR_ALL) as usize));
        }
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
    let Some((tray, count, is_baby, can_baby, base, color)) = with_app(|a| {
        let p = a.pets.iter().find(|p| p.hwnd == hwnd)?;
        let has_baby = a.pets.iter().any(|q| q.parent == Some(p.id));
        Some((
            a.tray,
            a.pets.len(),
            p.parent.is_some(),
            p.parent.is_none() && !has_baby && a.pets.len() < MAX_PETS,
            a.base_size,
            p.color,
        ))
    })
    .flatten() else {
        return;
    };

    let mut m = MenuBuilder::new();
    let actions: [(i32, &str); 15] = [
        (M_ROCKET, "Bay tên lửa"),
        (M_PARACHUTE, "Nhảy dù"),
        (M_BEACH, "Đi biển"),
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
    add_color_menu(&mut m, M_COLOR_ONE, Some(color), false, "Màu con này");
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
        M_BEACH => Some(Action::Beach),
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
        c if (M_COLOR_ONE..M_COLOR_ONE + draw::COLORS.len() as i32).contains(&c) => {
            with_app(|a| {
                let idx = (c - M_COLOR_ONE) as usize;
                let id = a.pets.iter().find(|p| p.hwnd == hwnd).map(|p| p.id);
                for p in &mut a.pets {
                    // Đổi cả con nhỏ của nó cho giống bố mẹ.
                    if p.hwnd == hwnd || (id.is_some() && p.parent == id) {
                        p.set_color(idx);
                    }
                }
            });
        }
        other => handle_common(other, tray),
    }
}

unsafe fn show_tray_menu(tray: HWND) {
    let Some((hidden, base, count, chat, remind, pomo, color_mode)) = with_app(|a| {
        (
            a.user_hidden,
            a.base_size,
            a.pets.len(),
            a.chat,
            a.remind_min,
            a.pomo_status(),
            a.color_mode,
        )
    }) else {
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
    m.sep();

    let mut pm = MenuBuilder::new();
    match &pomo {
        Some(st) => {
            pm.item(0, st, false, false);
            pm.sep();
            pm.item(M_POMO_SKIP, "Bỏ qua giai đoạn này", true, false);
            pm.item(M_POMO_STOP, "Dừng", true, false);
        }
        None => pm.item(M_POMO_START, "Bắt đầu (25 phút làm / 5 phút nghỉ)", true, false),
    }
    m.submenu(pm, if pomo.is_some() { "Pomodoro (đang chạy)" } else { "Pomodoro" });

    let mut rm = MenuBuilder::new();
    for (i, mins) in REMIND_CHOICES.iter().enumerate() {
        let label = if *mins == 0 { "Tắt".to_string() } else { format!("Mỗi {} phút", mins) };
        rm.item(M_REMIND + i as i32, &label, true, remind == *mins);
    }
    m.submenu(rm, "Nhắc nghỉ ngơi");

    m.item(M_CHAT, "Bong bóng chat", true, chat);
    add_color_menu(&mut m, M_COLOR_ALL, Some(color_mode), true, "Màu sắc");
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
    let mut p = Pet::new(1, None, 3, 400.0, 400.0, 7, false, 0);
    let n = |st| (st, 0, false, false);
    let poses = [
        n(State::Idle),
        n(State::Walk),
        n(State::Fall),
        n(State::Rocket),
        n(State::Parachute),
        n(State::Sleep),
        n(State::Wave),
        n(State::Sweep),
        n(State::Dizzy),
        n(State::Climb),
        n(State::Ceiling),
        n(State::Hide),
        n(State::Eat),
        n(State::Dance),
        n(State::Fish),
        n(State::Read),
        n(State::Coffee),
        n(State::Sneeze),
        n(State::Sign),
        (State::Idle, 0, true, false),
        (State::Walk, 0, true, false),
        (State::Idle, 0, false, true),
        n(State::Drag),
        n(State::Land),
        (State::Beach, 0, false, false),
        (State::Beach, 1, false, false),
        (State::Beach, 2, false, false),
        (State::Beach, 3, false, false),
        (State::Beach, 4, false, false),
        (State::Beach, 5, false, false),
        (State::Notice, 0, false, false),
        (State::Notice, 1, false, false),
    ];
    let cols = 6;
    let (mut tw, mut th) = (0, 0);
    let mut tiles = Vec::new();
    for (i, (st, phase, night, heavy)) in poses.into_iter().enumerate() {
        p.set_color(i % draw::COLORS.len());
        let (w, h, buf) = p.snapshot(st, phase, night, heavy);
        tw = w;
        th = h;
        tiles.push(buf);
    }
    // Một bong bóng chat mẫu ở ô cuối.
    if let Some(b) = bubble::Bubble::new("Uống nước đi bạn ơi!", 14, 2) {
        let px = b.pixels();
        let mut tile = vec![0u32; (tw * th) as usize];
        for y in 0..b.h.min(th) {
            for x in 0..b.w.min(tw) {
                tile[(y * tw + x) as usize] = px[(y * b.w + x) as usize];
            }
        }
        tiles.push(tile);
    }
    let rows = tiles.len().div_ceil(cols);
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
            bubble::register();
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
        bubble::register();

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
        let remind_min = sys::get_setting("Remind", 0);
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
            color_mode: (sys::get_setting("Color", 0) as usize).min(draw::COLORS.len()),
            chat: sys::get_setting("Chat", 1) != 0,
            remind_min,
            remind_next: Instant::now() + Duration::from_secs(remind_min as u64 * 60),
            pomo: None,
            tip: "Desktop Pet".to_string(),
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
