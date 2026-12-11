// Một con vật: trạng thái, vật lý, hành vi và vẽ ra cửa sổ layered của riêng nó.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::DragAcceptFiles;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::bubble::Bubble;
use crate::draw::*;
use crate::sys::{self, plat_ok, Plat};

pub const PET_CLASS: &str = "DesktopPetWnd";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Parachute,
    Fall,
    Land,
    Walk,
    Idle,
    Drag,
    Rocket,
    Sleep,
    Wave,
    Sweep,
    Dizzy,
    Climb,
    Ceiling,
    Chase,
    Flee,
    Follow,
    Hide,
    Eat,
    Dance,
    Fish,
    Read,
    Coffee,
    Sneeze,
    Sign,
    /// Chuyến đi biển (xem `update_beach`).
    Beach,
    /// Giơ biển nhắc (nghỉ ngơi / Pomodoro / lịch nhắc / pin...).
    Notice,
    /// Lái ô tô mui trần chạy qua lại.
    Drive,
    /// Đuổi theo quả bóng và đá.
    PlayBall,
    /// Nặn người tuyết (khi có tuyết).
    Snowman,
    /// Con nhỏ ngồi ghế sau xe bố/mẹ (cửa sổ riêng của nó để trống, xe vẽ hộ).
    Ride,
}

/// Thời tiết hiện tại.
#[derive(Clone, Copy, PartialEq)]
pub enum Weather {
    Clear,
    Rain,
    Snow,
}

/// Vị trí quả bóng (toạ độ màn hình).
#[derive(Clone, Copy)]
pub struct BallInfo {
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
}

/// Loại biển nhắc.
#[derive(Clone, Copy, PartialEq)]
pub enum Notice {
    Water,
    Tomato,
    Bowl,
    Clock,
    Battery,
    Lixi,
}

// ---------- Câu nói ----------

const SAY_CLICK: &[&str] = &[
    "Hi hi!",
    "Nhột quá!",
    "Chào bạn!",
    "Bế mình đi!",
    "Yêu bạn nhất!",
    "Hehe~",
    "Gọi mình hả?",
];
const SAY_DIZZY: &[&str] = &["Chóng mặt quá...", "Ối giời ơi!", "Nhẹ tay thôi mà!"];
const SAY_EAT: &[&str] = &["Măm măm!", "Ngon quá!", "Còn nữa không?"];
const SAY_SLEEP: &[&str] = &["Buồn ngủ quá...", "Ngủ một chút nhé~"];
const SAY_MUSIC: &[&str] = &["Nhạc hay ghê!", "Quẩy lên nào!", "La la la~"];
const SAY_HOT: &[&str] = &["Nóng quá!", "Máy đang mệt đó...", "Phù, nặng ghê!"];
const SAY_FISH: &[&str] = &["Được con cá to!", "Câu được rồi!"];
const SAY_GREET: &[&str] = &["Chào cậu!", "Hế lô!", "Đi chơi không?"];
const SAY_IDLE: &[&str] = &[
    "Hôm nay bạn thế nào?",
    "Mình đi dạo đây~",
    "Uống nước chưa đó?",
    "Làm việc chăm chỉ ghê!",
    "Chán quá, chơi với mình đi!",
];
const SAY_MORNING: &[&str] = &["Chào buổi sáng!", "Sáng nay ăn gì chưa?"];
const SAY_NOON: &[&str] = &["Đói bụng quá...", "Trưa rồi, đi ăn thôi!"];
const SAY_EVENING: &[&str] = &["Tối rồi, nghỉ ngơi thôi~", "Hôm nay vất vả rồi!"];
const SAY_NIGHT: &[&str] = &["Khuya rồi, đi ngủ đi bạn!", "Oáp... buồn ngủ ghê."];
const SAY_HUNGRY: &[&str] = &[
    "Đói quá... cho mình ăn đi!",
    "Bụng kêu ọc ọc rồi nè",
    "Có gì ăn không bạn?",
];
const SAY_SAD: &[&str] = &[
    "Buồn quá... chơi với mình đi",
    "Chẳng ai để ý tới mình...",
    "Hu hu...",
];
const SAY_DRIVE: &[&str] = &[
    "Bíp bíp!",
    "Tránh đường nào!",
    "Brừm brừm~",
    "Đi chơi thôi!",
];
const SAY_BALL: &[&str] = &["Sút!", "Vào!!!", "Bắt được không?", "Hây za!"];
const SAY_RAIN: &[&str] = &["Mưa rồi, may có ô!", "Lộp độp lộp độp~"];
const SAY_SNOW: &[&str] = &[
    "Tuyết rơi kìa!",
    "Lạnh quá, may có mũ len!",
    "Nặn người tuyết không?",
];
const SAY_TET: &[&str] = &[
    "Chúc mừng năm mới!",
    "An khang thịnh vượng!",
    "Lì xì đi bạn ơi!",
];
const SAY_FEED: &[&str] = &["Ngon quá đi!", "Cảm ơn bạn nha!", "No căng bụng rồi~"];

/// Con vật đang đứng trên gì.
#[derive(Clone, Copy, PartialEq)]
pub enum Support {
    Floor,
    Window {
        hwnd: HWND,
        left: i32,
        top: i32,
        right: i32,
    },
}

impl Support {
    pub fn key(&self) -> isize {
        match self {
            Support::Floor => 0,
            Support::Window { hwnd, .. } => *hwnd as isize,
        }
    }
}

/// Hành động gọi từ menu.
#[derive(Clone, Copy, PartialEq)]
pub enum Action {
    Rocket,
    Parachute,
    Jump,
    Climb,
    JumpWindow,
    Hide,
    ChaseCursor,
    Fish,
    Read,
    Coffee,
    Sneeze,
    Wave,
    Sweep,
    Sleep,
    Beach,
    Drive,
    /// Cho ăn: 0 bánh mì, 1 cá, 2 kem, 3 cơm.
    Feed(u8),
    PlayBall,
    Snowman,
}

pub enum Event {
    SpawnBaby(u32),
    /// Đá quả bóng với vận tốc (vx, vy).
    KickBall(f32, f32),
}

#[derive(Clone, Copy)]
pub struct PetInfo {
    pub id: u32,
    pub parent: Option<u32>,
    pub cx: f32,
    pub feet: f32,
    pub grounded: bool,
    pub dir: i32,
    pub color: usize,
    pub driving: bool,
    pub riding: bool,
}

pub struct World<'a> {
    pub cursor: POINT,
    pub plats: &'a [Plat],
    pub pets: &'a [PetInfo],
    pub heavy: bool,
    pub music: bool,
    pub night: bool,
    pub hour: i32,
    pub minute: i32,
    pub chat: bool,
    pub weather: Weather,
    pub tet: bool,
    pub ball: Option<BallInfo>,
}

#[derive(Clone, Copy, PartialEq)]
enum PKind {
    Smoke,
    Dust,
    Zzz,
    Heart,
    Note,
    Sweat,
    Spray,
    Crumb,
    Fish,
    Cloud,
    Steam,
    Bubble,
    Rain,
    Snow,
    /// Pháo hoa / tia sáng, kèm màu.
    Spark(u32),
}

struct Particle {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: i32,
    max: i32,
    kind: PKind,
}

pub struct Pet {
    pub id: u32,
    pub parent: Option<u32>,
    pub hwnd: HWND,
    mem_dc: HDC,
    bmp: HBITMAP,
    bits: *mut u32,
    pub scale: i32,
    w: i32,
    h: i32,
    // Góc trên-trái của hộp thân (14x10 ô, hoặc 10x14 khi leo tường), toạ độ màn hình.
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    dir: i32,
    pub state: State,
    phase: i32,
    timer: i32,
    timer2: i32,
    tick: u64,
    rng: u64,
    area: RECT,
    monitor: RECT,
    support: Support,
    particles: Vec<Particle>,
    pub target: Option<u32>,
    wall: i32,
    want_climb: bool,
    sink: f32,
    pub social_cd: i32,
    hour_shown: i32,
    sign_hour: i32,
    cursor: POINT,
    heavy: bool,
    night: bool,
    dragging: bool,
    drag_off: POINT,
    drag_start: POINT,
    drag_last: POINT,
    drag_vx: f32,
    drag_vy: f32,
    drag_moved: bool,
    /// Chỉ số màu trong `COLORS`.
    pub color: usize,
    beach_trip: bool,
    water: f32,
    sand: f32,
    castle: i32,
    notice_icon: Notice,
    pending: Option<(Notice, String)>,
    bubble: Option<Bubble>,
    say_timer: i32,
    chat: bool,
    chat_cd: i32,
    visible: bool,
    /// 0 = no căng, 100 = đói lả.
    pub hunger: f32,
    /// 0 = buồn rũ, 100 = vui hết cỡ.
    pub joy: f32,
    /// Món đang ăn (None = đang "ăn" file).
    eating: Option<u8>,
    car_color: usize,
    weather: Weather,
    tet: bool,
    hover: i32,
    kick_cd: i32,
    /// Còn buồn bao nhiêu khung hình (ví dụ khi mất mạng).
    pub sad_timer: i32,
    snowman: i32,
    /// Màu con nhỏ đang ngồi ghế sau (khi lái xe).
    passenger: Option<usize>,
}

impl Drop for Pet {
    fn drop(&mut self) {
        self.bubble = None;
        unsafe {
            DestroyWindow(self.hwnd);
            DeleteDC(self.mem_dc);
            DeleteObject(self.bmp);
        }
    }
}

const GRAVITY: f32 = 0.45;

impl Pet {
    pub fn new(
        id: u32,
        parent: Option<u32>,
        scale: i32,
        cx: f32,
        feet: f32,
        seed: u64,
        show: bool,
        color: usize,
    ) -> Pet {
        unsafe {
            let (w, h) = (GW * scale, GH * scale);
            let hinst = GetModuleHandleW(null());
            let class_name = sys::wide(PET_CLASS);
            let title = sys::wide("Desktop Pet");
            let hwnd = CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TOPMOST
                    | WS_EX_TOOLWINDOW
                    | WS_EX_NOACTIVATE
                    | WS_EX_ACCEPTFILES,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP,
                0,
                0,
                w,
                h,
                null_mut(),
                null_mut(),
                hinst,
                null(),
            );
            DragAcceptFiles(hwnd, 1);
            let mem_dc = CreateCompatibleDC(null_mut());
            let (bmp, bits) = sys::create_dib(w, h);
            SelectObject(mem_dc, bmp);
            let (area, monitor) = sys::monitor_at(cx as i32, feet as i32);
            let mut pet = Pet {
                id,
                parent,
                hwnd,
                mem_dc,
                bmp,
                bits,
                scale,
                w,
                h,
                x: cx - (BODY_W * scale) as f32 / 2.0,
                y: feet - (BODY_H * scale) as f32,
                vx: 0.0,
                vy: 0.0,
                dir: 1,
                state: State::Idle,
                phase: 0,
                timer: 60,
                timer2: 0,
                tick: 0,
                rng: seed | 1,
                area,
                monitor,
                support: Support::Floor,
                particles: Vec::new(),
                target: None,
                wall: 1,
                want_climb: false,
                sink: 0.0,
                social_cd: 600,
                hour_shown: sys::local_time().0,
                sign_hour: 0,
                cursor: sys::cursor_pos(),
                heavy: false,
                night: false,
                dragging: false,
                drag_off: POINT { x: 0, y: 0 },
                drag_start: POINT { x: 0, y: 0 },
                drag_last: POINT { x: 0, y: 0 },
                drag_vx: 0.0,
                drag_vy: 0.0,
                drag_moved: false,
                color,
                beach_trip: false,
                water: 0.0,
                sand: 0.0,
                castle: 0,
                notice_icon: Notice::Water,
                pending: None,
                bubble: None,
                say_timer: 0,
                chat: true,
                chat_cd: 900,
                visible: show,
                hunger: 30.0,
                joy: 70.0,
                eating: None,
                car_color: (seed % 4) as usize,
                weather: Weather::Clear,
                tet: false,
                hover: 0,
                kick_cd: 0,
                sad_timer: 0,
                snowman: 0,
                passenger: None,
            };
            pet.render();
            if show {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            }
            pet
        }
    }

    /// Đổi kích thước (tạo lại bitmap), giữ nguyên vị trí chân.
    pub fn set_scale(&mut self, scale: i32) {
        if scale == self.scale {
            return;
        }
        let cx = self.cx();
        let feet = self.feet();
        unsafe {
            let (w, h) = (GW * scale, GH * scale);
            let (bmp, bits) = sys::create_dib(w, h);
            SelectObject(self.mem_dc, bmp);
            DeleteObject(self.bmp);
            self.bmp = bmp;
            self.bits = bits;
            self.w = w;
            self.h = h;
        }
        self.scale = scale;
        let (bw, bh) = self.box_px();
        self.x = cx - bw / 2.0;
        self.y = feet - bh;
        self.particles.clear();
    }

    // ---------- Tiện ích ----------

    fn sf(&self) -> f32 {
        self.scale as f32 / 4.0
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn rand(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.next_rand() % (hi - lo).max(1) as u64) as i32
    }

    fn randf(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.next_rand() % 10_000) as f32 / 10_000.0 * (hi - lo)
    }

    fn box_px(&self) -> (f32, f32) {
        let s = self.scale as f32;
        if self.state == State::Climb {
            (BODY_H as f32 * s, BODY_W as f32 * s)
        } else {
            (BODY_W as f32 * s, BODY_H as f32 * s)
        }
    }

    pub fn cx(&self) -> f32 {
        self.x + self.box_px().0 / 2.0
    }

    pub fn feet(&self) -> f32 {
        self.y + self.box_px().1
    }

    pub fn grounded(&self) -> bool {
        use State::*;
        matches!(
            self.state,
            Land | Walk
                | Idle
                | Sleep
                | Wave
                | Sweep
                | Dizzy
                | Chase
                | Flee
                | Follow
                | Hide
                | Eat
                | Dance
                | Fish
                | Read
                | Coffee
                | Sign
                | Notice
                | Drive
                | PlayBall
                | Snowman
        ) || (self.state == State::Sneeze && self.phase == 0)
            || (self.state == State::Beach && self.phase >= 1)
    }

    /// Đang rảnh (có thể chào hỏi / bị đuổi).
    pub fn is_free(&self) -> bool {
        matches!(self.state, State::Idle | State::Walk)
    }

    pub fn support_key(&self) -> isize {
        self.support.key()
    }

    pub fn info(&self) -> PetInfo {
        PetInfo {
            id: self.id,
            parent: self.parent,
            cx: self.cx(),
            feet: self.feet(),
            grounded: self.grounded(),
            dir: self.dir,
            color: self.color,
            driving: self.state == State::Drive,
            riding: self.state == State::Ride,
        }
    }

    /// Toạ độ màn hình (tâm) của ô thân (c, r) khi đứng bình thường.
    fn body_px(&self, c: f32, r: f32, flip: bool) -> (f32, f32) {
        let s = self.scale as f32;
        let col = if flip { (BODY_W - 1) as f32 - c } else { c };
        (self.x + col * s + s / 2.0, self.y + r * s + s / 2.0)
    }

    fn spawn(&mut self, kind: PKind, x: f32, y: f32, vx: f32, vy: f32, life: i32) {
        if self.particles.len() < 220 {
            self.particles.push(Particle {
                x,
                y,
                vx,
                vy,
                life,
                max: life,
                kind,
            });
        }
    }

    pub fn spawn_heart(&mut self) {
        let (hx, hy) = self.body_px(6.0, -3.0, false);
        let vx = self.randf(-0.3, 0.3);
        let vy = -0.8 * self.sf();
        self.spawn(PKind::Heart, hx, hy, vx, vy, 60);
    }

    // ---------- Bong bóng chat ----------

    /// Hiện bong bóng với `text` (luôn hiện, kể cả khi tắt chat: dùng cho nhắc nhở).
    pub fn say(&mut self, text: &str) {
        self.bubble = None;
        let font_px = (self.scale * 4 + 2).max(12);
        self.bubble = Bubble::new(text, font_px, (self.scale * 2 / 3).max(1));
        let n = text.chars().count() as i32;
        self.say_timer = (150 + n * 6).min(480);
    }

    /// Như `say` nhưng giữ lâu hơn, đủ để đọc thẻ từ vựng (tối đa ~15 giây).
    pub fn say_long(&mut self, text: &str) {
        self.say(text);
        let n = text.chars().count() as i32;
        self.say_timer = (300 + n * 8).min(900);
    }

    fn pick<'a>(&mut self, list: &[&'a str]) -> &'a str {
        let k = self.rand(0, list.len() as i32) as usize;
        list[k]
    }

    /// Nói ngay (khi được tương tác), nếu bật chat.
    fn chat_now(&mut self, list: &[&str]) {
        if self.chat {
            let t = self.pick(list);
            self.say(t);
            self.chat_cd = self.chat_cd.max(600);
        }
    }

    /// Thỉnh thoảng tự nói một câu, không quá dày.
    fn chat_auto(&mut self, list: &[&str]) {
        if self.chat && self.chat_cd == 0 && self.bubble.is_none() {
            let t = self.pick(list);
            self.say(t);
            self.chat_cd = self.rand(1500, 3000);
        }
    }

    /// Ẩn/hiện cửa sổ con vật (và bong bóng của nó).
    pub fn set_visible(&mut self, show: bool) {
        self.visible = show;
        unsafe {
            ShowWindow(self.hwnd, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
        }
        if !show {
            if let Some(b) = &mut self.bubble {
                b.place(0, 0, &self.monitor, false);
            }
        }
    }

    /// Đặt lịch giơ biển nhắc; con vật sẽ làm ngay khi đang đứng yên được.
    pub fn notify(&mut self, kind: Notice, text: &str) {
        self.pending = Some((kind, text.to_string()));
    }

    /// Đổi màu thân.
    pub fn set_color(&mut self, color: usize) {
        self.color = color % COLORS.len();
    }

    /// Đặt thời tiết trực tiếp (dùng cho `--snapshot`).
    pub fn set_weather(&mut self, w: Weather) {
        self.weather = w;
    }

    /// Cộng/trừ độ vui (giữ trong 0..100).
    pub fn cheer(&mut self, amount: f32) {
        self.joy = (self.joy + amount).clamp(0.0, 100.0);
    }

    /// "No bụng 70% · Vui 80%".
    pub fn status_text(&self) -> String {
        format!(
            "No bụng {}% · Vui {}%",
            (100.0 - self.hunger).round() as i32,
            self.joy.round() as i32
        )
    }

    fn is_sad(&self) -> bool {
        self.joy < 25.0 || self.sad_timer > 0
    }

    /// Cho ăn món `kind`.
    pub fn start_feed(&mut self, kind: u8) {
        if !self.grounded() {
            return;
        }
        self.state = State::Eat;
        self.phase = 0;
        self.timer = 150;
        self.eating = Some(kind);
        self.say(match kind {
            0 => "Bánh mì! Măm măm~",
            1 => "Cá nướng thơm quá!",
            2 => "Kem mát lạnh!",
            _ => "Cơm ngon quá!",
        });
    }

    fn start_drive(&mut self) {
        self.start(State::Drive, 600, 1200);
        self.cheer(8.0);
        self.chat_now(SAY_DRIVE);
    }

    fn start_play(&mut self) {
        self.state = State::PlayBall;
        self.phase = 0;
        self.timer = self.rand(600, 1000);
        self.kick_cd = 0;
    }

    fn start_snowman(&mut self) {
        self.state = State::Snowman;
        self.phase = 0;
        self.timer = 360;
        self.snowman = 0;
        self.dir = 1;
    }

    /// Bắn một chùm pháo hoa phía trên đầu.
    fn firework(&mut self) {
        let s = self.scale as f32;
        let sf = self.sf();
        let colors = [
            0xFFFF_5A7A,
            0xFFFF_E066,
            0xFF7F_C8FF,
            0xFFB4_8CFF,
            0xFF8C_E07A,
        ];
        let color = colors[self.rand(0, colors.len() as i32) as usize];
        let (cx, cy) = (
            self.cx() + self.randf(-10.0, 10.0) * s,
            self.y - self.randf(8.0, 14.0) * s,
        );
        for i in 0..14 {
            let a = i as f32 / 14.0 * std::f32::consts::TAU;
            let v = self.randf(1.2, 2.0) * sf;
            self.spawn(PKind::Spark(color), cx, cy, a.cos() * v, a.sin() * v, 45);
        }
    }

    fn walk_bounds(&self) -> (f32, f32) {
        let bw = self.box_px().0;
        let (mut l, mut r) = (self.area.left as f32, self.area.right as f32 - bw);
        if let Support::Window { left, right, .. } = self.support {
            l = l.max(left as f32);
            r = r.min(right as f32 - bw);
        }
        (l, r.max(l))
    }

    /// Đi một bước; trả về phía mép vừa chạm (-1 trái / +1 phải).
    fn walk_step(&mut self, speed: f32) -> Option<i32> {
        let (l, r) = self.walk_bounds();
        self.x += self.dir as f32 * speed;
        if self.x <= l {
            self.x = l;
            return Some(-1);
        }
        if self.x >= r {
            self.x = r;
            return Some(1);
        }
        None
    }

    fn face(&mut self, tx: f32) {
        let d = tx - self.cx();
        if d.abs() > 3.0 {
            self.dir = if d > 0.0 { 1 } else { -1 };
        }
    }

    fn fall_off(&mut self, vx: f32, vy: f32) {
        self.state = State::Fall;
        self.support = Support::Floor;
        self.vx = vx;
        self.vy = vy;
    }

    /// Giữ con vật đứng trên chỗ đỡ của nó. Trả false nếu bị rơi.
    fn follow_support(&mut self, w: &World) -> bool {
        let bh = self.box_px().1;
        match self.support {
            Support::Floor => {
                self.y = self.area.bottom as f32 - bh;
                true
            }
            Support::Window {
                hwnd, left, top, ..
            } => {
                let cx = self.cx();
                let idx = w.plats.iter().position(|p| p.hwnd == hwnd);
                match idx {
                    Some(i) if plat_ok(w.plats, i, cx, &self.area) => {
                        let r = w.plats[i].rect;
                        let (dx, dy) = (r.left - left, r.top - top);
                        if dx.abs() + dy.abs() > 60 {
                            // Cửa sổ bị kéo mạnh -> văng ra.
                            let sf = self.sf();
                            self.fall_off(dx as f32 * 0.3, -2.0 * sf);
                            return false;
                        }
                        self.x += dx as f32;
                        self.y = r.top as f32 - bh;
                        self.support = Support::Window {
                            hwnd,
                            left: r.left,
                            top: r.top,
                            right: r.right,
                        };
                        true
                    }
                    _ => {
                        self.fall_off(0.0, 0.0);
                        false
                    }
                }
            }
        }
    }

    /// Kiểm tra đáp xuống mép cửa sổ / sàn trong lúc rơi.
    fn try_land(&mut self, w: &World, prev_feet: f32) -> bool {
        let feet = self.feet();
        let cx = self.cx();
        let mut best: Option<(f32, Support)> = None;
        for (i, p) in w.plats.iter().enumerate() {
            let top = p.rect.top as f32;
            if top >= prev_feet - 0.5
                && top <= feet
                && plat_ok(w.plats, i, cx, &self.area)
                && best.map_or(true, |(t, _)| top < t)
            {
                best = Some((
                    top,
                    Support::Window {
                        hwnd: p.hwnd,
                        left: p.rect.left,
                        top: p.rect.top,
                        right: p.rect.right,
                    },
                ));
            }
        }
        let floor = self.area.bottom as f32;
        if feet >= floor && best.map_or(true, |(t, _)| floor < t) {
            best = Some((floor, Support::Floor));
        }
        match best {
            Some((t, sup)) => {
                self.y = t - self.box_px().1;
                self.support = sup;
                true
            }
            None => false,
        }
    }

    // ---------- Bắt đầu hành động ----------

    pub fn respawn_top(&mut self) {
        let cur = sys::cursor_pos();
        let (area, mon) = sys::monitor_at(cur.x, cur.y);
        self.area = area;
        self.monitor = mon;
        let bw = (BODY_W * self.scale) as f32;
        let (l, r) = (
            area.left as f32,
            (area.right as f32 - bw).max(area.left as f32 + 1.0),
        );
        self.state = State::Parachute;
        self.x = self.randf(l, r);
        self.y = (area.top - (BODY_H + 16) * self.scale) as f32;
        self.vx = 0.0;
        self.vy = 0.0;
        self.support = Support::Floor;
    }

    pub fn jump(&mut self) {
        let sf = self.sf();
        self.state = State::Fall;
        self.vy = -8.0 * sf;
        self.vx = self.dir as f32 * 1.5 * sf;
    }

    /// Nhảy theo đường parabol tới (tx, chân ở độ cao target_feet).
    fn jump_to(&mut self, tx: f32, target_feet: f32) {
        let sf = self.sf();
        let g = GRAVITY * sf;
        let h = (self.feet() - target_feet).max(0.0);
        let extra = 14.0 * sf;
        let vy0 = -(2.0 * g * (h + extra)).sqrt();
        let t = -vy0 / g + (2.0 * extra / g).sqrt();
        self.face(tx);
        self.state = State::Fall;
        self.vy = vy0;
        self.vx = (tx - self.cx()) / t;
    }

    fn start_rocket(&mut self) {
        self.state = State::Rocket;
        self.phase = 0;
        self.timer = 50;
        self.vx = if self.rand(0, 3) == 0 {
            0.0
        } else {
            self.dir as f32 * self.randf(1.0, 3.0) * self.sf()
        };
        self.vy = 0.0;
    }

    fn start(&mut self, state: State, lo: i32, hi: i32) {
        self.state = state;
        self.phase = 0;
        self.timer = self.rand(lo, hi);
        if matches!(state, State::Walk | State::Sweep) {
            self.dir = if self.rand(0, 2) == 0 { -1 } else { 1 };
        }
    }

    fn start_climb(&mut self, side: i32) {
        let s = self.scale;
        self.state = State::Climb;
        self.wall = side;
        self.want_climb = false;
        self.timer = self.rand(250, 800);
        self.x = if side > 0 {
            (self.area.right - BODY_H * s) as f32
        } else {
            self.area.left as f32
        };
        self.y = (self.area.bottom - BODY_W * s) as f32;
    }

    fn jump_off_wall(&mut self) {
        let s = self.scale;
        let sf = self.sf();
        let wall = self.wall;
        self.state = State::Fall;
        self.support = Support::Floor;
        self.x = if wall > 0 {
            (self.area.right - BODY_W * s) as f32
        } else {
            self.area.left as f32
        };
        self.vx = -wall as f32 * 2.5 * sf;
        self.vy = -3.0 * sf;
        self.dir = -wall;
    }

    fn taskbar_below(&self) -> bool {
        self.monitor.bottom - self.area.bottom >= 20
    }

    fn try_jump_window(&mut self, w: &World) -> bool {
        let sf = self.sf();
        let feet = self.feet();
        let bw = self.box_px().0;
        let cx = self.cx();
        let mut cands: Vec<(f32, f32)> = Vec::new();
        for (i, p) in w.plats.iter().enumerate() {
            let r = p.rect;
            let rise = feet - r.top as f32;
            if rise < 40.0 * sf || rise > 520.0 * sf {
                continue;
            }
            let tx = cx.clamp(r.left as f32 + bw, r.right as f32 - bw);
            if (tx - cx).abs() > 600.0 * sf || !plat_ok(w.plats, i, tx, &self.area) {
                continue;
            }
            cands.push((tx, r.top as f32));
        }
        if cands.is_empty() {
            return false;
        }
        let k = self.rand(0, cands.len() as i32) as usize;
        let (tx, top) = cands[k];
        self.jump_to(tx, top);
        true
    }

    pub fn start_eat(&mut self) {
        if !self.grounded() {
            return;
        }
        self.state = State::Eat;
        self.phase = 0;
        self.timer = 150;
        self.eating = None;
        self.chat_now(SAY_EAT);
    }

    pub fn greet(&mut self, other_cx: f32) {
        self.face(other_cx);
        self.state = State::Wave;
        self.timer = 110;
        self.social_cd = 1500;
        self.spawn_heart();
        if self.rand(0, 2) == 0 {
            self.chat_auto(SAY_GREET);
        }
    }

    pub fn flee_from(&mut self, id: u32) {
        self.state = State::Flee;
        self.target = Some(id);
        self.timer = 400;
    }

    pub fn celebrate(&mut self) {
        self.social_cd = 1500;
        self.target = None;
        self.jump();
        self.spawn_heart();
    }

    pub fn start_baby_wave(&mut self) {
        self.state = State::Wave;
        self.timer = 120;
        self.spawn_heart();
    }

    /// Hành động chọn từ menu chuột phải.
    pub fn command(&mut self, a: Action, plats: &[Plat], pets: &[PetInfo]) {
        let on_ground = self.grounded();
        let w = World {
            cursor: sys::cursor_pos(),
            plats,
            pets,
            heavy: self.heavy,
            music: false,
            night: self.night,
            hour: 0,
            minute: 1,
            chat: self.chat,
            weather: self.weather,
            tet: self.tet,
            ball: None,
        };
        self.beach_trip = false;
        match a {
            Action::Rocket => self.start_rocket(),
            Action::Parachute => self.respawn_top(),
            Action::Jump => self.jump(),
            Action::Climb if on_ground && self.support == Support::Floor => {
                let mid = (self.area.left + self.area.right) as f32 / 2.0;
                self.start(State::Walk, 2000, 3000);
                self.dir = if self.cx() > mid { 1 } else { -1 };
                self.want_climb = true;
            }
            Action::JumpWindow if on_ground => {
                self.try_jump_window(&w);
            }
            Action::Hide if on_ground && self.support == Support::Floor && self.taskbar_below() => {
                self.start(State::Hide, 300, 500)
            }
            Action::ChaseCursor if on_ground => {
                self.start(State::Chase, 400, 600);
                self.target = None;
            }
            Action::Fish if on_ground => self.start_fish(),
            Action::Read if on_ground => self.start(State::Read, 500, 900),
            Action::Coffee if on_ground => self.start(State::Coffee, 450, 800),
            Action::Sneeze if on_ground => self.start(State::Sneeze, 45, 46),
            Action::Wave if on_ground => self.start(State::Wave, 120, 200),
            Action::Sweep if on_ground => self.start(State::Sweep, 300, 600),
            Action::Sleep if on_ground => self.start(State::Sleep, 600, 1200),
            Action::Beach => self.start_beach(),
            Action::Drive if on_ground => self.start_drive(),
            Action::Feed(k) if on_ground => self.start_feed(k),
            Action::PlayBall if on_ground => self.start_play(),
            Action::Snowman if on_ground && self.support == Support::Floor => self.start_snowman(),
            _ => {}
        }
    }

    fn start_fish(&mut self) {
        self.start(State::Fish, 180, 500);
        self.timer2 = self.rand(900, 1800);
    }

    /// Đi biển: nhảy dù từ trên cao, gần tới đất thì buông dù lao xuống biển.
    pub fn start_beach(&mut self) {
        self.respawn_top();
        self.beach_trip = true;
        self.water = 0.0;
        self.sand = 0.0;
        self.castle = 0;
    }

    fn start_dive(&mut self) {
        let sf = self.sf();
        let s = self.scale as f32;
        // Dù bay mất: vài cụm mây nhỏ chỗ cái dù.
        for i in 0..4 {
            let (cx, cy) = (self.cx() + (i as f32 - 1.5) * 4.0 * s, self.y - 12.0 * s);
            self.spawn(
                PKind::Cloud,
                cx,
                cy,
                (i as f32 - 1.5) * 0.4 * sf,
                -0.8 * sf,
                50,
            );
        }
        self.state = State::Beach;
        self.phase = 0;
        self.vx = 0.0;
        self.vy = 1.0 * sf;
        self.water = 0.0;
        self.sink = 0.0;
        if self.chat {
            self.say("Lao xuống biển nàooo!");
        }
    }

    fn start_notice(&mut self, kind: Notice, text: &str) {
        self.beach_trip = false;
        self.sink = 0.0;
        self.state = State::Notice;
        self.phase = 0;
        self.timer = 420;
        self.notice_icon = kind;
        self.say(text);
        self.spawn_heart();
    }

    fn pick_next(&mut self, w: &World) -> Option<Event> {
        let baby = self.parent.is_some();
        let on_floor = self.support == Support::Floor;
        let others: Vec<u32> = w
            .pets
            .iter()
            .filter(|p| p.id != self.id && p.grounded && p.parent.is_none())
            .map(|p| p.id)
            .collect();
        let has_baby = w.pets.iter().any(|p| p.parent == Some(self.id));

        #[derive(Clone, Copy)]
        enum A {
            Walk,
            Idle,
            Jump,
            Rocket,
            Sleep,
            Wave,
            Sweep,
            Parachute,
            ChaseCursor,
            Hide,
            Fish,
            Read,
            Coffee,
            Sneeze,
            ChasePet,
            Baby,
            JumpWindow,
            Beach,
            Drive,
            PlayBall,
            Snowman,
        }
        let table = [
            (30, A::Walk),
            (14, A::Idle),
            (4, A::Jump),
            (5, A::Rocket),
            (if w.night { 25 } else { 5 }, A::Sleep),
            (4, A::Wave),
            (5, A::Sweep),
            (3, A::Parachute),
            (4, A::ChaseCursor),
            (
                if on_floor && self.taskbar_below() {
                    4
                } else {
                    0
                },
                A::Hide,
            ),
            (if on_floor && !baby { 4 } else { 0 }, A::Fish),
            (4, A::Read),
            (if baby { 0 } else { 4 }, A::Coffee),
            (3, A::Sneeze),
            (if !baby && !others.is_empty() { 4 } else { 0 }, A::ChasePet),
            (
                if !baby && !has_baby && w.pets.len() < 10 {
                    1
                } else {
                    0
                },
                A::Baby,
            ),
            (6, A::JumpWindow),
            (
                if on_floor && !baby && !w.night && w.weather == Weather::Clear {
                    3
                } else {
                    0
                },
                A::Beach,
            ),
            (if baby { 0 } else { 3 }, A::Drive),
            (if w.ball.is_some() { 30 } else { 0 }, A::PlayBall),
            (
                if on_floor && w.weather == Weather::Snow {
                    8
                } else {
                    0
                },
                A::Snowman,
            ),
        ];
        let total: i32 = table.iter().map(|(wt, _)| *wt).sum();
        let mut r = self.rand(0, total);
        let mut pick = A::Idle;
        for (wt, a) in table {
            if r < wt {
                pick = a;
                break;
            }
            r -= wt;
        }
        match pick {
            A::Walk => self.start(State::Walk, 120, 480),
            A::Idle => {
                self.start(State::Idle, 60, 240);
                if self.rand(0, 3) == 0 {
                    let list = match w.hour {
                        5..=9 => SAY_MORNING,
                        11..=12 => SAY_NOON,
                        18..=21 => SAY_EVENING,
                        22..=23 | 0..=4 => SAY_NIGHT,
                        _ => SAY_IDLE,
                    };
                    let list = if self.hunger > 75.0 {
                        SAY_HUNGRY
                    } else if self.is_sad() {
                        SAY_SAD
                    } else if w.tet {
                        SAY_TET
                    } else if w.weather == Weather::Rain {
                        SAY_RAIN
                    } else if w.weather == Weather::Snow {
                        SAY_SNOW
                    } else if self.rand(0, 2) == 0 {
                        list
                    } else {
                        SAY_IDLE
                    };
                    self.chat_auto(list);
                }
            }
            A::Jump => self.jump(),
            A::Rocket => self.start_rocket(),
            A::Sleep => {
                let (lo, hi) = if w.night { (1200, 3000) } else { (400, 900) };
                self.start(State::Sleep, lo, hi);
                self.chat_auto(SAY_SLEEP);
            }
            A::Wave => self.start(State::Wave, 90, 160),
            A::Sweep => self.start(State::Sweep, 240, 500),
            A::Parachute => self.respawn_top(),
            A::ChaseCursor => {
                self.start(State::Chase, 300, 500);
                self.target = None;
            }
            A::Hide => self.start(State::Hide, 300, 500),
            A::Fish => self.start_fish(),
            A::Read => self.start(State::Read, 500, 900),
            A::Coffee => self.start(State::Coffee, 450, 800),
            A::Sneeze => self.start(State::Sneeze, 45, 46),
            A::ChasePet => {
                let k = self.rand(0, others.len() as i32) as usize;
                self.start(State::Chase, 300, 500);
                self.target = Some(others[k]);
            }
            A::Baby => {
                self.start_baby_wave();
                return Some(Event::SpawnBaby(self.id));
            }
            A::JumpWindow => {
                if !self.try_jump_window(w) {
                    self.start(State::Walk, 120, 480);
                }
            }
            A::Beach => self.start_beach(),
            A::Drive => self.start_drive(),
            A::PlayBall => self.start_play(),
            A::Snowman => self.start_snowman(),
        }
        None
    }

    // ---------- Cập nhật mỗi khung hình (~60 fps) ----------

    pub fn update(&mut self, w: &World) -> Option<Event> {
        self.tick += 1;
        self.cursor = w.cursor;
        self.chat = w.chat;
        if self.beach_trip && !matches!(self.state, State::Parachute | State::Beach) {
            self.beach_trip = false; // chuyến đi biển bị ngắt ngang
        }
        if w.heavy && !self.heavy && self.parent.is_none() {
            self.chat_auto(SAY_HOT);
        }
        self.heavy = w.heavy;
        self.night = w.night;
        if self.social_cd > 0 {
            self.social_cd -= 1;
        }
        if self.chat_cd > 0 {
            self.chat_cd -= 1;
        }
        if self.sad_timer > 0 {
            self.sad_timer -= 1;
        }
        if self.kick_cd > 0 {
            self.kick_cd -= 1;
        }
        // Đói dần sau ~5 giờ, buồn dần sau ~4 giờ không ai chơi cùng.
        self.hunger = (self.hunger + 100.0 / (5.0 * 3600.0 * 60.0)).min(100.0);
        self.joy = (self.joy - 100.0 / (4.0 * 3600.0 * 60.0)).max(0.0);
        if self.weather != w.weather && self.parent.is_none() {
            match w.weather {
                Weather::Rain => self.chat_now(SAY_RAIN),
                Weather::Snow => self.chat_now(SAY_SNOW),
                Weather::Clear => {}
            }
        }
        self.weather = w.weather;
        self.tet = w.tet;
        self.weather_particles();
        // Rê chuột lên con vật ~1 giây: nó nói chỉ số no/vui.
        let (bw, bh) = self.box_px();
        let c = w.cursor;
        let over = (c.x as f32) >= self.x
            && (c.x as f32) <= self.x + bw
            && (c.y as f32) >= self.y
            && (c.y as f32) <= self.y + bh;
        if over && !self.dragging && self.state != State::Ride {
            self.hover += 1;
            if self.hover == 50 {
                let t = self.status_text();
                self.say(&t);
            }
        } else {
            self.hover = 0;
        }
        if self.say_timer > 0 {
            self.say_timer -= 1;
            if self.say_timer == 0 {
                self.bubble = None;
            }
        }
        if self.pending.is_some()
            && self.grounded()
            && !matches!(self.state, State::Hide | State::Eat | State::Notice)
        {
            if let Some((kind, text)) = self.pending.take() {
                self.start_notice(kind, &text);
            }
        }
        let (bw, bh) = self.box_px();
        let (area, mon) = sys::monitor_at((self.x + bw / 2.0) as i32, (self.y + bh / 2.0) as i32);
        self.area = area;
        self.monitor = mon;

        if self.tick % 120 == 0 {
            unsafe {
                SetWindowPos(
                    self.hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }

        let sf = self.sf();
        let mut ev = None;

        if self.grounded() {
            self.follow_support(w);
        }
        if self.grounded() {
            self.global_triggers(w);
        }

        match self.state {
            State::Drag => {
                let c = w.cursor;
                let dx = (c.x - self.drag_last.x) as f32;
                let dy = (c.y - self.drag_last.y) as f32;
                self.drag_vx = self.drag_vx * 0.5 + dx * 0.5;
                self.drag_vy = self.drag_vy * 0.5 + dy * 0.5;
                self.drag_last = c;
            }
            State::Parachute => {
                let prev = self.feet();
                self.y += 1.0 * sf;
                self.x += (self.tick as f32 * 0.04).sin() * 0.6 * sf;
                let (l, r) = (
                    self.area.left as f32,
                    (self.area.right - BODY_W * self.scale) as f32,
                );
                self.x = self.x.clamp(l, r.max(l));
                if self.beach_trip {
                    let floor = self.area.bottom as f32;
                    if self.feet() >= floor - 16.0 * self.scale as f32 {
                        self.start_dive();
                    }
                } else if self.try_land(w, prev) {
                    self.land();
                }
            }
            State::Fall => {
                let prev = self.feet();
                self.vy += GRAVITY * sf;
                self.y += self.vy;
                self.x += self.vx;
                let (l, r) = (
                    self.area.left as f32,
                    (self.area.right - BODY_W * self.scale) as f32,
                );
                if self.x < l || self.x > r {
                    self.vx = -self.vx * 0.7;
                    self.dir = -self.dir;
                    self.x = self.x.clamp(l, r.max(l));
                }
                if self.vy > 0.0 && self.try_land(w, prev) {
                    let hard = self.vy > 11.0 * sf;
                    self.vx = 0.0;
                    self.vy = 0.0;
                    if hard {
                        self.state = State::Dizzy;
                        self.timer = 160;
                        self.chat_now(SAY_DIZZY);
                    } else {
                        self.land();
                    }
                }
            }
            State::Land => {
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 30, 90);
                }
            }
            State::Walk => {
                let sp = if self.heavy || self.hunger > 80.0 || self.is_sad() {
                    0.6
                } else {
                    1.0
                } * sf;
                if let Some(side) = self.walk_step(sp) {
                    match self.support {
                        Support::Floor => {
                            if self.want_climb || self.rand(0, 100) < 35 {
                                self.start_climb(side);
                            } else {
                                self.dir = -side;
                            }
                        }
                        Support::Window { .. } => {
                            if self.rand(0, 2) == 0 {
                                self.dir = -side;
                            } else {
                                let d = self.dir as f32;
                                self.fall_off(d * 1.5 * sf, -2.0 * sf);
                            }
                        }
                    }
                }
                ev = self.tick_timer(w);
            }
            State::Sweep => {
                if let Some(side) = self.walk_step(0.35 * sf) {
                    self.dir = -side;
                }
                if self.tick % 5 == 0 {
                    let (bx, by) = self.body_px(18.0, 9.0, self.dir < 0);
                    let vx = -self.dir as f32 * self.randf(0.3, 1.2) * sf;
                    let vy = -self.randf(0.2, 0.9) * sf;
                    self.spawn(PKind::Dust, bx, by, vx, vy, 24);
                }
                ev = self.tick_timer(w);
            }
            State::Idle | State::Wave | State::Dizzy | State::Read | State::Sign => {
                ev = self.tick_timer(w);
            }
            State::Coffee => {
                if self.tick % 20 == 0 && self.timer % 150 >= 30 {
                    let (sx, sy) = self.body_px(14.5, 3.0, false);
                    self.spawn(PKind::Steam, sx, sy, 0.0, -0.5 * sf, 40);
                }
                ev = self.tick_timer(w);
            }
            State::Dance => {
                if self.tick % 30 == 0 {
                    let side = if self.rand(0, 2) == 0 { -1.0 } else { 15.0 };
                    let (nx, ny) = self.body_px(side, 0.0, false);
                    self.spawn(PKind::Note, nx, ny, 0.0, -0.6 * sf, 80);
                }
            }
            State::Sleep => {
                if self.tick % 50 == 0 {
                    let (zx, zy) = self.body_px(11.0, -1.0, false);
                    self.spawn(PKind::Zzz, zx, zy, 0.0, -0.45 * sf, 110);
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 40, 41);
                }
            }
            State::Rocket => self.update_rocket(),
            State::Climb => {
                self.y -= 0.7 * sf;
                self.timer -= 1;
                if self.y <= self.area.top as f32 {
                    if self.rand(0, 2) == 0 {
                        let s = self.scale;
                        self.state = State::Ceiling;
                        self.y = self.area.top as f32;
                        self.dir = -self.wall;
                        self.x = if self.wall > 0 {
                            (self.area.right - BODY_W * s) as f32
                        } else {
                            self.area.left as f32
                        };
                        self.timer = self.rand(200, 600);
                    } else {
                        self.jump_off_wall();
                    }
                } else if self.timer <= 0 {
                    self.jump_off_wall();
                }
            }
            State::Ceiling => {
                self.y = self.area.top as f32;
                let hit = self.walk_step(0.8 * sf).is_some();
                self.timer -= 1;
                if hit || self.timer <= 0 {
                    if self.rand(0, 2) == 0 {
                        self.state = State::Parachute;
                    } else {
                        self.fall_off(0.0, 0.0);
                    }
                }
            }
            State::Chase => ev = self.update_chase(w),
            State::Flee => {
                let tx = self
                    .target
                    .and_then(|id| w.pets.iter().find(|p| p.id == id))
                    .map(|p| p.cx);
                match tx {
                    Some(tx) => {
                        self.dir = if tx > self.cx() { -1 } else { 1 };
                        if let Some(side) = self.walk_step(1.7 * sf) {
                            self.dir = -side;
                            self.x += self.dir as f32 * 3.0 * sf;
                        }
                        self.timer -= 1;
                        if self.timer <= 0 {
                            self.target = None;
                            self.start(State::Idle, 60, 120);
                        }
                    }
                    None => self.start(State::Idle, 60, 120),
                }
            }
            State::Follow => {
                let parent = self
                    .parent
                    .and_then(|id| w.pets.iter().find(|p| p.id == id))
                    .copied();
                match parent {
                    Some(p) => {
                        let dx = p.cx - self.cx();
                        self.face(p.cx);
                        if dx.abs() < 30.0 * sf {
                            if p.grounded && p.feet < self.feet() - 20.0 * sf {
                                self.jump_to(p.cx + 20.0 * sf * -self.dir as f32, p.feet);
                            } else {
                                self.start(State::Idle, 60, 200);
                            }
                        } else {
                            self.walk_step(1.5 * sf);
                        }
                        self.timer -= 1;
                        if self.timer <= 0 && self.state == State::Follow {
                            self.start(State::Idle, 60, 120);
                        }
                    }
                    None => self.start(State::Idle, 60, 120),
                }
            }
            State::Hide => self.update_hide(),
            State::Eat => {
                self.timer -= 1;
                if self.phase == 0 {
                    if self.tick % 8 == 0 {
                        let (mx, my) = self.body_px(7.0, 6.0, false);
                        let vx = self.randf(-1.0, 1.0) * sf;
                        self.spawn(PKind::Crumb, mx, my, vx, -1.0 * sf, 30);
                    }
                    if self.timer <= 0 {
                        self.phase = 1;
                        self.timer = 50;
                        let (mx, my) = self.body_px(7.0, 4.0, false);
                        self.spawn(PKind::Cloud, mx, my, 0.3 * sf, -0.6 * sf, 60);
                    }
                } else if self.timer <= 0 {
                    self.spawn_heart();
                    match self.eating.take() {
                        Some(_) => {
                            self.hunger = (self.hunger - 45.0).max(0.0);
                            self.cheer(12.0);
                            self.chat_now(SAY_FEED);
                        }
                        None => {
                            self.hunger = (self.hunger - 10.0).max(0.0);
                            self.cheer(4.0);
                        }
                    }
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Fish => {
                self.timer -= 1;
                self.timer2 -= 1;
                if self.timer <= 0 {
                    if self.phase == 0 {
                        self.phase = 1;
                        self.timer = 50;
                    } else {
                        // Câu được cá!
                        let (fx, fy) = self.body_px(18.0, 12.0, self.dir < 0);
                        let vx = -self.dir as f32 * 1.4 * sf;
                        self.spawn(PKind::Fish, fx, fy, vx, -5.5 * sf, 70);
                        self.spawn_heart();
                        self.chat_auto(SAY_FISH);
                        self.phase = 0;
                        self.timer = self.rand(240, 600);
                    }
                }
                if self.timer2 <= 0 {
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Sneeze => {
                self.timer -= 1;
                if self.timer <= 0 {
                    let (mx, my) = self.body_px(14.0, 4.0, self.dir < 0);
                    for _ in 0..10 {
                        let vx = self.dir as f32 * self.randf(1.5, 4.0) * sf;
                        let vy = self.randf(-1.5, 0.8) * sf;
                        self.spawn(PKind::Spray, mx, my, vx, vy, 30);
                    }
                    let d = self.dir as f32;
                    self.fall_off(-d * 4.5 * sf, -3.5 * sf);
                    self.phase = 1;
                }
            }
            State::Beach => self.update_beach(),
            State::Drive => {
                let rider = w
                    .pets
                    .iter()
                    .find(|p| p.parent == Some(self.id) && p.riding)
                    .map(|p| p.color);
                if rider.is_some() && self.passenger.is_none() {
                    self.chat_now(&["Lên xe nào con!", "Thắt dây an toàn nhé!", "Cả nhà đi chơi!"]);
                    self.cheer(5.0);
                }
                self.passenger = rider;
                let fast = if self.hunger > 80.0 { 1.4 } else { 2.2 };
                if let Some(side) = self.walk_step(fast * sf) {
                    self.dir = -side;
                    if self.rand(0, 3) == 0 {
                        self.chat_auto(SAY_DRIVE);
                    }
                }
                if self.tick % 4 == 0 {
                    let (ex, ey) = self.body_px(-5.0, 7.5, self.dir < 0);
                    let vx = -self.dir as f32 * self.randf(0.5, 1.5) * sf;
                    let vy = -self.randf(0.1, 0.6) * sf;
                    self.spawn(PKind::Smoke, ex, ey, vx, vy, 26);
                }
                if self.rand(0, 500) == 0 {
                    self.chat_auto(SAY_DRIVE);
                }
                ev = self.tick_timer(w);
            }
            State::PlayBall => ev = self.update_play(w),
            State::Ride => {
                let parent = self
                    .parent
                    .and_then(|id| w.pets.iter().find(|p| p.id == id))
                    .copied();
                match parent {
                    Some(p) if p.driving => {
                        let (bw, bh) = self.box_px();
                        self.dir = p.dir;
                        self.x = p.cx - bw / 2.0 - p.dir as f32 * 5.0 * self.scale as f32;
                        self.y = p.feet - bh;
                    }
                    _ => {
                        // Xe dừng: nhảy xuống.
                        self.support = Support::Floor;
                        self.jump();
                        self.spawn_heart();
                    }
                }
            }
            State::Snowman => {
                self.timer -= 1;
                if self.phase == 0 {
                    self.snowman = (1 + (360 - self.timer) / 120).clamp(1, 3);
                    if self.tick % 7 == 0 {
                        let (dx, dy) = self.body_px(16.0, 8.0, false);
                        let vx = self.randf(-0.4, 1.0) * sf;
                        let vy = -self.randf(0.8, 1.8) * sf;
                        self.spawn(PKind::Snow, dx, dy, vx, vy, 26);
                    }
                    if self.timer <= 0 {
                        self.snowman = 3;
                        self.phase = 1;
                        self.timer = 300;
                        self.spawn_heart();
                        self.cheer(10.0);
                        self.chat_now(&["Người tuyết xong rồi!", "Đẹp trai chưa nè!"]);
                    }
                } else if self.timer <= 0 {
                    self.snowman = 0;
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Notice => {
                self.timer -= 1;
                if self.tick % 60 == 0 {
                    self.spawn_heart();
                }
                if self.notice_icon == Notice::Lixi && self.tick % 25 == 0 {
                    self.firework();
                }
                if self.timer <= 0 {
                    self.start(State::Idle, 60, 120);
                }
            }
        }

        self.update_particles();
        ev
    }

    fn tick_timer(&mut self, w: &World) -> Option<Event> {
        self.timer -= 1;
        if self.timer <= 0 {
            return self.pick_next(w);
        }
        None
    }

    fn land(&mut self) {
        self.state = State::Land;
        self.timer = 8;
    }

    /// Những thứ có thể "ngắt ngang" khi đang đứng: nhạc, biển báo giờ, mồ hôi, con theo mẹ.
    fn global_triggers(&mut self, w: &World) {
        let sf = self.sf();
        use State::*;
        if w.music && matches!(self.state, Idle | Walk | Sweep | Read | Coffee | Wave) {
            self.state = Dance;
            self.phase = 0;
            self.chat_auto(SAY_MUSIC);
        }
        if !w.music && self.state == Dance {
            self.start(Idle, 30, 60);
        }
        if self.parent.is_none()
            && w.minute == 0
            && w.hour != self.hour_shown
            && matches!(
                self.state,
                Idle | Walk | Sweep | Read | Coffee | Fish | Dance
            )
        {
            self.hour_shown = w.hour;
            self.sign_hour = w.hour;
            self.state = Sign;
            self.timer = 360;
            if self.chat {
                self.say(&format!("{} giờ rồi đó!", w.hour));
            }
        }
        if w.heavy && self.tick % 45 == 0 && self.state != Sleep && self.state != Hide {
            let (sx, sy) = self.body_px(11.5, 0.0, false);
            self.spawn(PKind::Sweat, sx, sy, 0.4 * sf, -0.8 * sf, 40);
        }
        if let Some(pid) = self.parent {
            let parent_driving = w.pets.iter().any(|p| p.id == pid && p.driving);
            if parent_driving && matches!(self.state, Idle | Walk | Sweep | Follow) {
                self.state = Ride;
                self.target = Some(pid);
                self.spawn_heart();
                if self.rand(0, 2) == 0 {
                    self.chat_now(&["Chở con với!", "Đi chơi với bố mẹ!", "Yeah, đi xe!"]);
                }
                return;
            }
            if matches!(self.state, Idle | Walk | Sweep) {
                if let Some(p) = w.pets.iter().find(|p| p.id == pid) {
                    if p.grounded && (p.cx - self.cx()).abs() > 110.0 * sf {
                        self.state = Follow;
                        self.target = Some(pid);
                        self.timer = 900;
                    }
                }
            }
        }
    }

    /// Chạy tới quả bóng và đá nó.
    fn update_play(&mut self, w: &World) -> Option<Event> {
        let sf = self.sf();
        let s = self.scale as f32;
        let Some(b) = w.ball else {
            self.start(State::Idle, 60, 120);
            return None;
        };
        self.face(b.cx);
        let dx = b.cx - self.cx();
        let reach = b.r + self.box_px().0 / 2.0;
        let low = b.cy + b.r >= self.feet() - 8.0 * s;
        let mut ev = None;
        if dx.abs() > reach * 0.8 {
            let sp = if self.parent.is_some() { 1.8 } else { 2.3 } * sf;
            self.walk_step(sp);
        } else if low && self.kick_cd == 0 {
            let d = if dx >= 0.0 { 1.0 } else { -1.0 };
            let vx = d * self.randf(4.0, 9.0) * sf;
            let vy = -self.randf(3.0, 9.0) * sf;
            ev = Some(Event::KickBall(vx, vy));
            self.kick_cd = 45;
            self.cheer(3.0);
            self.spawn_heart();
            if self.rand(0, 3) == 0 {
                self.chat_now(SAY_BALL);
            }
        }
        self.timer -= 1;
        if self.timer <= 0 {
            self.start(State::Idle, 60, 120);
        }
        ev
    }

    /// Hạt mưa / bông tuyết rơi quanh con vật.
    fn weather_particles(&mut self) {
        if !self.visible || self.state == State::Ride {
            return;
        }
        let sf = self.sf();
        let s = self.scale as f32;
        let left = self.x - (BODY_X as f32) * s;
        let width = (GW as f32) * s;
        let top = self.y - (BODY_Y as f32 - 5.0) * s;
        match self.weather {
            Weather::Rain if self.tick % 3 == 0 => {
                let x = self.cx() + self.randf(-6.0, 6.0) * s;
                self.spawn(PKind::Rain, x, top, 0.0, 4.5 * sf, 40);
            }
            Weather::Snow if self.tick % 7 == 0 => {
                let x = left + self.randf(0.0, width);
                self.spawn(PKind::Snow, x, top - 4.0 * s, 0.0, 0.7 * sf, 160);
            }
            _ => {}
        }
        if self.is_sad() && self.state == State::Idle && self.tick % 90 == 0 {
            let (tx, ty) = self.body_px(4.0, 4.0, false);
            self.spawn(PKind::Sweat, tx, ty, 0.0, 0.5 * sf, 35);
        }
    }

    /// Chuyến đi biển: 0 lao xuống, 1 bơi, 2 lên bờ, 3 xây lâu đài cát, 4 ngồi ghế, 5 dọn về.
    fn update_beach(&mut self) {
        let sf = self.sf();
        let s = self.scale as f32;
        let floor = self.area.bottom as f32;
        match self.phase {
            0 => {
                self.water = (self.water + 0.06).min(1.0);
                self.vy += GRAVITY * sf * 0.6;
                self.y += self.vy;
                // Đang lộn ngược: đáy hộp thân là đầu.
                let surface = floor - 3.0 * s;
                if self.feet() >= surface {
                    let cx = self.cx();
                    for _ in 0..18 {
                        let x = cx + self.randf(-6.0, 6.0) * s;
                        let vx = self.randf(-2.5, 2.5) * sf;
                        let vy = -self.randf(2.0, 6.0) * sf;
                        self.spawn(PKind::Spray, x, surface, vx, vy, 45);
                    }
                    self.water = 1.0;
                    self.y = floor - self.box_px().1;
                    self.vy = 0.0;
                    self.sink = 5.0;
                    self.phase = 1;
                    self.timer = self.rand(480, 900);
                    self.dir = if self.rand(0, 2) == 0 { -1 } else { 1 };
                }
            }
            1 => {
                self.sink += (3.0 - self.sink) * 0.03;
                if let Some(side) = self.walk_step(0.45 * sf) {
                    self.dir = -side;
                }
                if self.rand(0, 300) == 0 {
                    self.dir = -self.dir;
                }
                if self.tick % 30 == 0 {
                    let (bx, by) = self.body_px(12.0, 3.0 + self.sink, self.dir < 0);
                    self.spawn(PKind::Bubble, bx, by, 0.0, -0.35 * sf, 50);
                }
                if self.tick % 10 == 0 {
                    let (fx, _) = self.body_px(14.0, 0.0, self.dir < 0);
                    let vx = self.dir as f32 * self.randf(0.5, 1.5) * sf;
                    let vy = -self.randf(0.8, 2.0) * sf;
                    self.spawn(PKind::Spray, fx, floor - 3.0 * s, vx, vy, 25);
                }
                if self.tick % 240 == 120 && self.timer > 200 {
                    self.chat_auto(&["Nước mát quá!", "Bơi giỏi chưa nè!", "Biển đẹp ghê~"]);
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.phase = 2;
                }
            }
            2 => {
                self.sink = (self.sink - 0.03).max(0.0);
                self.water = (self.water - 0.012).max(0.0);
                self.sand = (self.sand + 0.015).min(1.0);
                if let Some(side) = self.walk_step(0.4 * sf) {
                    self.dir = -side;
                }
                if self.water <= 0.0 && self.sink <= 0.0 {
                    self.sand = 1.0;
                    self.phase = 3;
                    self.timer = 300;
                    self.castle = 0;
                    self.dir = 1;
                }
            }
            3 => {
                self.timer -= 1;
                self.castle = (1 + (300 - self.timer) / 100).clamp(1, 3);
                if self.tick % 7 == 0 {
                    let (dx, dy) = self.body_px(16.0, 8.0, false);
                    let vx = self.randf(-0.4, 1.0) * sf;
                    let vy = -self.randf(0.8, 1.8) * sf;
                    self.spawn(PKind::Dust, dx, dy, vx, vy, 26);
                }
                if self.timer <= 0 {
                    self.castle = 3;
                    self.spawn_heart();
                    self.chat_auto(&["Lâu đài cát xong rồi!", "Đẹp chưa nè!"]);
                    self.phase = 4;
                    self.timer = self.rand(600, 1000);
                }
            }
            4 => {
                self.timer -= 1;
                if self.tick % 400 == 200 {
                    self.chat_auto(&[
                        "Thư giãn quá~",
                        "Nắng đẹp ghê!",
                        "Ước gì ngày nào cũng thế này...",
                    ]);
                }
                if self.timer <= 0 {
                    self.phase = 5;
                    self.timer = 60;
                }
            }
            _ => {
                self.sand = (self.sand - 1.0 / 60.0).max(0.0);
                self.timer -= 1;
                if self.timer <= 0 {
                    self.beach_trip = false;
                    self.sand = 0.0;
                    self.castle = 0;
                    self.start(State::Idle, 60, 120);
                }
            }
        }
    }

    fn update_rocket(&mut self) {
        let sf = self.sf();
        let s = self.scale as f32;
        let (lx, ny) = self.body_px(-1.5, 8.0, false);
        let (rx, _) = self.body_px(14.5, 8.0, false);
        if self.phase == 0 {
            if self.tick % 3 == 0 {
                for nx in [lx, rx] {
                    let vx = self.randf(-1.2, 1.2) * sf;
                    let vy = -self.randf(0.0, 0.5) * sf;
                    self.spawn(PKind::Smoke, nx, ny, vx, vy, 30);
                }
            }
            self.timer -= 1;
            if self.timer <= 0 {
                self.phase = 1;
                self.support = Support::Floor;
            }
        } else {
            self.vy = (self.vy - 0.22 * sf).max(-9.0 * sf);
            self.y += self.vy;
            self.x += self.vx;
            let (l, r) = (
                self.area.left as f32,
                (self.area.right - BODY_W * self.scale) as f32,
            );
            if self.x < l || self.x > r {
                self.vx = -self.vx;
                self.x = self.x.clamp(l, r.max(l));
            }
            for nx in [lx, rx] {
                let jitter = self.randf(-0.6, 0.6) * sf;
                self.spawn(PKind::Smoke, nx, ny + 3.0 * s, jitter, 1.2 * sf, 34);
            }
            if self.y < (self.area.top - (BODY_H + 20) * self.scale) as f32 {
                self.respawn_top();
            }
        }
    }

    fn update_chase(&mut self, w: &World) -> Option<Event> {
        let sf = self.sf();
        let tx = match self.target {
            None => Some(w.cursor.x as f32),
            Some(id) => w.pets.iter().find(|p| p.id == id).map(|p| p.cx),
        };
        let Some(tx) = tx else {
            self.start(State::Idle, 60, 120);
            return None;
        };
        self.face(tx);
        let dx = tx - self.cx();
        if dx.abs() > 6.0 {
            let sp = if self.parent.is_some() { 1.6 } else { 2.0 } * sf;
            self.walk_step(sp);
        }
        if self.target.is_none() {
            let feet = self.feet();
            let cy = w.cursor.y as f32;
            if dx.abs() < 30.0 * sf && cy > feet - 160.0 * sf && cy < feet + 10.0 {
                // Vồ con trỏ!
                self.state = State::Fall;
                self.vy = -7.0 * sf;
                self.vx = self.dir as f32 * 3.0 * sf;
                self.spawn_heart();
                return None;
            }
        }
        self.timer -= 1;
        if self.timer <= 0 {
            self.target = None;
            return self.pick_next(w);
        }
        None
    }

    fn update_hide(&mut self) {
        let sf = self.sf();
        match self.phase {
            0 => {
                self.sink += 0.12;
                if self.sink >= 7.0 {
                    self.sink = 7.0;
                    self.phase = 1;
                }
            }
            1 => {
                self.timer -= 1;
                let near = (self.cursor.x as f32 - self.cx()).abs() < 50.0 * sf
                    && (self.cursor.y as f32) > self.feet() - 120.0 * sf;
                if near || self.timer <= 0 {
                    self.phase = 2;
                }
            }
            _ => {
                self.sink -= 0.4;
                if self.sink <= 0.0 {
                    self.sink = 0.0;
                    self.jump();
                }
            }
        }
    }

    fn update_particles(&mut self) {
        let tick = self.tick as f32;
        for p in &mut self.particles {
            p.life -= 1;
            p.x += p.vx;
            p.y += p.vy;
            let age = (p.max - p.life) as f32;
            match p.kind {
                PKind::Smoke | PKind::Cloud => {
                    p.vx *= 0.95;
                    p.vy *= 0.95;
                }
                PKind::Dust => p.vy += 0.05,
                PKind::Zzz | PKind::Note | PKind::Steam | PKind::Bubble => {
                    p.x += (age * 0.08).sin() * 0.4
                }
                PKind::Sweat => p.vy += 0.15,
                PKind::Spray => p.vy += 0.1,
                PKind::Crumb => p.vy += 0.2,
                PKind::Fish => {
                    p.vy += 0.25;
                    let _ = tick;
                }
                PKind::Heart => {}
                PKind::Rain => {}
                PKind::Snow => p.x += (age * 0.05).sin() * 0.5,
                PKind::Spark(_) => {
                    p.vx *= 0.96;
                    p.vy = p.vy * 0.96 + 0.04;
                }
            }
        }
        self.particles.retain(|p| p.life > 0);
    }

    // ---------- Chuột ----------

    pub fn begin_drag(&mut self) {
        let pt = sys::cursor_pos();
        if self.state == State::Climb {
            // Gỡ khỏi tường: đổi lại hộp thân nằm ngang.
            self.state = State::Idle;
        }
        self.dragging = true;
        self.drag_moved = false;
        self.drag_start = pt;
        self.drag_last = pt;
        self.drag_vx = 0.0;
        self.drag_vy = 0.0;
        self.drag_off = POINT {
            x: pt.x - self.x as i32,
            y: pt.y - self.y as i32,
        };
        self.state = State::Drag;
        self.sink = 0.0;
        self.phase = 0;
        self.target = None;
        self.support = Support::Floor;
        self.beach_trip = false;
        self.water = 0.0;
        self.sand = 0.0;
        self.castle = 0;
        self.eating = None;
        self.snowman = 0;
    }

    pub fn drag_move(&mut self) {
        if !self.dragging {
            return;
        }
        let pt = sys::cursor_pos();
        if (pt.x - self.drag_start.x).abs() + (pt.y - self.drag_start.y).abs() > 4 {
            self.drag_moved = true;
        }
        self.x = (pt.x - self.drag_off.x) as f32;
        self.y = (pt.y - self.drag_off.y) as f32;
    }

    pub fn end_drag(&mut self) {
        if !self.dragging {
            return;
        }
        self.dragging = false;
        let (area, mon) = sys::monitor_at(self.cx() as i32, self.feet() as i32);
        self.area = area;
        self.monitor = mon;
        let sf = self.sf();
        let speed = self.drag_vx.hypot(self.drag_vy);
        if !self.drag_moved {
            self.jump();
            self.spawn_heart();
            self.cheer(3.0);
            if self.rand(0, 2) == 0 {
                self.chat_now(SAY_CLICK);
            }
        } else if speed > 6.0 * sf {
            let lim = 22.0 * sf;
            self.state = State::Fall;
            self.vx = self.drag_vx.clamp(-lim, lim);
            self.vy = self.drag_vy.clamp(-lim, lim);
            if self.vx != 0.0 {
                self.dir = if self.vx > 0.0 { 1 } else { -1 };
            }
        } else if self.area.bottom as f32 - self.feet() > 40.0 * sf {
            self.state = State::Parachute;
        } else {
            self.fall_off(0.0, 0.0);
        }
    }

    /// Vẽ một tư thế ra bộ đệm (dùng cho `--snapshot` để kiểm tra sprite).
    pub fn snapshot(
        &mut self,
        state: State,
        phase: i32,
        night: bool,
        heavy: bool,
    ) -> (i32, i32, Vec<u32>) {
        self.state = state;
        self.tick = 20;
        self.night = night;
        self.heavy = heavy;
        self.phase = 0;
        self.timer = 200;
        self.wall = 1;
        self.dir = 1;
        self.sink = 0.0;
        self.particles.clear();
        match state {
            State::Rocket => self.phase = 1,
            State::Fish => self.phase = 1,
            State::Hide => self.sink = 4.0,
            State::Coffee => self.timer = 160,
            State::Sneeze => self.timer = 30,
            State::Sign => self.sign_hour = 14,
            State::Beach => {
                self.phase = phase;
                self.water = if phase <= 1 {
                    1.0
                } else if phase == 2 {
                    0.5
                } else {
                    0.0
                };
                self.sand = if phase == 2 {
                    0.5
                } else if phase >= 3 {
                    1.0
                } else {
                    0.0
                };
                self.sink = if phase == 1 {
                    3.0
                } else if phase == 2 {
                    1.5
                } else {
                    0.0
                };
                self.castle = if phase == 3 { 2 } else { 3 };
            }
            State::Notice => {
                self.notice_icon = match phase {
                    0 => Notice::Water,
                    1 => Notice::Tomato,
                    2 => Notice::Bowl,
                    3 => Notice::Clock,
                    4 => Notice::Battery,
                    _ => Notice::Lixi,
                }
            }
            State::Snowman => {
                self.phase = 1;
                self.snowman = 3;
            }
            State::Drive => self.passenger = if phase > 0 { Some(3) } else { None },
            State::Eat => {
                self.timer = 140;
                self.eating = if phase > 0 {
                    Some((phase - 1) as u8)
                } else {
                    None
                };
            }
            _ => {}
        }
        self.render();
        let n = (self.w * self.h) as usize;
        // SAFETY: như trong render().
        let buf = unsafe { std::slice::from_raw_parts(self.bits, n) }.to_vec();
        (self.w, self.h, buf)
    }

    // ---------- Vẽ ----------

    pub fn render(&mut self) {
        let s = self.scale;
        let n = (self.w * self.h) as usize;
        // SAFETY: `bits` trỏ tới DIB w*h pixel do con vật này sở hữu.
        let buf = unsafe { std::slice::from_raw_parts_mut(self.bits, n) };
        buf.fill(0);
        let mut cv = Canvas::new(buf, self.w, self.h, s);
        cv.set_color(self.color);
        let wx = self.x as i32 - BODY_X * s;
        let wy = self.y as i32 - BODY_Y * s;

        // Hạt vẽ trước (nằm sau con vật). Toạ độ hạt là toạ độ màn hình.
        let unit = (s * 2 / 3).max(1);
        for p in &self.particles {
            let a = p.life as f32 / p.max as f32;
            let px = p.x as i32 - wx;
            let py = p.y as i32 - wy;
            match p.kind {
                PKind::Smoke | PKind::Steam => {
                    let grow = if p.kind == PKind::Smoke { 1.5 } else { 0.6 };
                    let size = s + ((1.0 - a) * s as f32 * grow) as i32;
                    cv.block(
                        px - size / 2,
                        py - size / 2,
                        size,
                        with_alpha(SMOKE, a * 0.8),
                    );
                }
                PKind::Dust => cv.block(px, py, unit, with_alpha(DUST, a)),
                PKind::Crumb => cv.block(px, py, unit, with_alpha(WHITE, a)),
                PKind::Spray => cv.block(px, py, unit, with_alpha(SWEAT, a)),
                PKind::Zzz => cv.pattern(&Z_SHAPE, px, py, unit, with_alpha(ZCOL, a)),
                PKind::Heart => cv.pattern(&HEART_SHAPE, px, py, unit, with_alpha(HEART, a)),
                PKind::Note => cv.pattern(&NOTE_SHAPE, px, py, unit, with_alpha(NOTE, a)),
                PKind::Sweat => cv.pattern(&SWEAT_SHAPE, px, py, unit, with_alpha(SWEAT, a)),
                PKind::Fish => cv.pattern(&FISH_SHAPE, px, py, unit, with_alpha(FISH, a)),
                PKind::Cloud => cv.pattern(&CLOUD_SHAPE, px, py, s, with_alpha(SMOKE, a)),
                PKind::Bubble => cv.pattern(&BUBBLE_SHAPE, px, py, unit, with_alpha(SEA_FOAM, a)),
                PKind::Rain => {
                    let c = with_alpha(RAIN, 0.85);
                    cv.block(px, py, unit, c);
                    cv.block(px, py + unit, unit, c);
                }
                PKind::Snow => cv.block(px, py, unit, with_alpha(SNOW, a.min(0.6) / 0.6)),
                PKind::Spark(c) => cv.block(px, py, unit, with_alpha(c, a)),
            }
        }

        let tick = self.tick;
        let blink = tick % 200 < 8;
        let look = {
            let dx = self.cursor.x as f32 - self.cx();
            if dx < -30.0 {
                -1
            } else if dx > 30.0 {
                1
            } else {
                0
            }
        };
        let open = |l: i32| if blink { Eyes::Closed } else { Eyes::Open(l) };
        let pant = if self.heavy && self.grounded() && self.state != State::Sleep {
            if (tick / 10) % 2 == 0 {
                Mouth::Open
            } else {
                Mouth::Line
            }
        } else {
            Mouth::None
        };
        let flip = self.dir < 0;
        let mut shake = 0;
        // (vẽ mũ ngủ?, lật ngang?, bẹp xuống?)
        let mut cap = (self.night || self.state == State::Sleep, false, 0);

        match self.state {
            State::Parachute => {
                parachute(&mut cv);
                front(&mut cv, &LEGS_A, false, open(0), Mouth::None);
            }
            State::Fall => front(&mut cv, &LEGS_B, false, Eyes::Open(self.dir), Mouth::None),
            State::Land => {
                front(&mut cv, &LEGS_A, true, Eyes::Closed, Mouth::None);
                cap.2 = 1;
            }
            State::Idle => {
                if self.is_sad() && pant == Mouth::None {
                    let eyes = if blink { Eyes::Closed } else { Eyes::Down };
                    front(&mut cv, &LEGS_A, false, eyes, Mouth::Line);
                } else {
                    front(&mut cv, &LEGS_A, false, open(look), pant);
                }
            }
            State::Drag => {
                let legs = if (tick / 4) % 2 == 1 {
                    &LEGS_B
                } else {
                    &LEGS_A
                };
                front(&mut cv, legs, false, Eyes::Closed, Mouth::Open);
            }
            State::Walk | State::Chase | State::Flee | State::Follow => {
                let div = if matches!(self.state, State::Walk | State::Follow) {
                    6
                } else {
                    3
                };
                side(&mut cv, ((tick / div) % 4) as usize, flip, !blink);
                cap.1 = flip;
            }
            State::Sweep => {
                side(&mut cv, ((tick / 10) % 4) as usize, flip, !blink);
                broom(&mut cv, flip, (tick / 10) % 2 == 0);
                cap.1 = flip;
            }
            State::Wave => {
                front(&mut cv, &LEGS_A, false, open(look), pant);
                arm(&mut cv, false, (tick / 10) % 2 == 0);
            }
            State::Sleep => {
                front(&mut cv, &LEGS_A, true, Eyes::Closed, Mouth::None);
                cap.2 = 1;
            }
            State::Dizzy => {
                front(&mut cv, &LEGS_A, false, Eyes::Cross, Mouth::Line);
                stars(&mut cv, tick);
            }
            State::Rocket => {
                if self.phase == 0 {
                    shake = if tick % 2 == 0 { 1 } else { -1 };
                }
                let flame = if self.phase == 0 {
                    1 + (tick / 3 % 2) as i32
                } else {
                    3 + (tick / 2 % 3) as i32
                };
                jetpack(&mut cv, flame);
                front(&mut cv, &LEGS_B, false, open(0), Mouth::None);
            }
            State::Climb => {
                cv.xf = if self.wall > 0 {
                    Xf::ClimbRight
                } else {
                    Xf::ClimbLeft
                };
                side(&mut cv, ((tick / 8) % 4) as usize, false, !blink);
            }
            State::Ceiling => {
                cv.xf = Xf::Ceiling;
                side(&mut cv, ((tick / 6) % 4) as usize, flip, !blink);
                cap.1 = flip;
            }
            State::Hide => {
                cv.oy += (self.sink * s as f32) as i32;
                cv.clip_y = (BODY_Y + BODY_H) * s;
                front(&mut cv, &LEGS_A, false, open(look), Mouth::None);
                cap.2 = 0;
            }
            State::Eat => {
                let chew = if self.phase == 1 || (tick / 8) % 2 == 0 {
                    Mouth::Open
                } else {
                    Mouth::Line
                };
                let eyes = if self.phase == 1 {
                    Eyes::Closed
                } else {
                    open(0)
                };
                front(&mut cv, &LEGS_A, false, eyes, chew);
                match self.eating {
                    Some(k) if self.phase == 0 => food(&mut cv, k, (self.timer + 29) / 30),
                    None if self.phase == 0 && self.timer > 100 => {
                        paper(&mut cv, 1 + (self.timer - 100) / 17)
                    }
                    _ => {}
                }
            }
            State::Dance => {
                let beat = (tick / 12) % 2 == 0;
                if beat {
                    cv.oy -= s;
                }
                let legs = if beat { &LEGS_B } else { &LEGS_A };
                front(&mut cv, legs, false, Eyes::Closed, Mouth::Open);
                arm(&mut cv, false, beat);
                arm(&mut cv, true, !beat);
            }
            State::Fish => {
                side(&mut cv, 0, flip, !blink);
                let bob = if self.phase == 1 {
                    ((tick / 3) % 2) as i32
                } else {
                    ((tick / 40) % 2) as i32 / 2
                };
                rod(&mut cv, flip, bob);
                cap.1 = flip;
            }
            State::Read => {
                let flipping = self.timer % 90 < 10;
                let eyes = if blink { Eyes::Closed } else { Eyes::Down };
                front(&mut cv, &LEGS_A, false, eyes, Mouth::None);
                book(&mut cv, flipping);
            }
            State::Coffee => {
                let sip = self.timer % 150 < 30;
                let eyes = if sip { Eyes::Closed } else { open(look) };
                front(&mut cv, &LEGS_A, false, eyes, Mouth::None);
                cup(&mut cv, sip);
            }
            State::Sneeze => {
                if self.timer < 25 {
                    shake = if tick % 2 == 0 { 1 } else { -1 };
                }
                side(&mut cv, 0, flip, false);
                cap.1 = flip;
            }
            State::Sign => {
                front(&mut cv, &LEGS_A, false, open(0), Mouth::Open);
                arm(&mut cv, false, true);
                arm(&mut cv, true, true);
                sign(&mut cv, self.sign_hour);
                cap.0 = false;
            }
            State::Beach => {
                let pose = BeachPose {
                    phase: self.phase,
                    wx_cells: wx.div_euclid(s),
                    tick,
                    water: self.water,
                    sand: self.sand,
                    castle: self.castle,
                    sink: self.sink,
                    floor_dy: ((self.area.bottom as f32 - self.feet()) / s as f32)
                        .round()
                        .max(0.0) as i32,
                    flip,
                    blink,
                    sip: self.timer % 150 < 30,
                };
                beach_scene(&mut cv, &pose);
                cap.0 = false;
            }
            State::Drive => {
                side_body(&mut cv, flip, !blink);
                cap.0 = false; // có mui, không đội mũ ngủ
                car(
                    &mut cv,
                    flip,
                    tick / 3,
                    CAR_COLORS[self.car_color % CAR_COLORS.len()],
                    self.passenger,
                );
                cap.1 = flip;
            }
            State::Ride => {
                cap.0 = false; // xe của bố/mẹ đã vẽ con ở ghế sau
            }
            State::PlayBall => {
                side(&mut cv, ((tick / 3) % 4) as usize, flip, !blink);
                if self.kick_cd > 30 {
                    arm(&mut cv, flip, true);
                }
                cap.1 = flip;
            }
            State::Snowman => {
                snowman(&mut cv, self.snowman);
                if self.phase == 0 {
                    side(&mut cv, 0, false, !blink);
                    swim_arm(&mut cv, false, if (tick / 12) % 2 == 0 { 0 } else { 2 });
                } else {
                    front(&mut cv, &LEGS_A, false, open(1), Mouth::Open);
                    arm(&mut cv, false, (tick / 10) % 2 == 0);
                }
            }
            State::Notice => {
                let icon = match self.notice_icon {
                    Notice::Water => &ICON_GLASS,
                    Notice::Tomato => &ICON_TOMATO,
                    Notice::Bowl => &ICON_BOWL,
                    Notice::Clock => &ICON_CLOCK,
                    Notice::Battery => &ICON_BATTERY,
                    Notice::Lixi => &ICON_LIXI,
                };
                notice_scene(&mut cv, icon, tick, blink);
                cap.0 = false;
            }
        }
        {
            use State::*;
            let hat_ok = !matches!(
                self.state,
                Parachute | Beach | Notice | Sign | Climb | Ceiling | Hide | Drive | Ride
            );
            if self.weather == Weather::Snow && hat_ok {
                beanie(&mut cv, cap.1, cap.2);
            } else if cap.0 && self.state != Parachute {
                nightcap(&mut cv, cap.1, cap.2);
            }
            if self.weather == Weather::Rain {
                if !matches!(
                    self.state,
                    Climb | Ceiling | Rocket | Hide | Beach | Parachute | Ride
                ) {
                    rain_cloud(&mut cv, tick);
                }
                if matches!(
                    self.state,
                    Idle | Walk
                        | Chase
                        | Flee
                        | Follow
                        | Read
                        | Coffee
                        | Wave
                        | Sweep
                        | Fish
                        | PlayBall
                        | Sleep
                        | Dizzy
                        | Land
                ) {
                    small_umbrella(&mut cv, cap.1);
                }
            }
        }

        unsafe {
            let pos = POINT {
                x: wx + shake,
                y: wy,
            };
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
                self.mem_dc,
                &src,
                0,
                &blend,
                ULW_ALPHA,
            );
        }

        // Bong bóng chat nằm trên mọi thứ đang vẽ trên đầu (biển, dù, ô...).
        let rows_above = match self.state {
            State::Sign | State::Notice => 13,
            State::Parachute => 17,
            State::Beach if self.phase >= 3 => 12,
            _ if self.weather == Weather::Rain => 16,
            State::Climb | State::Ceiling => 1,
            _ => 4,
        };
        let (cx, top) = (self.cx() as i32, self.y as i32 - rows_above * s);
        let (mon, visible) = (self.monitor, self.visible);
        if let Some(b) = &mut self.bubble {
            b.place(cx, top, &mon, visible);
        }
    }
}
