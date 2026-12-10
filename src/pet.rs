// Một con mèo: trạng thái, vật lý, hành vi và vẽ ra cửa sổ layered của riêng nó.

use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::DragAcceptFiles;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::bubble::Bubble;
use crate::prey::{Kind as PreyKind, PreyInfo};
use crate::stats::Stat;
use crate::draw::*;
use crate::sys::{self, plat_ok, Plat};

pub const PET_CLASS: &str = "DesktopCatWnd";

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Parachute,
    Fall,
    Land,
    Walk,
    Idle,
    Drag,
    /// Cuộn tròn ngủ.
    Sleep,
    Wave,
    Dizzy,
    Climb,
    Ceiling,
    /// Chạy theo con trỏ chuột / đuổi mèo khác.
    Chase,
    Flee,
    Follow,
    Hide,
    Eat,
    Dance,
    Fish,
    Sneeze,
    Sign,
    /// Giơ biển nhắc (nghỉ ngơi / Pomodoro / lịch nhắc / pin...).
    Notice,
    /// Vờn cuộn len.
    PlayBall,
    /// Liếm lông, rửa mặt.
    Groom,
    /// Rình con trỏ: cúi rạp, ngoáy mông rồi vồ.
    Stalk,
    /// Cào cột cào móng.
    Scratch,
    /// Chui vào hộp các-tông.
    Box,
    /// Khều cái cốc rơi khỏi mép cửa sổ.
    Knock,
    /// Nằm khoanh chân "ổ bánh mì", lim dim.
    Loaf,
    /// Nằm ngửa phơi bụng khi được vuốt ve nhiều.
    Belly,
    /// Cọ đầu vào con trỏ chuột.
    Rub,
    /// Xù lông giận vì bị chọc quá nhiều.
    Angry,
    /// Quay lưng dỗi.
    Sulk,
    /// Khoe chiến lợi phẩm vừa bắt được.
    Proud,
    /// Cụng mũi với mèo khác.
    Boop,
    /// Vật nhau đùa với mèo khác.
    Wrestle,
    /// Mèo mẹ liếm lông cho mèo con.
    Lick,
    /// Nằm chắn lên cửa sổ đang dùng, đòi chơi.
    Block,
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
    "Meo~",
    "Meo meo!",
    "Gãi cằm cho tớ đi~",
    "Bế tớ nhẹ thôi nha!",
    "Yêu sen nhất!",
    "Nya~",
    "Gọi tớ hả sen?",
];
const SAY_DIZZY: &[&str] = &["Meo... chóng mặt quá...", "Ối, hoa mắt!", "Nhẹ tay thôi sen ơi!"];
const SAY_EAT: &[&str] = &["Măm măm!", "Ngon quá meo!", "Còn nữa không sen?"];
const SAY_SLEEP: &[&str] = &["Oáp... ngủ chút đây~", "Đừng làm ồn nha...", "Zzz meo..."];
const SAY_MUSIC: &[&str] = &["Nhạc hay ghê meo!", "Nhún nhảy nào~", "Meo la la~"];
const SAY_HOT: &[&str] = &["Máy nóng quá meo!", "Nằm lên laptop ấm ghê...", "Phù, nặng ghê!"];
const SAY_FISH: &[&str] = &["Cá! Cá kìa!", "Bắt được cá rồi meo!"];
const SAY_GREET: &[&str] = &["Meo chào cậu!", "Đi chơi không?", "Ngửi mũi chào nè~"];
const SAY_IDLE: &[&str] = &[
    "Meo~ sen đang làm gì đó?",
    "Uống nước chưa sen?",
    "Sen làm việc chăm ghê!",
    "Chán quá, chơi với tớ đi!",
    "Tớ là boss ở đây nhé.",
];
const SAY_MORNING: &[&str] = &["Meo! Dậy đi sen, sáng rồi!", "Sáng rồi, cho tớ ăn sáng đi!"];
const SAY_NOON: &[&str] = &["Trưa rồi, cho tớ ăn pate đi!", "Đói bụng quá meo..."];
const SAY_EVENING: &[&str] = &["Tối rồi, nghỉ ngơi thôi sen~", "Hôm nay sen vất vả rồi!"];
const SAY_NIGHT: &[&str] = &["Khuya rồi, đi ngủ đi sen!", "Oáp... tớ buồn ngủ ghê."];
const SAY_HUNGRY: &[&str] = &[
    "Meooo! Đói quá...",
    "Bát cơm của tớ trống trơn rồi!",
    "Sen ơi, cá đâu?",
];
const SAY_SAD: &[&str] = &[
    "Meo... chơi với tớ đi",
    "Sen quên tớ rồi sao...",
    "Huhu meo...",
];
const SAY_BALL: &[&str] = &["Cuộn len!", "Vồ!!!", "Của tớ nhé!", "Meo meo meo!"];
const SAY_RAIN: &[&str] = &["Mưa rồi, ghét ướt lông lắm!", "Lộp độp... tớ không ra ngoài đâu."];
const SAY_SNOW: &[&str] = &[
    "Tuyết rơi kìa meo!",
    "Lạnh quá, may có mũ len!",
    "Chân tớ lạnh cóng rồi...",
];
const SAY_TET: &[&str] = &[
    "Chúc mừng năm mới meo!",
    "An khang thịnh vượng!",
    "Lì xì cho tớ hộp pate đi!",
];
const SAY_FEED: &[&str] = &["Ngon quá đi meo!", "Cảm ơn sen nha!", "No căng bụng rồi~"];
const SAY_PURR: &[&str] = &["Rừ rừ rừ~", "Gãi thêm chút nữa đi~", "Sướng quá meo..."];
const SAY_HUNT: &[&str] = &["Con chuột kìa!", "Đứng yên đó!", "Rình... rình..."];
const SAY_POUNCE: &[&str] = &["Vồ!!!", "Bắt được rồi!", "Meo!!"];
const SAY_SCRATCH: &[&str] = &["Mài móng chút~", "Xoẹt xoẹt!", "Móng sắc chưa nè!"];
const SAY_BOX: &[&str] = &["Vừa khít!", "Hộp này của tớ!", "Không ai thấy tớ đâu~"];
const SAY_KNOCK: &[&str] = &["Ối... rơi mất rồi.", "Không phải tớ đâu nha!", "Hì hì~"];
const SAY_GROOM: &[&str] = &["Rửa mặt cho đẹp~", "Liếm liếm...", "Lông phải mượt chứ!"];
const SAY_CATCH: &[&str] = &["Bắt được rồi nè sen!", "Tớ là thợ săn số một!", "Quà cho sen đó~"];
const SAY_MISS: &[&str] = &["Hụt mất rồi!", "Ơ, nó chạy đâu rồi?", "Lần này thôi, lần sau bắt được!"];
const SAY_FISHING: &[&str] = &["Cá ơi lại đây nào~", "Suỵt... đừng động đậy...", "Cá vàng ngon ghê..."];
const SAY_BELLY: &[&str] = &["Gãi bụng cho tớ đi~", "Rừ rừ... sướng quá...", "Tớ tin sen nên mới nằm ngửa đó!"];
const SAY_TRAP: &[&str] = &["Bụng là cái bẫy đó sen!", "Ha! Mắc bẫy rồi nhé!"];
const SAY_RUB: &[&str] = &["Cọ cọ~", "Thơm mùi sen ghê!", "Của tớ, của tớ~"];
const SAY_ANGRY: &[&str] = &["Khè!! Đừng chọc tớ nữa!", "Grừ... tớ giận rồi đó!", "Khè khè!!"];
const SAY_SULK: &[&str] = &["Hứ!", "Không thèm chơi với sen nữa!", "Hứ, tớ dỗi rồi..."];
const SAY_FORGIVE: &[&str] = &["Thôi được rồi, tha cho sen đó~", "Hết giận rồi, meo~", "Lần sau nhẹ tay nha sen!"];
const SAY_BOOP: &[&str] = &["Cụng mũi nè~", "Boop!", "Chào bạn mèo!"];
const SAY_WRESTLE: &[&str] = &["Vật nhau nào!", "Meo!! Tớ thắng!", "Đỡ này!"];
const SAY_LICK: &[&str] = &["Để mẹ chải lông cho con~", "Con phải sạch sẽ nha!"];
const SAY_BLOCK: &[&str] = &[
    "Sen làm việc nhiều rồi, chơi với tớ đi!",
    "Cửa sổ này giờ là của tớ~",
    "Nghỉ tay chút đi sen, bấm vào tớ nè!",
];
const SAY_PERCH: &[&str] = &["Sen đang làm gì đó? Cho tớ xem với~", "Ngồi đây trông sen làm việc nè!"];
const SAY_LOAF: &[&str] = &["Chỗ này ấm ghê~", "Lim dim...", "Ngồi trên cao mới là boss."];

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
    Parachute,
    Jump,
    Climb,
    JumpWindow,
    Hide,
    /// Thả con mồi (0 chuột, 1 bướm, 2 ruồi) cho mèo săn.
    Hunt(u8),
    Fish,
    Sneeze,
    Wave,
    Sleep,
    /// Cho ăn: 0 cá, 1 pate, 2 sữa, 3 hạt.
    Feed(u8),
    PlayBall,
    Groom,
    Scratch,
    Box,
    Knock,
    Loaf,
}

pub enum Event {
    SpawnBaby(u32),
    /// Thả con mồi loại (0 chuột, 1 bướm, 2 ruồi) gần (x, y).
    SpawnPrey(u8, f32, f32),
    /// Mèo đã bắt được con mồi có id này.
    Caught(u32),
    /// Đẩy cuộn len với vận tốc (vx, vy).
    KickBall(f32, f32),
}

#[derive(Clone, Copy)]
pub struct PetInfo {
    pub id: u32,
    pub parent: Option<u32>,
    pub cx: f32,
    pub feet: f32,
    pub grounded: bool,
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
    pub prey: &'a [PreyInfo],
    /// Cửa sổ đang dùng (foreground).
    pub fg: isize,
    /// Cho phép mèo nhảy lên cửa sổ đang dùng.
    pub perch: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum PKind {
    Dust,
    Zzz,
    Heart,
    Note,
    Sweat,
    Spray,
    Crumb,
    Fish,
    Cloud,
    Rain,
    /// Cái cốc bị hất rơi.
    Cup,
    /// Vết cào.
    Claw,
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
    /// (băm, x, y) khung hình đã đẩy lên lần trước.
    last_frame: Option<(u64, i32, i32)>,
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
    weather: Weather,
    tet: bool,
    hover: i32,
    kick_cd: i32,
    /// Còn buồn bao nhiêu khung hình (ví dụ khi mất mạng).
    pub sad_timer: i32,
    /// Đang được vuốt ve (rê chuột lên người).
    purring: bool,
    /// Vừa nhận lệnh từ menu: tạm không tự chọn nằm khoanh / ngủ / chui hộp.
    cmd_cd: i32,
    /// Con mồi đang săn.
    hunt: Option<u32>,
    /// Đang vồ (đang bay trên không).
    pouncing: bool,
    misses: i32,
    /// Vừa bắt được: loại con mồi (để khoe sau khi đáp đất).
    proud: Option<PreyKind>,
    /// Vuốt ve: độ "vuốt" gần đây và tổng quãng rê chuột.
    stroke: f32,
    stroke_total: f32,
    last_cursor: POINT,
    /// Số khung hình con trỏ đứng yên.
    still: i32,
    /// Các lần bấm gần đây (để biết bị chọc nhiều).
    clicks: Vec<u64>,
    trap_done: bool,
    /// Đang được mẹ liếm lông / nằm sướng: nhắm mắt, thả tim.
    bliss: i32,
    /// Phụ kiện đang đeo (0 = không).
    pub acc: u8,
    /// Con dẫn đầu (nhảy lên cửa sổ đang dùng).
    pub lead: bool,
    fg_cd: i32,
    block_cd: i32,
    /// Lún xuống dưới mép cửa sổ bao nhiêu px (nằm chắn thanh tiêu đề).
    perch_px: f32,
    /// Bạn chơi cùng (id) khi cụng mũi / vật nhau / liếm lông.
    pub partner: Option<u32>,
    /// Thống kê cần cộng (main lấy ra mỗi khung hình).
    pub stat_q: Vec<Stat>,
    /// Trạng thái trước khi bị bấm/kéo.
    drag_prev: State,
    drag_support: Support,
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
            let title = sys::wide("Desktop Cat");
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
                weather: Weather::Clear,
                tet: false,
                hover: 0,
                kick_cd: 0,
                sad_timer: 0,
                purring: false,
                cmd_cd: 0,
                last_frame: None,
                hunt: None,
                pouncing: false,
                misses: 0,
                proud: None,
                stroke: 0.0,
                stroke_total: 0.0,
                last_cursor: POINT { x: 0, y: 0 },
                still: 0,
                clicks: Vec::new(),
                trap_done: false,
                bliss: 0,
                acc: 0,
                lead: false,
                fg_cd: 600,
                block_cd: 60 * 60 * 5,
                perch_px: 0.0,
                partner: None,
                stat_q: Vec::new(),
                drag_prev: State::Idle,
                drag_support: Support::Floor,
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
                | Dizzy
                | Chase
                | Flee
                | Follow
                | Hide
                | Eat
                | Dance
                | Fish
                | Sign
                | Notice
                | PlayBall
                | Groom
                | Stalk
                | Scratch
                | Box
                | Knock
                | Loaf
                | Belly
                | Rub
                | Angry
                | Sulk
                | Proud
                | Boop
                | Wrestle
                | Lick
                | Block
        ) || (self.state == State::Sneeze && self.phase == 0)
    }

    /// Đang rảnh (có thể chào hỏi / bị đuổi).
    pub fn is_free(&self) -> bool {
        matches!(self.state, State::Idle | State::Walk | State::Loaf | State::Groom)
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
        self.color = color % COATS.len();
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
        if self.state == State::Sulk {
            self.chat_now(SAY_FORGIVE);
        }
        self.state = State::Eat;
        self.phase = 0;
        self.timer = 150;
        self.eating = Some(kind);
        self.stat_q.push(Stat::Feed);
        self.say(match kind {
            0 => "Cá! Cá! Meo meo!",
            1 => "Pate thơm quá đi~",
            2 => "Sữa mát lạnh meo!",
            _ => "Hạt giòn rụm!",
        });
    }

    fn start_play(&mut self) {
        self.state = State::PlayBall;
        self.phase = 0;
        self.timer = self.rand(600, 1000);
        self.kick_cd = 0;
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
                        self.y = r.top as f32 - bh + self.perch_px;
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
                && best.is_none_or(|(t, _)| top < t)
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
        if feet >= floor && best.is_none_or(|(t, _)| floor < t) {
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
        let drop = extra + (target_feet - self.feet()).max(0.0);
        let t = -vy0 / g + (2.0 * drop / g).sqrt();
        self.face(tx);
        self.state = State::Fall;
        self.vy = vy0;
        self.vx = (tx - self.cx()) / t;
    }

    fn start(&mut self, state: State, lo: i32, hi: i32) {
        self.state = state;
        self.phase = 0;
        self.timer = self.rand(lo, hi);
        if state == State::Walk {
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
        let cur = self.support.key();
        let mut cands: Vec<(f32, f32)> = Vec::new();
        for (i, p) in w.plats.iter().enumerate() {
            let r = p.rect;
            if p.hwnd as isize == cur || r.right - r.left < (bw * 1.5) as i32 {
                continue;
            }
            // Cao hơn chỗ đang đứng, hoặc (đang ở trên cửa sổ) thấp hơn để nhảy xuống.
            let rise = feet - r.top as f32;
            if rise.abs() < 20.0 * sf || (rise < 0.0 && cur == 0) {
                continue;
            }
            let (l, rr) = (r.left as f32 + bw / 2.0, r.right as f32 - bw / 2.0);
            // Thử vài chỗ dọc mép trên (chỗ gần nhất trước), bỏ chỗ bị cửa sổ khác che.
            let xs = [cx.clamp(l, rr), (l + rr) / 2.0, l, rr];
            if let Some(&tx) = xs.iter().find(|&&x| plat_ok(w.plats, i, x, &self.area)) {
                cands.push((tx, r.top as f32));
            }
        }
        if cands.is_empty() {
            return false;
        }
        // Ưu tiên cửa sổ gần.
        cands.sort_by(|a, b| {
            let da = (a.0 - cx).abs() + (a.1 - feet).abs();
            let db = (b.0 - cx).abs() + (b.1 - feet).abs();
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        let k = self.rand(0, cands.len().min(3) as i32) as usize;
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
    pub fn command(&mut self, a: Action, plats: &[Plat], pets: &[PetInfo]) -> Option<Event> {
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
            prey: &[],
            fg: 0,
            perch: false,
        };
        self.cmd_cd = 900;
        self.hover = -120;
        self.purring = false;
        match a {
            Action::Parachute => self.respawn_top(),
            Action::Jump => self.jump(),
            Action::Climb if on_ground && self.support == Support::Floor => self.run_to_wall(),
            Action::Climb => {
                // Đang trên cửa sổ / đang bay: nhảy xuống đất trước rồi chạy ra tường.
                self.want_climb = true;
                if on_ground {
                    let d = self.dir as f32;
                    let sf = self.sf();
                    self.fall_off(d * 1.5 * sf, -3.0 * sf);
                }
            }
            Action::JumpWindow if on_ground => {
                if !self.try_jump_window(&w) {
                    self.say("Không thấy cửa sổ nào nhảy lên được... (cửa sổ phóng to hết màn hình thì tớ không đứng được)");
                }
            }
            Action::Hide if on_ground && self.support == Support::Floor && self.taskbar_below() => {
                self.start(State::Hide, 300, 500)
            }
            Action::Hide if !self.taskbar_below() => self.say("Không có taskbar ở dưới để trốn rồi~"),
            Action::Hunt(k) if on_ground => {
                self.start_hunt(None);
                self.chat_now(SAY_HUNT);
                return Some(Event::SpawnPrey(k, self.cx(), self.feet()));
            }
            Action::Hunt(k) => return Some(Event::SpawnPrey(k, self.cx(), self.feet())),
            Action::Fish if on_ground => self.start_fish(),
            Action::Sneeze if on_ground => self.start(State::Sneeze, 45, 46),
            Action::Wave if on_ground => self.start(State::Wave, 120, 200),
            Action::Sleep if on_ground => self.start(State::Sleep, 600, 1200),
            Action::Feed(k) if on_ground => self.start_feed(k),
            Action::PlayBall if on_ground => self.start_play(),
            Action::Groom if on_ground => self.start_groom(),
            Action::Scratch if on_ground => self.start_scratch(),
            Action::Box if on_ground => self.start_box(),
            Action::Knock if on_ground => self.start_knock(),
            Action::Loaf if on_ground => self.start_loaf(),
            _ => {}
        }
        None
    }

    fn start_fish(&mut self) {
        self.start(State::Fish, 120, 300);
        self.timer2 = self.rand(1200, 2400);
        self.misses = 0;
        self.chat_auto(SAY_FISHING);
    }

    /// Đi săn: `id` = con mồi cụ thể, None = con gần nhất.
    fn start_hunt(&mut self, id: Option<u32>) {
        self.start(State::Chase, 900, 1400);
        self.target = None;
        self.hunt = id;
        self.misses = 0;
        self.pouncing = false;
    }

    fn start_angry(&mut self) {
        self.state = State::Angry;
        self.timer = 110;
        self.phase = 0;
        self.cheer(-8.0);
        self.clicks.clear();
        let t = self.pick(SAY_ANGRY);
        self.say(t);
    }

    fn start_belly(&mut self) {
        self.state = State::Belly;
        self.timer = self.rand(300, 480);
        self.trap_done = false;
        self.stroke_total = 0.0;
        self.chat_now(SAY_BELLY);
        self.spawn_heart();
    }

    fn start_block(&mut self) {
        self.state = State::Block;
        self.timer = self.rand(420, 700);
        self.block_cd = 60 * 60 * self.rand(8, 15);
        let t = self.pick(SAY_BLOCK);
        self.say(t);
    }

    /// Có thể bắt đầu chơi với mèo khác không.
    pub fn social_ready(&self) -> bool {
        self.social_cd == 0 && self.is_free() && self.cmd_cd == 0
    }

    /// Cụng mũi với bạn `id` đứng ở `other_cx`.
    pub fn start_boop(&mut self, id: u32, other_cx: f32) {
        self.face(other_cx);
        self.state = State::Boop;
        self.phase = 0;
        self.timer = 220;
        self.partner = Some(id);
        self.social_cd = 1800;
        if self.rand(0, 2) == 0 {
            self.chat_auto(SAY_BOOP);
        }
    }

    pub fn start_wrestle(&mut self, id: u32, other_cx: f32) {
        self.face(other_cx);
        self.state = State::Wrestle;
        self.phase = 0;
        self.timer = self.rand(220, 320);
        self.partner = Some(id);
        self.social_cd = 2000;
        if self.rand(0, 2) == 0 {
            self.chat_auto(SAY_WRESTLE);
        }
    }

    /// Mèo mẹ đi tới liếm lông cho con `id`.
    pub fn start_lick(&mut self, id: u32, other_cx: f32) {
        self.face(other_cx);
        self.state = State::Lick;
        self.phase = 0;
        self.timer = 360;
        self.partner = Some(id);
        self.social_cd = 2400;
        self.chat_auto(SAY_LICK);
    }

    /// Được liếm lông / nằm sướng một lúc.
    pub fn start_bliss(&mut self, frames: i32) {
        self.state = State::Loaf;
        self.timer = frames;
        self.bliss = frames;
        self.social_cd = 2400;
    }

    /// Ngủ cùng nhau.
    pub fn start_nap(&mut self, frames: i32) {
        self.state = State::Sleep;
        self.timer = frames;
        self.social_cd = 3000;
    }

    /// Ăn mừng to: pháo hoa + tim (xong nhiệm vụ, lên cấp).
    pub fn party(&mut self) {
        for _ in 0..3 {
            self.firework();
        }
        self.spawn_heart();
        if self.grounded() && matches!(self.state, State::Idle | State::Walk | State::Loaf | State::Groom) {
            self.jump();
        }
    }

    /// Chạy nhanh ra bức tường gần nhất để leo.
    fn run_to_wall(&mut self) {
        let mid = (self.area.left + self.area.right) as f32 / 2.0;
        self.start(State::Walk, 3000, 3001);
        self.dir = if self.cx() > mid { 1 } else { -1 };
        self.want_climb = true;
    }

    fn start_groom(&mut self) {
        self.start(State::Groom, 300, 600);
        if self.rand(0, 2) == 0 {
            self.chat_now(SAY_GROOM);
        }
    }

    fn start_scratch(&mut self) {
        self.start(State::Scratch, 200, 360);
        self.dir = 1;
        self.chat_now(SAY_SCRATCH);
    }

    fn start_box(&mut self) {
        self.start(State::Box, 600, 1200);
        self.phase = 0;
        self.chat_now(SAY_BOX);
    }

    /// Hất cốc: chỉ làm được khi đang ngồi trên mép cửa sổ (cốc rơi xuống dưới).
    fn start_knock(&mut self) {
        self.start(State::Knock, 150, 151);
        self.dir = if self.rand(0, 2) == 0 { -1 } else { 1 };
        // Trên cửa sổ: đi ra mép trước (phase 2), tới nơi mới khều cốc.
        self.phase = if self.support != Support::Floor { 2 } else { 0 };
    }

    fn start_loaf(&mut self) {
        self.start(State::Loaf, 300, 700);
        if self.rand(0, 2) == 0 {
            self.chat_auto(SAY_LOAF);
        }
    }

    fn start_notice(&mut self, kind: Notice, text: &str) {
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

        let on_window = !on_floor;
        let lazy_ok = self.cmd_cd == 0;
        #[derive(Clone, Copy)]
        enum A {
            Walk,
            Idle,
            Jump,
            Sleep,
            Wave,
            Parachute,
            Hunt,
            Hide,
            Fish,
            Sneeze,
            ChasePet,
            Baby,
            JumpWindow,
            PlayBall,
            Groom,
            Scratch,
            Box,
            Knock,
            Loaf,
        }
        let table = [
            (28, A::Walk),
            (12, A::Idle),
            (4, A::Jump),
            (
                if !lazy_ok {
                    0
                } else if w.night {
                    25
                } else {
                    6
                },
                A::Sleep,
            ),
            (3, A::Wave),
            (2, A::Parachute),
            (if w.prey.is_empty() { 0 } else { 30 }, A::Hunt),
            (
                if on_floor && self.taskbar_below() {
                    3
                } else {
                    0
                },
                A::Hide,
            ),
            (if on_floor && !baby { 3 } else { 0 }, A::Fish),
            (2, A::Sneeze),
            (if !baby && !others.is_empty() { 4 } else { 0 }, A::ChasePet),
            (
                if !baby && !has_baby && w.pets.len() < 10 {
                    1
                } else {
                    0
                },
                A::Baby,
            ),
            (if on_window { 2 } else { 8 }, A::JumpWindow),
            (if w.ball.is_some() { 30 } else { 0 }, A::PlayBall),
            (6, A::Groom),
            (if on_floor { 4 } else { 0 }, A::Scratch),
            (if on_floor && lazy_ok { 3 } else { 0 }, A::Box),
            (if on_window && !baby { 6 } else { 0 }, A::Knock),
            (
                match (lazy_ok, on_window) {
                    (false, _) => 0,
                    (true, true) => 7,
                    (true, false) => 2,
                },
                A::Loaf,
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
            A::Sleep => {
                let (lo, hi) = if w.night { (1200, 3000) } else { (500, 1100) };
                self.start(State::Sleep, lo, hi);
                self.chat_auto(SAY_SLEEP);
            }
            A::Wave => self.start(State::Wave, 90, 160),
            A::Parachute => self.respawn_top(),
            A::Hunt => {
                self.start_hunt(None);
                if self.rand(0, 2) == 0 {
                    self.chat_auto(SAY_HUNT);
                }
            }
            A::Hide => self.start(State::Hide, 300, 500),
            A::Fish => self.start_fish(),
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
            A::PlayBall => self.start_play(),
            A::Groom => self.start_groom(),
            A::Scratch => self.start_scratch(),
            A::Box => self.start_box(),
            A::Knock => self.start_knock(),
            A::Loaf => self.start_loaf(),
        }
        None
    }

    // ---------- Cập nhật mỗi khung hình (~60 fps) ----------

    pub fn update(&mut self, w: &World) -> Option<Event> {
        self.tick += 1;
        self.cursor = w.cursor;
        self.chat = w.chat;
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
        if self.cmd_cd > 0 {
            self.cmd_cd -= 1;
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
        let sf = self.sf();
        if self.fg_cd > 0 {
            self.fg_cd -= 1;
        }
        if self.block_cd > 0 {
            self.block_cd -= 1;
        }
        // Lún xuống chắn thanh tiêu đề khi nằm vạ (Block), từ từ trồi lên lại.
        let want = if self.state == State::Block { 7.0 * self.scale as f32 } else { 0.0 };
        self.perch_px += (want - self.perch_px).clamp(-0.6 * sf, 0.6 * sf);
        if self.perch_px.abs() < 0.3 && want == 0.0 {
            self.perch_px = 0.0;
        }
        // Rê chuột lên mèo = vuốt ve: kêu rừ rừ, thả tim; ~1 giây thì nói chỉ số no/vui.
        // Vuốt qua lại nhiều -> nằm ngửa phơi bụng; con trỏ đứng yên cạnh đầu -> mèo cọ đầu vào.
        let (bw, bh) = self.box_px();
        let c = w.cursor;
        let moved = (c.x - self.last_cursor.x).abs() + (c.y - self.last_cursor.y).abs();
        self.last_cursor = c;
        self.still = if moved == 0 { self.still + 1 } else { 0 };
        let over = (c.x as f32) >= self.x
            && (c.x as f32) <= self.x + bw
            && (c.y as f32) >= self.y
            && (c.y as f32) <= self.y + bh;
        if over && !self.dragging && self.grounded() {
            self.hover += 1;
            self.stroke = self.stroke * 0.95 + moved.min(60) as f32;
            self.stroke_total += moved.min(60) as f32;
            if self.hover == 50 && self.state != State::Sulk {
                let t = format!("{} {}", self.pick(SAY_PURR), self.status_text());
                self.say(&t);
            }
            if self.hover > 50 && self.hover % 45 == 0 && self.state != State::Sulk {
                self.spawn_heart();
                self.cheer(0.5);
            }
            if self.hover > 0 && self.hover % 60 == 0 {
                self.stat_q.push(Stat::Pet);
            }
            match self.state {
                State::Idle | State::Loaf | State::Groom | State::Rub
                    if self.stroke_total > 900.0 * sf && self.stroke > 25.0 =>
                {
                    self.start_belly();
                }
                State::Belly if self.hover > 220 && !self.trap_done => {
                    self.trap_done = true;
                    if self.rand(0, 3) == 0 {
                        // Bụng là cái bẫy!
                        self.state = State::Angry;
                        self.timer = 70;
                        self.phase = 1;
                        self.chat_now(SAY_TRAP);
                    }
                }
                State::Sulk if self.hover > 150 => {
                    self.start(State::Idle, 60, 120);
                    self.chat_now(SAY_FORGIVE);
                    self.spawn_heart();
                    self.cheer(5.0);
                }
                _ => {}
            }
        } else {
            self.hover = 0;
            self.stroke *= 0.9;
            self.stroke_total *= 0.997;
            // Con trỏ đứng yên sát đầu mèo: mèo cọ đầu vào.
            let near_head = (c.x as f32 - self.cx()).abs() < 45.0 * sf
                && (c.y as f32) > self.y - 50.0 * sf
                && (c.y as f32) < self.y + bh * 0.5;
            if self.state == State::Idle && near_head && self.still > 50 && !self.dragging && self.cmd_cd == 0 {
                self.face(c.x as f32);
                self.state = State::Rub;
                self.timer = self.rand(200, 320);
                if self.rand(0, 2) == 0 {
                    self.chat_now(SAY_RUB);
                }
            }
            if self.state == State::Rub && !near_head {
                self.start(State::Idle, 30, 90);
                self.cmd_cd = 600;
            }
        }
        self.purring = self.hover > 30 || self.bliss > 0;
        if self.bliss > 0 {
            self.bliss -= 1;
            if self.bliss % 50 == 0 {
                self.spawn_heart();
            }
        }
        if self.say_timer > 0 {
            self.say_timer -= 1;
            if self.say_timer == 0 {
                self.bubble = None;
            }
        }
        if self.pending.is_some()
            && self.grounded()
            && !matches!(
                self.state,
                State::Hide | State::Eat | State::Notice | State::Angry | State::Boop | State::Wrestle | State::Lick | State::Stalk
            )
        {
            if let Some((kind, text)) = self.pending.take() {
                self.start_notice(kind, &text);
            }
        }
        let (bw, bh) = self.box_px();
        let (area, mon) = sys::monitor_at((self.x + bw / 2.0) as i32, (self.y + bh / 2.0) as i32);
        self.area = area;
        self.monitor = mon;

        if self.tick.is_multiple_of(120) {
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

        let mut ev = None;

        if self.grounded() {
            self.follow_support(w);
        }
        if self.grounded() {
            self.global_triggers(w);
            self.perch_check(w);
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
                if self.try_land(w, prev) {
                    self.land();
                }
            }
            State::Fall => {
                let prev = self.feet();
                self.vy += GRAVITY * sf;
                self.y += self.vy;
                self.x += self.vx;
                if self.pouncing {
                    if let Some(e) = self.check_catch(w) {
                        ev = Some(e);
                    }
                }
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
                    if hard && !self.pouncing && self.proud.is_none() {
                        self.state = State::Dizzy;
                        self.timer = 160;
                        self.chat_now(SAY_DIZZY);
                    } else {
                        self.land();
                        self.after_pounce(w);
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
                let sp = if self.want_climb {
                    3.0
                } else if self.heavy || self.hunger > 80.0 || self.is_sad() {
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
            State::Idle | State::Wave | State::Dizzy | State::Sign | State::Groom => {
                ev = self.tick_timer(w);
            }
            State::Belly => {
                if self.tick.is_multiple_of(40) && self.hover > 0 {
                    self.spawn_heart();
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 40, 90);
                }
            }
            State::Rub => {
                if self.tick.is_multiple_of(35) {
                    self.spawn_heart();
                    self.cheer(0.3);
                }
                if self.tick.is_multiple_of(60) {
                    self.stat_q.push(Stat::Pet);
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 60, 120);
                    self.cmd_cd = 600;
                }
            }
            State::Angry => {
                self.timer -= 1;
                if self.timer <= 0 {
                    if self.phase == 1 {
                        // Chỉ "bẫy" đùa: quay lại bình thường.
                        self.start(State::Idle, 40, 80);
                    } else {
                        self.start(State::Sulk, 600, 1000);
                        self.chat_now(SAY_SULK);
                    }
                }
            }
            State::Sulk => {
                self.timer -= 1;
                if self.tick.is_multiple_of(400) && self.rand(0, 2) == 0 {
                    self.chat_now(SAY_SULK);
                }
                if self.timer <= 0 {
                    self.start(State::Idle, 60, 120);
                    self.chat_now(SAY_FORGIVE);
                }
            }
            State::Proud => {
                if self.tick.is_multiple_of(50) {
                    self.spawn_heart();
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Boop | State::Wrestle | State::Lick => self.update_social(w),
            State::Block => {
                self.timer -= 1;
                if self.tick.is_multiple_of(70) {
                    self.spawn_heart();
                }
                if self.timer <= 0 || self.support == Support::Floor {
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Loaf => {
                if self.tick.is_multiple_of(90) && self.rand(0, 3) == 0 {
                    let (zx, zy) = self.body_px(11.0, 1.0, false);
                    self.spawn(PKind::Zzz, zx, zy, 0.0, -0.4 * sf, 90);
                }
                ev = self.tick_timer(w);
            }
            State::Scratch => {
                if self.tick.is_multiple_of(6) {
                    let rr = self.randf(-2.0, 6.0);
                    let (cx, cy) = self.body_px(14.5, rr, self.dir < 0);
                    let vx = -self.dir as f32 * self.randf(0.2, 0.8) * sf;
                    self.spawn(PKind::Dust, cx, cy, vx, 0.3 * sf, 20);
                }
                if self.tick.is_multiple_of(20) {
                    let rr = self.randf(0.0, 4.0);
                    let (cx, cy) = self.body_px(14.0, rr, self.dir < 0);
                    self.spawn(PKind::Claw, cx, cy, 0.0, 0.0, 50);
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.cheer(5.0);
                    self.start(State::Idle, 40, 80);
                }
            }
            State::Box => {
                // Thỉnh thoảng thụt hẳn xuống rồi ló lên nhìn quanh.
                self.timer -= 1;
                if self.tick.is_multiple_of(240) {
                    self.phase = (self.phase + 1) % 3;
                }
                let near = (self.cursor.x as f32 - self.cx()).abs() < 40.0 * sf
                    && (self.cursor.y as f32 - self.feet()).abs() < 60.0 * sf;
                if near && self.phase == 1 {
                    self.phase = 0;
                }
                if self.timer <= 0 {
                    self.jump();
                }
            }
            State::Knock if self.phase == 2 => {
                if let Some(side) = self.walk_step(1.0 * sf) {
                    // Tới mép: lùi lại chừa chỗ cho cái cốc.
                    self.dir = side;
                    self.x -= side as f32 * 5.0 * self.scale as f32;
                    self.phase = 0;
                    self.timer = 150;
                }
            }
            State::Knock => {
                self.timer -= 1;
                let on_window = self.support != Support::Floor;
                if self.phase == 0 && self.timer == 40 {
                    self.phase = 1;
                    if on_window {
                        // Cốc rơi khỏi mép cửa sổ.
                        let (cx, cy) = self.body_px(16.5, 7.0, self.dir < 0);
                        let vx = self.dir as f32 * 1.6 * sf;
                        self.spawn(PKind::Cup, cx, cy, vx, -2.0 * sf, 140);
                    }
                    self.chat_now(SAY_KNOCK);
                }
                if self.timer <= 0 {
                    self.start(State::Idle, 60, 120);
                }
            }
            State::Stalk => {
                // Cúi rạp rình con mồi, ngoáy mông rồi vồ.
                let prey = self.hunt.and_then(|id| w.prey.iter().find(|p| p.id == id)).copied();
                match prey {
                    None => self.start(State::Idle, 40, 80),
                    Some(p) => {
                        self.face(p.cx);
                        self.timer -= 1;
                        if self.timer <= 0 {
                            let feet = self.feet();
                            let s = self.scale as f32;
                            // Bay: nhảy sao cho thân chạm con mồi; chuột: vồ xuống ngay chỗ nó.
                            let target = if p.ground { feet } else { (p.cy + 5.0 * s).clamp(feet - 220.0 * sf, feet) };
                            let lead = if p.ground { self.dir as f32 * 12.0 * sf } else { 0.0 };
                            let tx = (p.cx + lead).clamp(self.cx() - 240.0 * sf, self.cx() + 240.0 * sf);
                            self.jump_to(tx, target);
                            self.pouncing = true;
                            self.chat_now(SAY_POUNCE);
                        }
                    }
                }
            }
            State::Dance => {
                if self.tick.is_multiple_of(30) {
                    let side = if self.rand(0, 2) == 0 { -1.0 } else { 15.0 };
                    let (nx, ny) = self.body_px(side, 0.0, false);
                    self.spawn(PKind::Note, nx, ny, 0.0, -0.6 * sf, 80);
                }
            }
            State::Sleep => {
                if self.tick.is_multiple_of(50) {
                    let (zx, zy) = self.body_px(11.0, 2.0, false);
                    self.spawn(PKind::Zzz, zx, zy, 0.0, -0.45 * sf, 110);
                }
                self.timer -= 1;
                if self.timer <= 0 {
                    self.start(State::Idle, 40, 41);
                }
            }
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
                    if self.tick.is_multiple_of(8) {
                        let (mx, my) = self.body_px(7.0, 6.0, false);
                        let vx = self.randf(-1.0, 1.0) * sf;
                        self.spawn(PKind::Crumb, mx, my, vx, -sf, 30);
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
                        Some(4) => {
                            self.hunger = (self.hunger - 20.0).max(0.0);
                            self.cheer(6.0);
                        }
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
                // Ngồi cạnh bể cá: rình (0) -> khều (1) -> cá bay lên (2).
                self.timer -= 1;
                self.timer2 -= 1;
                if self.phase == 1 && self.timer % 6 == 0 {
                    let (bx, by) = self.body_px(17.0, 4.0, self.dir < 0);
                    for _ in 0..3 {
                        let vx = self.randf(-1.2, 1.2) * sf;
                        let vy = -self.randf(1.0, 2.6) * sf;
                        self.spawn(PKind::Spray, bx, by, vx, vy, 30);
                    }
                }
                if self.timer <= 0 {
                    match self.phase {
                        0 => {
                            self.phase = 1;
                            self.timer = 30;
                        }
                        1 => {
                            let chance = 30 + self.misses * 20;
                            if self.rand(0, 100) < chance {
                                // Bắt được: cá vọt lên rồi rơi vào miệng mèo.
                                self.phase = 2;
                                self.timer = 45;
                                let (fx, fy) = self.body_px(18.0, 5.0, self.dir < 0);
                                let vx = -self.dir as f32 * 1.6 * sf;
                                self.spawn(PKind::Fish, fx, fy, vx, -4.5 * sf, 45);
                                self.chat_now(SAY_FISH);
                            } else {
                                self.misses += 1;
                                self.phase = 0;
                                self.timer = self.rand(90, 220);
                                if self.rand(0, 2) == 0 {
                                    self.chat_now(SAY_MISS);
                                }
                            }
                        }
                        _ => {
                            self.stat_q.push(Stat::Fish);
                            self.cheer(8.0);
                            self.state = State::Eat;
                            self.phase = 0;
                            self.timer = 110;
                            self.eating = Some(4);
                        }
                    }
                }
                if self.timer2 <= 0 && self.phase == 0 {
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
            State::PlayBall => ev = self.update_play(w),
            State::Notice => {
                self.timer -= 1;
                if self.tick.is_multiple_of(60) {
                    self.spawn_heart();
                }
                if self.notice_icon == Notice::Lixi && self.tick.is_multiple_of(25) {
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
        if self.want_climb && self.support == Support::Floor {
            self.run_to_wall();
        }
    }

    /// Những thứ có thể "ngắt ngang" khi đang đứng: nhạc, biển báo giờ, mồ hôi, con theo mẹ.
    fn global_triggers(&mut self, w: &World) {
        let sf = self.sf();
        use State::*;
        if w.music && matches!(self.state, Idle | Walk | Groom | Loaf | Wave) {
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
                Idle | Walk | Groom | Loaf | Fish | Dance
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
        if w.heavy && self.tick.is_multiple_of(45) && self.state != Sleep && self.state != Hide {
            let (sx, sy) = self.body_px(11.5, 0.0, false);
            self.spawn(PKind::Sweat, sx, sy, 0.4 * sf, -0.8 * sf, 40);
        }
        if let Some(pid) = self.parent {
            if matches!(self.state, Idle | Walk | Groom) {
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
            self.stat_q.push(Stat::Kick);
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
        if !self.visible || self.state == State::Box {
            return;
        }
        let sf = self.sf();
        let s = self.scale as f32;
        let left = self.x - (BODY_X as f32) * s;
        let width = (GW as f32) * s;
        let top = self.y - (BODY_Y as f32 - 5.0) * s;
        match self.weather {
            Weather::Rain if self.tick.is_multiple_of(3) => {
                let x = self.cx() + self.randf(-6.0, 6.0) * s;
                self.spawn(PKind::Rain, x, top, 0.0, 4.5 * sf, 40);
            }
            Weather::Snow if self.tick.is_multiple_of(7) => {
                let x = left + self.randf(0.0, width);
                self.spawn(PKind::Snow, x, top - 4.0 * s, 0.0, 0.7 * sf, 160);
            }
            _ => {}
        }
        if self.is_sad() && self.state == State::Idle && self.tick.is_multiple_of(90) {
            let (tx, ty) = self.body_px(4.0, 4.0, false);
            self.spawn(PKind::Sweat, tx, ty, 0.0, 0.5 * sf, 35);
        }
    }

    fn update_chase(&mut self, w: &World) -> Option<Event> {
        let sf = self.sf();
        if let Some(id) = self.target {
            // Đuổi mèo khác.
            let Some(tx) = w.pets.iter().find(|p| p.id == id).map(|p| p.cx) else {
                self.start(State::Idle, 60, 120);
                return None;
            };
            self.face(tx);
            if (tx - self.cx()).abs() > 6.0 {
                let sp = if self.parent.is_some() { 1.8 } else { 2.4 } * sf;
                self.walk_step(sp);
            }
            self.timer -= 1;
            if self.timer <= 0 {
                self.target = None;
                return self.pick_next(w);
            }
            return None;
        }
        // Săn mồi: con đang săn, hoặc con gần nhất.
        let cx = self.cx();
        let prey = self
            .hunt
            .and_then(|id| w.prey.iter().find(|p| p.id == id))
            .or_else(|| {
                w.prey.iter().min_by(|a, b| {
                    (a.cx - cx).abs().partial_cmp(&(b.cx - cx).abs()).unwrap_or(std::cmp::Ordering::Equal)
                })
            })
            .copied();
        self.timer -= 1;
        let Some(p) = prey else {
            // Chưa thấy mồi (vừa thả, sắp chui ra): đứng ngó; lâu quá thì thôi.
            self.hunt = None;
            self.timer -= 3;
            if self.timer <= 0 {
                self.start(State::Idle, 60, 120);
            }
            return None;
        };
        self.hunt = Some(p.id);
        self.face(p.cx);
        let dx = p.cx - cx;
        let feet = self.feet();
        let reach_y = p.cy > feet - 230.0 * sf && p.cy < feet + 10.0;
        let on_floor_prey = !p.ground || self.support == Support::Floor;
        if dx.abs() < 110.0 * sf && reach_y && on_floor_prey {
            // Đủ gần: cúi rạp rình rồi vồ.
            self.state = State::Stalk;
            self.timer = self.rand(40, 90);
            return None;
        }
        if p.ground && self.support != Support::Floor {
            // Chuột chạy dưới đất mà mình đang trên cửa sổ: nhảy xuống.
            let d = if dx > 0.0 { 1.0 } else { -1.0 };
            self.fall_off(d * 2.0 * sf, -3.0 * sf);
            return None;
        }
        let sp = if self.parent.is_some() { 1.9 } else { 2.5 } * sf;
        self.walk_step(sp);
        if self.timer <= 0 {
            self.hunt = None;
            self.chat_now(SAY_MISS);
            self.start(State::Idle, 60, 120);
        }
        None
    }

    /// Đang vồ: chạm con mồi thì bắt được.
    fn check_catch(&mut self, w: &World) -> Option<Event> {
        let id = self.hunt?;
        let p = w.prey.iter().find(|p| p.id == id)?;
        let s = self.scale as f32;
        let (bw, bh) = self.box_px();
        let hit = (p.cx - self.cx()).abs() < bw * (0.55 + 0.15 * self.misses as f32) && p.cy > self.y - 3.0 * s && p.cy < self.y + bh + 2.0 * s;
        if !hit {
            return None;
        }
        self.pouncing = false;
        self.hunt = None;
        self.proud = Some(p.kind);
        self.stat_q.push(if p.kind == PreyKind::Mouse { Stat::Mouse } else { Stat::Bug });
        self.cheer(10.0);
        self.spawn_heart();
        Some(Event::Caught(p.id))
    }

    /// Vừa đáp đất sau cú vồ: khoe chiến lợi phẩm hoặc thử lại.
    fn after_pounce(&mut self, w: &World) {
        if let Some(kind) = self.proud.take() {
            self.state = State::Proud;
            self.timer = 260;
            self.phase = if kind == PreyKind::Mouse { 1 } else { 0 };
            self.chat_now(SAY_CATCH);
            return;
        }
        if !self.pouncing {
            return;
        }
        self.pouncing = false;
        self.misses += 1;
        let alive = self.hunt.is_some_and(|id| w.prey.iter().any(|p| p.id == id));
        if alive && self.misses < 4 {
            self.state = State::Chase;
            self.timer = 600;
            if self.rand(0, 2) == 0 {
                self.chat_now(SAY_MISS);
            }
        } else {
            self.hunt = None;
            if alive {
                self.say("Mệt quá... tha cho nó lần này!");
            }
        }
    }

    /// Chơi với bạn: đi tới gần rồi cụng mũi / vật nhau / liếm lông.
    fn update_social(&mut self, w: &World) {
        let sf = self.sf();
        let s = self.scale as f32;
        let Some(o) = self.partner.and_then(|id| w.pets.iter().find(|p| p.id == id)).copied() else {
            self.start(State::Idle, 60, 120);
            return;
        };
        self.face(o.cx);
        let dx = o.cx - self.cx();
        let touch = match self.state {
            State::Boop => 12.0 * s,
            State::Lick => 13.0 * s,
            _ => 10.0 * s,
        };
        if self.phase == 0 {
            // Đi lại gần.
            if dx.abs() > touch {
                self.walk_step(1.4 * sf);
            } else {
                self.phase = 1;
                if self.state == State::Boop {
                    let (hx, hy) = (self.cx() + dx / 2.0, self.y);
                    self.spawn(PKind::Heart, hx, hy, 0.0, -0.8 * sf, 70);
                }
            }
        } else if self.state == State::Wrestle {
            // Lao vào rồi lùi lại, bụi bay.
            let lunge = ((self.timer / 25) % 2 == 0) as i32 as f32 * 2.0 - 1.0;
            if (dx.abs() > touch * 0.7 || lunge < 0.0) && dx.abs() < touch * 2.0 {
                self.walk_step(lunge * 1.6 * sf);
            }
            if self.tick.is_multiple_of(10) {
                let (px, py) = (self.cx() + dx / 2.0, self.feet() - 2.0 * s);
                let vx = self.randf(-1.5, 1.5) * sf;
                self.spawn(PKind::Dust, px, py, vx, -sf, 25);
            }
        } else if self.tick.is_multiple_of(45) {
            let (hx, hy) = (self.cx() + dx / 2.0, self.y);
            self.spawn(PKind::Heart, hx, hy, 0.0, -0.8 * sf, 70);
        }
        self.timer -= 1;
        if self.timer <= 0 || (self.phase == 0 && dx.abs() > 400.0 * sf) {
            self.partner = None;
            self.cheer(6.0);
            self.start(State::Idle, 60, 120);
        }
    }

    /// Con dẫn đầu: nhảy lên cửa sổ đang dùng, thỉnh thoảng nằm vạ chắn thanh tiêu đề.
    fn perch_check(&mut self, w: &World) {
        if !self.lead || !w.perch || self.fg_cd > 0 || self.parent.is_some() {
            return;
        }
        if !matches!(self.state, State::Idle | State::Walk | State::Loaf | State::Groom) {
            return;
        }
        self.fg_cd = 150;
        if w.fg == 0 {
            return;
        }
        if self.support.key() == w.fg {
            if self.block_cd == 0 && self.rand(0, 6) == 0 {
                self.start_block();
            }
            return;
        }
        let Some(i) = w.plats.iter().position(|p| p.hwnd as isize == w.fg) else {
            return;
        };
        let r = w.plats[i].rect;
        let bw = self.box_px().0;
        if ((r.right - r.left) as f32) < bw * 1.5 {
            return;
        }
        let sf = self.sf();
        let near_x = self.cx().clamp(r.left as f32, r.right as f32);
        if (near_x - self.cx()).abs() > 500.0 * sf && self.support == Support::Floor {
            // Xa quá: đi bộ lại gần trước rồi mới nhảy.
            self.start(State::Walk, 200, 300);
            self.dir = if near_x > self.cx() { 1 } else { -1 };
            self.fg_cd = 120;
            return;
        }
        let (l, rr) = (r.left as f32 + bw / 2.0, r.right as f32 - bw / 2.0);
        // Ngồi gần góc phải thanh tiêu đề (ít che chữ), hoặc chỗ trống khác.
        let xs = [rr - 60.0 * self.sf(), (l + rr) / 2.0, self.cx().clamp(l, rr), l];
        if let Some(&tx) = xs.iter().find(|&&x| x >= l && x <= rr && plat_ok(w.plats, i, x, &self.area)) {
            self.jump_to(tx, r.top as f32);
            self.fg_cd = 900;
            if self.rand(0, 3) == 0 {
                self.chat_auto(SAY_PERCH);
            }
        }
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
                PKind::Cloud => {
                    p.vx *= 0.95;
                    p.vy *= 0.95;
                }
                PKind::Dust => p.vy += 0.05,
                PKind::Zzz | PKind::Note => {
                    p.x += (age * 0.08).sin() * 0.4
                }
                PKind::Sweat => p.vy += 0.15,
                PKind::Spray => p.vy += 0.1,
                PKind::Crumb => p.vy += 0.2,
                PKind::Fish => {
                    p.vy += 0.25;
                    let _ = tick;
                }
                PKind::Heart | PKind::Claw => {}
                PKind::Rain => {}
                PKind::Cup => p.vy += 0.3,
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
        self.drag_prev = self.state;
        self.drag_support = self.support;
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
        self.eating = None;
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
            // Bấm nhẹ: đếm số lần chọc trong ~4 giây.
            let now = self.tick;
            self.clicks.retain(|&t| now - t < 240);
            self.clicks.push(now);
            self.perch_px = 0.0;
            match self.drag_prev {
                State::Sulk => {
                    self.state = State::Sulk;
                    self.timer += 120;
                    self.chat_now(SAY_SULK);
                }
                State::Angry => {
                    self.state = State::Angry;
                    self.timer = 60;
                }
                State::Block => {
                    // Bấm vào mèo đang nằm vạ: nó vui vì được chú ý.
                    self.start(State::Wave, 100, 140);
                    self.say("Yay! Sen chơi với tớ rồi~");
                    self.spawn_heart();
                    self.cheer(6.0);
                }
                _ if self.clicks.len() >= 5 && self.parent.is_none() || self.clicks.len() >= 6 => {
                    self.start_angry();
                }
                _ => {
                    self.jump();
                    self.spawn_heart();
                    self.cheer(3.0);
                    if self.rand(0, 2) == 0 {
                        self.chat_now(SAY_CLICK);
                    }
                }
            }
            if matches!(self.state, State::Sulk | State::Angry | State::Wave) {
                // Giữ chỗ đứng (không bị coi là bị nhấc lên).
                self.support = self.drag_support;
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
            State::Fish => self.phase = 1,
            State::Hide => self.sink = 4.0,
            State::Sneeze => self.timer = 30,
            State::Sign => self.sign_hour = 14,
            State::Box => self.phase = phase,
            State::Knock => {
                self.phase = phase;
                self.timer = if phase == 0 { 60 } else { 30 };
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
        cv.tick = self.tick;
        let wx = self.x as i32 - BODY_X * s;
        let wy = self.y as i32 - BODY_Y * s;

        // Hạt vẽ trước (nằm sau con vật). Toạ độ hạt là toạ độ màn hình.
        let unit = (s * 2 / 3).max(1);
        for p in &self.particles {
            let a = p.life as f32 / p.max as f32;
            let px = p.x as i32 - wx;
            let py = p.y as i32 - wy;
            match p.kind {
                PKind::Dust => cv.block(px, py, unit, with_alpha(DUST, a)),
                PKind::Crumb => cv.block(px, py, unit, with_alpha(WHITE, a)),
                PKind::Spray => cv.block(px, py, unit, with_alpha(SWEAT, a)),
                PKind::Zzz => cv.pattern(&Z_SHAPE, px, py, unit, with_alpha(ZCOL, a)),
                PKind::Heart => cv.pattern(&HEART_SHAPE, px, py, unit, with_alpha(HEART, a)),
                PKind::Note => cv.pattern(&NOTE_SHAPE, px, py, unit, with_alpha(NOTE, a)),
                PKind::Sweat => cv.pattern(&SWEAT_SHAPE, px, py, unit, with_alpha(SWEAT, a)),
                PKind::Fish => cv.pattern(&FISH_SHAPE, px, py, unit, with_alpha(FISH, a)),
                PKind::Cloud => cv.pattern(&CLOUD_SHAPE, px, py, s, with_alpha(SMOKE, a)),
                PKind::Cup => {
                    let c = with_alpha(CAP, a.min(0.5) * 2.0);
                    let w = with_alpha(WHITE, a.min(0.5) * 2.0);
                    cv.block(px, py, s, c);
                    cv.block(px + s, py, s, c);
                    cv.block(px, py + s, s, w);
                    cv.block(px + s, py + s, s, w);
                    cv.block(px + 2 * s, py + s, s / 2 + 1, w);
                }
                PKind::Claw => {
                    let c = with_alpha(0xFF6A_4A2A, a);
                    let t = (s / 3).max(1);
                    for k in 0..3 {
                        let x = px + k * s * 2 / 3;
                        cv.line((x, py), (x + s / 2, py + s * 2), c, t);
                    }
                }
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
            if (tick / 10).is_multiple_of(2) {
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
        let mut cap = (self.night, false, 0);
        // Ngồi nhìn thẳng: vẽ đuôi phe phẩy bên cạnh trước.
        let sit = |cv: &mut Canvas| tail_sit(cv, tick, false);

        match self.state {
            State::Parachute => {
                parachute(&mut cv);
                front(&mut cv, &LEGS_B, false, open(0), Mouth::None);
            }
            State::Fall => front(&mut cv, &LEGS_B, false, Eyes::Open(self.dir), Mouth::Open),
            State::Land => {
                sit(&mut cv);
                front(&mut cv, &LEGS_A, true, Eyes::Closed, Mouth::None);
                cap.2 = 1;
            }
            State::Idle => {
                sit(&mut cv);
                if self.purring {
                    front(&mut cv, &LEGS_A, false, Eyes::Closed, Mouth::None);
                } else if self.is_sad() && pant == Mouth::None {
                    let eyes = if blink { Eyes::Closed } else { Eyes::Down };
                    front(&mut cv, &LEGS_A, false, eyes, Mouth::Line);
                } else {
                    front(&mut cv, &LEGS_A, false, open(look), pant);
                }
            }
            State::Loaf => {
                sit(&mut cv);
                let eyes = if self.purring || !(tick / 150).is_multiple_of(3) {
                    Eyes::Closed
                } else {
                    open(look)
                };
                front(&mut cv, &LEGS_LOAF, false, eyes, Mouth::None);
            }
            State::Groom => {
                sit(&mut cv);
                if (tick / 120).is_multiple_of(2) {
                    groom(&mut cv, tick);
                } else {
                    front(&mut cv, &LEGS_A, false, open(look), Mouth::None);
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
                let div = if matches!(self.state, State::Walk | State::Follow) && !self.want_climb {
                    6
                } else {
                    3
                };
                side(&mut cv, 1 + ((tick * 2 / div) % 8) as usize, flip, !blink);
                cap.1 = flip;
            }
            State::Stalk => {
                // Ngoáy mông trước khi vồ.
                if self.timer < 40 && (tick / 3).is_multiple_of(2) {
                    shake = if flip { 1 } else { -1 };
                }
                side_cat(&mut cv, 0, flip, true, tick, true);
                cap = (false, flip, 1);
            }
            State::Wave => {
                sit(&mut cv);
                front(&mut cv, &LEGS_A, false, open(look), Mouth::Open);
                wave_arm(&mut cv, false, tick);
            }
            State::Sleep => {
                curl(&mut cv, tick);
                cap.0 = false;
            }
            State::Dizzy => {
                front(&mut cv, &LEGS_A, false, Eyes::Cross, Mouth::Line);
                stars(&mut cv, tick);
            }
            State::Climb => {
                cv.xf = if self.wall > 0 {
                    Xf::ClimbRight
                } else {
                    Xf::ClimbLeft
                };
                side(&mut cv, 1 + ((tick / 4) % 8) as usize, false, !blink);
            }
            State::Ceiling => {
                cv.xf = Xf::Ceiling;
                side(&mut cv, 1 + ((tick / 3) % 8) as usize, flip, !blink);
                cap.1 = flip;
            }
            State::Hide => {
                cv.oy += (self.sink * s as f32) as i32;
                cv.clip_y = (BODY_Y + BODY_H) * s;
                front(&mut cv, &LEGS_A, false, open(look), Mouth::None);
                cap.2 = 0;
            }
            State::Box => {
                // Ló đầu (phase 0), thụt xuống chỉ thấy tai (1), ló mắt nhìn (2).
                let dy = match self.phase {
                    1 => 8,
                    2 => 5,
                    _ => 4,
                };
                cv.oy += dy * s;
                cv.clip_y = (BODY_Y + BODY_H) * s;
                front(&mut cv, &LEGS_A, false, open(look), Mouth::None);
                cv.oy -= dy * s;
                cv.clip_y = self.h;
                cardboard_box(&mut cv);
                cap = (self.night && self.phase != 1, false, dy);
            }
            State::Scratch => {
                scratching(&mut cv, flip, tick);
                cap = (false, flip, 0);
            }
            State::Knock if self.phase == 2 => {
                side(&mut cv, 1 + ((tick / 3) % 8) as usize, flip, !blink);
                cap.1 = flip;
            }
            State::Knock => {
                side_body(&mut cv, flip, !blink);
                let poke = self.phase == 0 && (tick / 12).is_multiple_of(2);
                paw_reach(&mut cv, flip, poke || (self.phase == 1 && self.timer > 30));
                if self.phase == 0 {
                    knock_cup(&mut cv, flip, poke);
                }
                cap.1 = flip;
            }
            State::Eat => {
                sit(&mut cv);
                let chew = if self.phase == 1 || (tick / 8).is_multiple_of(2) {
                    Mouth::Open
                } else {
                    Mouth::Line
                };
                let eyes = if self.phase == 1 {
                    Eyes::Closed
                } else if self.eating.is_some_and(|k| k > 0 && k != 4) {
                    Eyes::Down
                } else {
                    open(0)
                };
                front(&mut cv, &LEGS_A, false, eyes, chew);
                match self.eating {
                    Some(k) if self.phase == 0 => food(&mut cv, if k == 4 { 0 } else { k }, (self.timer + 29) / 30),
                    None if self.phase == 0 && self.timer > 100 => {
                        paper(&mut cv, 1 + (self.timer - 100) / 17)
                    }
                    _ => {}
                }
            }
            State::Dance => {
                let beat = (tick / 12).is_multiple_of(2);
                if beat {
                    cv.oy -= s;
                }
                sit(&mut cv);
                let legs = if beat { &LEGS_B } else { &LEGS_A };
                front(&mut cv, legs, false, Eyes::Closed, Mouth::Open);
                arm(&mut cv, false, beat);
                arm(&mut cv, true, !beat);
            }
            State::Fish => {
                // Ngồi rình bể cá, khều nước.
                side_body(&mut cv, flip, !blink || self.phase == 1);
                paw_dip(&mut cv, flip, self.phase == 1 && (tick / 5).is_multiple_of(2));
                fish_bowl(&mut cv, flip, tick, self.phase != 2, self.phase == 1);
                cap.1 = flip;
            }
            State::Sneeze => {
                if self.timer < 25 {
                    shake = if tick.is_multiple_of(2) { 1 } else { -1 };
                }
                side(&mut cv, 0, flip, false);
                cap.1 = flip;
            }
            State::Sign => {
                sit(&mut cv);
                front(&mut cv, &LEGS_A, false, open(0), Mouth::Open);
                arm(&mut cv, false, true);
                arm(&mut cv, true, true);
                sign(&mut cv, self.sign_hour);
                cap.0 = false;
            }
            State::PlayBall => {
                side(&mut cv, 1 + ((tick * 2 / 3) % 8) as usize, flip, !blink);
                if self.kick_cd > 30 {
                    paw_reach(&mut cv, flip, true);
                }
                cap.1 = flip;
            }
            State::Belly => {
                belly_up(&mut cv, tick);
                cap.0 = false;
            }
            State::Rub => {
                // Nghiêng người cọ đầu về phía con trỏ.
                let lean = ((tick as f32 * 0.12).sin() * s as f32 * 0.8) as i32 + self.dir * s / 2;
                cv.ox += lean;
                sit(&mut cv);
                front(&mut cv, &LEGS_A, false, Eyes::Closed, Mouth::None);
            }
            State::Angry => {
                if (tick / 2).is_multiple_of(2) {
                    shake = if tick.is_multiple_of(4) { 1 } else { -1 };
                }
                arch_angry(&mut cv, flip, tick);
                cap.1 = flip;
            }
            State::Sulk => {
                back_view(&mut cv, tick);
            }
            State::Proud => {
                sit(&mut cv);
                let eyes = if (tick / 90).is_multiple_of(3) { open(0) } else { Eyes::Closed };
                front(&mut cv, &LEGS_A, false, eyes, Mouth::None);
                if self.phase == 1 {
                    trophy_mouse(&mut cv);
                }
            }
            State::Boop => {
                let f = if self.phase == 0 { 1 + ((tick / 3) % 8) as usize } else { 0 };
                side(&mut cv, f, flip, self.phase == 0 && !blink);
                cap.1 = flip;
            }
            State::Wrestle => {
                let hop = if self.phase == 1 { (((tick as f32) * 0.25).sin().abs() * 3.0 * s as f32) as i32 } else { 0 };
                cv.oy -= hop;
                side(&mut cv, 1 + ((tick / 2) % 8) as usize, flip, true);
                if self.phase == 1 && (tick / 8).is_multiple_of(2) {
                    paw_reach(&mut cv, flip, true);
                }
                cv.oy += hop;
                cap.1 = flip;
            }
            State::Lick => {
                if self.phase == 0 {
                    side(&mut cv, 1 + ((tick / 3) % 8) as usize, flip, !blink);
                } else {
                    side_body(&mut cv, flip, false);
                    tongue_side(&mut cv, flip, (tick / 10).is_multiple_of(2));
                }
                cap.1 = flip;
            }
            State::Block => {
                sit(&mut cv);
                let eyes = if (tick / 120).is_multiple_of(2) { Eyes::Closed } else { open(look) };
                front(&mut cv, &LEGS_LOAF, false, eyes, Mouth::None);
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
                sit(&mut cv);
                notice_scene(&mut cv, icon, tick, blink);
                cap.0 = false;
            }
        }
        {
            use State::*;
            let hat_ok = !matches!(
                self.state,
                Parachute | Notice | Sign | Climb | Ceiling | Hide | Sleep | Stalk | Scratch | Belly | Angry
            ) && !(self.state == Box && self.phase == 1);
            let mut hat = false;
            if self.weather == Weather::Snow && hat_ok {
                beanie(&mut cv, cap.1, cap.2);
                hat = true;
            } else if cap.0 && hat_ok {
                nightcap(&mut cv, cap.1, cap.2);
                hat = true;
            }
            if !matches!(self.state, Climb | Ceiling | Box | Hide | Sulk) {
                accessory(&mut cv, self.acc, hat);
            }
            if self.weather == Weather::Rain {
                if !matches!(self.state, Climb | Ceiling | Hide | Parachute) {
                    rain_cloud(&mut cv, tick);
                }
                if matches!(
                    self.state,
                    Idle | Walk
                        | Chase
                        | Flee
                        | Follow
                        | Wave
                        | Fish
                        | PlayBall
                        | Sleep
                        | Dizzy
                        | Land
                        | Groom
                        | Loaf
                        | Box
                ) {
                    small_umbrella(&mut cv, cap.1);
                }
            }
        }

        // SAFETY: như trên.
        let frame = unsafe { std::slice::from_raw_parts(self.bits, n) };
        crate::sys::present(self.hwnd, self.mem_dc, wx + shake, wy, self.w, self.h, frame, &mut self.last_frame);

        // Bong bóng chat nằm trên mọi thứ đang vẽ trên đầu (biển, dù, ô...).
        let rows_above = match self.state {
            State::Sign | State::Notice => 16,
            State::Parachute => 17,
            _ if self.weather == Weather::Rain => 16,
            State::Climb | State::Ceiling => 1,
            State::Walk | State::Chase | State::Flee | State::Follow | State::Stalk => 3,
            State::Sleep | State::Box | State::Belly => 1,
            State::Boop | State::Wrestle | State::Lick | State::Fish | State::Angry => 5,
            _ => 7,
        };
        let (cx, top) = (self.cx() as i32, self.y as i32 - rows_above * s);
        let (mon, visible) = (self.monitor, self.visible);
        if let Some(b) = &mut self.bubble {
            b.place(cx, top, &mon, visible);
        }
    }
}
