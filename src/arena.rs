// Đấu trường: các võ sĩ stickman sống dọc mép dưới màn hình, thỉnh thoảng hai người đấu với nhau.
// Mô phỏng + vẽ, không phụ thuộc Windows.

use crate::gfx::{darken, lighten, mix, text_width, Canvas, Rgb};
use crate::skel::{self, Look, Place, Pose, Weapon};

// ---------- Dàn võ sĩ (tự thiết kế) ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SkillKind {
    /// Lưỡi năng lượng hình trăng khuyết bay ngang.
    Wave,
    /// Quả cầu năng lượng, nổ khi trúng.
    Orb,
    /// Lao vút qua đối thủ, chém một nhát.
    Dash,
    /// Biến mất rồi hiện ra sau lưng đối thủ.
    Blink,
    /// Sét đánh từ trên xuống chỗ đối thủ.
    Bolt,
    /// Gai trồi lên từ mặt đất lan tới đối thủ.
    Pillar,
    /// Loạt nhiều mũi nhỏ.
    Barrage,
    /// Sóng chấn động chạy sát đất.
    Quake,
    /// Bàn tay bóng tối / xích túm lấy đối thủ, kéo lại gần.
    Grab,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum UltKind {
    SwordRain,
    Inferno,
    Thunder,
    Freeze,
    Tornado,
    Meteor,
    Shadow,
    Chains,
}

pub struct Style {
    pub name: &'static str,
    pub title: &'static str,
    pub look: Look,
    pub skills: [(SkillKind, &'static str); 2],
    pub ult: (UltKind, &'static str),
}

pub const ROSTER: [Style; 8] = [
    Style {
        name: "Lam Ảnh",
        title: "Kiếm khách ánh trăng",
        look: Look { body: 0x14141A, glow: 0x38E8FF, weapon: Weapon::Katana, aura: false },
        skills: [(SkillKind::Wave, "Nguyệt Nhận"), (SkillKind::Dash, "Thuấn Trảm")],
        ult: (UltKind::SwordRain, "Vạn Kiếm Trận"),
    },
    Style {
        name: "Xích Viêm",
        title: "Quyền sư lửa",
        look: Look { body: 0x8A1A14, glow: 0xFF3A22, weapon: Weapon::Fists, aura: true },
        skills: [(SkillKind::Orb, "Liệt Hỏa Cầu"), (SkillKind::Dash, "Hỏa Long Quyền")],
        ult: (UltKind::Inferno, "Hỏa Ngục"),
    },
    Style {
        name: "Tử Lôi",
        title: "Pháp sư sấm",
        look: Look { body: 0x16121E, glow: 0xA868FF, weapon: Weapon::Staff, aura: false },
        skills: [(SkillKind::Bolt, "Lôi Tiễn"), (SkillKind::Blink, "Thiểm Bộ")],
        ult: (UltKind::Thunder, "Lôi Vực"),
    },
    Style {
        name: "Bạch Sương",
        title: "Thương thủ băng giá",
        look: Look { body: 0x1A1E26, glow: 0xA8ECFF, weapon: Weapon::Spear, aura: false },
        skills: [(SkillKind::Pillar, "Băng Trụ"), (SkillKind::Wave, "Hàn Thương")],
        ult: (UltKind::Freeze, "Băng Giới"),
    },
    Style {
        name: "Lục Phong",
        title: "Song đao gió",
        look: Look { body: 0x121A14, glow: 0x48FF8A, weapon: Weapon::Daggers, aura: false },
        skills: [(SkillKind::Barrage, "Phong Nhận"), (SkillKind::Dash, "Toàn Phong")],
        ult: (UltKind::Tornado, "Bão Phong"),
    },
    Style {
        name: "Hoàng Kim",
        title: "Thiết quyền",
        look: Look { body: 0x1E1A10, glow: 0xFFC83A, weapon: Weapon::Gauntlets, aura: false },
        skills: [(SkillKind::Quake, "Chấn Địa"), (SkillKind::Dash, "Kim Cương Quyền")],
        ult: (UltKind::Meteor, "Thiên Thạch"),
    },
    Style {
        name: "Hắc Nguyệt",
        title: "Liêm sư bóng tối",
        look: Look { body: 0x0E0A10, glow: 0xFF3AD0, weapon: Weapon::Scythe, aura: false },
        skills: [(SkillKind::Grab, "Ảnh Thủ"), (SkillKind::Wave, "Nguyệt Liêm")],
        ult: (UltKind::Shadow, "Ảnh Vực"),
    },
    Style {
        name: "Hồng Liên",
        title: "Xích sư",
        look: Look { body: 0x1E1216, glow: 0xFF7A9A, weapon: Weapon::Chain, aura: false },
        skills: [(SkillKind::Grab, "Xích Trói"), (SkillKind::Barrage, "Liên Hoa")],
        ult: (UltKind::Chains, "Lưới Xích Vạn Mắt"),
    },
];

// ---------- Võ sĩ ----------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Idle,
    Walk,
    Run,
    Meditate,
    Shadow,
    Stretch,
    Wave,
    Air,
    Attack(u8),
    Skill(u8),
    UltCast,
    Guard,
    Hurt,
    Launched,
    Down,
    GetUp,
    Victory,
    Held,
    Dash,
    Spectate,
    Climb,
}

/// Mép trên một cửa sổ có thể đứng (toạ độ sân).
#[derive(Clone, Copy)]
pub struct Platform {
    pub key: isize,
    pub l: f32,
    pub r: f32,
    pub top: f32,
    pub bottom: f32,
}

pub struct Fighter {
    pub id: u32,
    pub style: usize,
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub face: f32,
    pub hp: f32,
    pub en: f32,
    pub st: St,
    pub t: i32,
    dur: i32,
    pose: Pose,
    combo: u8,
    cd: [i32; 2],
    hit_done: bool,
    flash: f32,
    pub alpha: f32,
    target_x: f32,
    invuln: i32,
    frozen: i32,
    /// Khách: rời sân sau trận.
    pub guest: bool,
    leaving: bool,
    trail: Vec<((f32, f32), (f32, f32))>,
    /// Đang trong trận (id đối thủ).
    pub foe: Option<u32>,
    grounded: bool,
    /// Đang đứng trên cửa sổ nào (0 = mặt đất).
    pub sup: isize,
    sup_l: f32,
    /// Bức tường đang leo (-1 trái, 1 phải).
    wall: f32,
}

// ---------- Hiệu ứng ----------

#[derive(Clone)]
enum FxK {
    Spark { vx: f32, vy: f32, len: f32 },
    Ring { r0: f32, r1: f32 },
    Burst { n: u8, r: f32, rot: f32 },
    Text { s: String, size: f32 },
    Bolt { pts: Vec<(f32, f32)> },
    Pillar { w: f32, hgt: f32 },
    Glow { r: f32 },
    Dust { vx: f32, vy: f32, r: f32 },
    Line { x1: f32, y1: f32, w: f32 },
}

#[derive(Clone)]
struct Fx {
    k: FxK,
    x: f32,
    y: f32,
    t: i32,
    life: i32,
    c: Rgb,
}

#[derive(Clone, Copy, PartialEq)]
enum PK {
    Wave,
    Orb,
    Shard,
    Quake,
}

struct Proj {
    owner: u32,
    k: PK,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: i32,
    dmg: f32,
    c: Rgb,
    r: f32,
    t: i32,
}

/// Đòn đánh chờ kích hoạt (sét, gai, bàn tay...).
struct Pending {
    owner: u32,
    target: u32,
    x: f32,
    delay: i32,
    k: SkillKind,
    dmg: f32,
    c: Rgb,
}

struct Domain {
    owner: u32,
    target: u32,
    kind: UltKind,
    c: Rgb,
    cx: f32,
    r: f32,
    t: i32,
    name: &'static str,
}

struct Duel {
    a: u32,
    b: u32,
    t: i32,
    winner: Option<u32>,
    end_t: i32,
}

pub enum Ev {
    /// (kiểu người thắng, kiểu người thua)
    DuelEnd(usize, usize),
}

pub struct Arena {
    pub w: f32,
    pub h: f32,
    /// Chiều cao một võ sĩ (px).
    pub hu: f32,
    pub ground: f32,
    pub fighters: Vec<Fighter>,
    projs: Vec<Proj>,
    pend: Vec<Pending>,
    fx: Vec<Fx>,
    duel: Option<Duel>,
    domain: Option<Domain>,
    rng: u64,
    pub tick: u64,
    hitstop: i32,
    shake: f32,
    next_id: u32,
    pub held: Option<u32>,
    held_off: (f32, f32),
    pub cursor: (f32, f32),
    pub events: Vec<Ev>,
    pub names: bool,
    /// Mép trên các cửa sổ đang mở (cập nhật từ bên ngoài).
    pub plats: Vec<Platform>,
    /// Cho phép nhảy lên cửa sổ / leo tường.
    pub roam: bool,
}

const GRAV: f32 = 0.011;

fn reach(w: Weapon) -> f32 {
    match w {
        Weapon::Fists | Weapon::Gauntlets => 0.55,
        Weapon::Daggers => 0.6,
        Weapon::Katana => 0.85,
        Weapon::Scythe => 0.95,
        Weapon::Staff | Weapon::Spear => 1.0,
        Weapon::Chain => 1.1,
    }
}

/// (tư thế lấy đà, tư thế ra đòn, sát thương, hất tung?) của đòn thứ `k` trong chuỗi.
fn combo_move(w: Weapon, k: u8) -> (Pose, Pose, f32, bool) {
    use skel::*;
    match w {
        Weapon::Fists | Weapon::Gauntlets => match k {
            0 => (IDLE, JAB, 5.0, false),
            1 => (JAB, CROSS, 6.0, false),
            _ => {
                if w == Weapon::Gauntlets {
                    (UPPER_WIND, UPPER, 8.0, true)
                } else {
                    (KICK_WIND, KICK, 8.0, true)
                }
            }
        },
        Weapon::Katana | Weapon::Scythe | Weapon::Daggers => match k {
            0 => (SLASH_WIND, SLASH, 6.0, false),
            1 => (SLASH, THRUST, 6.0, false),
            _ => (RISE_WIND, RISE, 8.0, true),
        },
        Weapon::Staff | Weapon::Spear => match k {
            0 => (IDLE, THRUST, 6.0, false),
            1 => (SLASH_WIND, SLASH, 6.0, false),
            _ => (RISE_WIND, RISE, 8.0, true),
        },
        Weapon::Chain => match k {
            0 => (SLASH_WIND, JAB, 5.0, false),
            1 => (RISE_WIND, SLASH, 6.0, false),
            _ => (KICK_WIND, KICK, 8.0, true),
        },
    }
}

// Khung của một đòn: lấy đà / ra đòn / thu về.
const WIND: i32 = 8;
const ACTIVE: i32 = 5;
const RECOVER: i32 = 12;

impl Fighter {
    fn look(&self) -> &'static Look {
        &ROSTER[self.style].look
    }
    fn set(&mut self, st: St, dur: i32) {
        self.st = st;
        self.t = 0;
        self.dur = dur;
        self.hit_done = false;
    }
}

impl Arena {
    pub fn new(w: f32, h: f32, hu: f32, seed: u64) -> Arena {
        Arena {
            w,
            h,
            hu,
            ground: h - 2.0,
            fighters: Vec::new(),
            projs: Vec::new(),
            pend: Vec::new(),
            fx: Vec::new(),
            duel: None,
            domain: None,
            rng: seed | 1,
            tick: 0,
            hitstop: 0,
            shake: 0.0,
            next_id: 1,
            held: None,
            held_off: (0.0, 0.0),
            cursor: (-9999.0, -9999.0),
            events: Vec::new(),
            names: true,
            plats: Vec::new(),
            roam: true,
        }
    }

    /// Đổi kích thước sân (đổi màn hình / cỡ võ sĩ).
    pub fn resize(&mut self, w: f32, h: f32, hu: f32) {
        self.w = w;
        self.h = h;
        self.hu = hu;
        self.ground = h - 2.0;
        for f in &mut self.fighters {
            f.x = f.x.clamp(hu * 0.4, w - hu * 0.4);
            f.y = f.y.min(h - 2.0);
        }
    }

    fn rnd(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }
    fn randf(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (self.rnd() % 100_000) as f32 / 100_000.0 * (hi - lo)
    }
    fn chance(&mut self, p: f32) -> bool {
        self.randf(0.0, 1.0) < p
    }
    fn randi(&mut self, lo: i32, hi: i32) -> i32 {
        lo + (self.rnd() % ((hi - lo).max(1) as u64)) as i32
    }

    fn idx(&self, id: u32) -> Option<usize> {
        self.fighters.iter().position(|f| f.id == id)
    }

    /// Thả một võ sĩ mới từ trên xuống.
    pub fn spawn(&mut self, style: usize, x: Option<f32>, guest: bool) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let hu = self.hu;
        let x = x.unwrap_or_else(|| self.randf(hu, self.w - hu));
        let face = if self.chance(0.5) { 1.0 } else { -1.0 };
        self.fighters.push(Fighter {
            id,
            style: style % ROSTER.len(),
            x,
            y: -hu * 0.2,
            vx: 0.0,
            vy: 0.0,
            face,
            hp: 100.0,
            en: 0.0,
            st: St::Air,
            t: 0,
            dur: 0,
            pose: skel::FALL,
            combo: 0,
            cd: [0, 0],
            hit_done: false,
            flash: 0.0,
            alpha: 1.0,
            target_x: x,
            invuln: 0,
            frozen: 0,
            guest,
            leaving: false,
            trail: Vec::new(),
            foe: None,
            grounded: false,
            sup: 0,
            sup_l: 0.0,
            wall: 0.0,
        });
        id
    }

    pub fn remove(&mut self, id: u32) {
        if let Some(d) = &self.duel {
            if d.a == id || d.b == id {
                self.end_duel_now();
            }
        }
        self.fighters.retain(|f| f.id != id);
    }

    pub fn in_duel(&self) -> bool {
        self.duel.is_some()
    }

    /// Bắt đầu trận giữa hai id.
    pub fn start_duel(&mut self, a: u32, b: u32) {
        if self.duel.is_some() || a == b {
            return;
        }
        let (Some(ia), Some(ib)) = (self.idx(a), self.idx(b)) else {
            return;
        };
        let mid = ((self.fighters[ia].x + self.fighters[ib].x) / 2.0).clamp(self.hu * 2.5, self.w - self.hu * 2.5);
        for (i, other, side) in [(ia, b, -1.0), (ib, a, 1.0)] {
            let f = &mut self.fighters[i];
            f.foe = Some(other);
            f.hp = 100.0;
            f.en = 0.0;
            f.combo = 0;
            f.cd = [90, 150];
            f.target_x = mid + side * self.hu * 1.4;
            if matches!(f.st, St::Held) {
                continue;
            }
            if f.grounded {
                f.set(St::Run, 200);
            }
        }
        self.duel = Some(Duel { a, b, t: 0, winner: None, end_t: 0 });
        // Ai đang ở trên cửa sổ / leo tường thì nhảy xuống đất để đấu.
        for (i, side) in [(ia, -1.0), (ib, 1.0)] {
            let f = &self.fighters[i];
            if f.sup != 0 || f.st == St::Climb {
                let tx = (mid + side * self.hu * 1.4).clamp(self.hu, self.w - self.hu);
                let g = self.ground;
                self.jump_to(i, tx, g);
            }
        }
        let c = 0xFFFFFF;
        self.text(mid, self.ground - self.hu * 2.6, "ĐẤU!", 4.0, c, 70);
    }

    /// Trận ngẫu nhiên: chọn hai kiểu võ sĩ; thiếu người thì gọi khách vào.
    pub fn random_duel(&mut self) {
        if self.duel.is_some() {
            return;
        }
        let n = ROSTER.len();
        let sa = (self.rnd() % n as u64) as usize;
        let mut sb = (self.rnd() % n as u64) as usize;
        if sb == sa {
            sb = (sb + 1 + (self.rnd() % (n as u64 - 1)) as usize) % n;
        }
        let free: Vec<u32> = self
            .fighters
            .iter()
            .filter(|f| !f.leaving && f.foe.is_none() && !matches!(f.st, St::Held))
            .map(|f| f.id)
            .collect();
        let pick = |s: usize, arena: &Arena, avoid: Option<u32>| {
            free.iter().copied().find(|&id| Some(id) != avoid && arena.idx(id).is_some_and(|i| arena.fighters[i].style == s))
        };
        let a = match pick(sa, self, None) {
            Some(id) => id,
            None => {
                let x = self.randf(self.hu * 2.0, self.w * 0.5);
                self.spawn(sa, Some(x), true)
            }
        };
        let b = match pick(sb, self, Some(a)) {
            Some(id) => id,
            None => {
                let ax = self.idx(a).map(|i| self.fighters[i].x).unwrap_or(self.w / 2.0);
                let x = (ax + self.hu * 4.0).min(self.w - self.hu * 2.0);
                self.spawn(sb, Some(x), true)
            }
        };
        self.start_duel(a, b);
    }

    /// Thách đấu: `id` đấu với một kiểu ngẫu nhiên khác.
    pub fn challenge(&mut self, id: u32) {
        if self.duel.is_some() {
            return;
        }
        let Some(i) = self.idx(id) else { return };
        let me = self.fighters[i].style;
        let others: Vec<u32> = self.fighters.iter().filter(|f| f.id != id && f.foe.is_none() && !f.leaving).map(|f| f.id).collect();
        let b = if !others.is_empty() && self.chance(0.6) {
            others[(self.rnd() % others.len() as u64) as usize]
        } else {
            let n = ROSTER.len();
            let s = (me + 1 + (self.rnd() % (n as u64 - 1)) as usize) % n;
            let x = (self.fighters[i].x + self.hu * 3.5 * if self.fighters[i].x > self.w / 2.0 { -1.0 } else { 1.0 })
                .clamp(self.hu, self.w - self.hu);
            self.spawn(s, Some(x), true)
        };
        self.start_duel(id, b);
    }

    fn end_duel_now(&mut self) {
        if let Some(d) = self.duel.take() {
            for id in [d.a, d.b] {
                if let Some(i) = self.idx(id) {
                    self.fighters[i].foe = None;
                }
            }
        }
        self.domain = None;
        self.pend.clear();
        self.projs.clear();
    }

    // ---------- Hiệu ứng ----------

    fn text(&mut self, x: f32, y: f32, s: &str, size: f32, c: Rgb, life: i32) {
        self.fx.push(Fx { k: FxK::Text { s: s.to_string(), size }, x, y, t: 0, life, c });
    }

    fn sparks(&mut self, x: f32, y: f32, n: usize, c: Rgb, speed: f32) {
        let hu = self.hu;
        for _ in 0..n {
            let a = self.randf(0.0, std::f32::consts::TAU);
            let v = self.randf(0.3, 1.0) * speed * hu * 0.08;
            let life = self.randi(10, 24);
            let len = self.randf(0.05, 0.14) * hu;
            self.fx.push(Fx { k: FxK::Spark { vx: a.cos() * v, vy: a.sin() * v, len }, x, y, t: 0, life, c });
        }
    }

    fn dust(&mut self, x: f32, y: f32, n: usize) {
        let hu = self.hu;
        for _ in 0..n {
            let vx = self.randf(-1.0, 1.0) * hu * 0.03;
            let vy = -self.randf(0.2, 1.0) * hu * 0.015;
            let r = self.randf(0.04, 0.09) * hu;
            let life = self.randi(18, 36);
            self.fx.push(Fx { k: FxK::Dust { vx, vy, r }, x, y, t: 0, life, c: 0x8A8A96 });
        }
    }

    fn ring(&mut self, x: f32, y: f32, r1: f32, c: Rgb, life: i32) {
        self.fx.push(Fx { k: FxK::Ring { r0: self.hu * 0.1, r1 }, x, y, t: 0, life, c });
    }

    fn burst(&mut self, x: f32, y: f32, r: f32, c: Rgb, life: i32) {
        let rot = self.randf(0.0, 1.0);
        let n = self.randi(10, 16) as u8;
        self.fx.push(Fx { k: FxK::Burst { n, r, rot }, x, y, t: 0, life, c });
    }

    fn bolt(&mut self, x: f32, y0: f32, y1: f32, c: Rgb) {
        let mut pts = Vec::new();
        let n = 9;
        for k in 0..=n {
            let t = k as f32 / n as f32;
            let jx = if k == 0 || k == n { 0.0 } else { self.randf(-0.18, 0.18) * self.hu };
            pts.push((x + jx, y0 + (y1 - y0) * t));
        }
        self.fx.push(Fx { k: FxK::Bolt { pts }, x, y: y0, t: 0, life: 14, c });
    }

    // ---------- Đòn đánh ----------

    /// Gây sát thương cho `ti` từ `ai` (None = từ kết giới/bẫy).
    fn hit(&mut self, ai: Option<usize>, ti: usize, dmg: f32, kbx: f32, launch: bool, can_crit: bool) {
        let hu = self.hu;
        let (tx, ty) = {
            let t = &self.fighters[ti];
            (t.x, t.y - hu * 0.55)
        };
        if self.fighters[ti].invuln > 0 || matches!(self.fighters[ti].st, St::Down | St::GetUp | St::Held) {
            return;
        }
        let dir = kbx.signum();
        // Đỡ đòn.
        let guarding = self.fighters[ti].st == St::Guard && self.fighters[ti].face == -dir;
        let crit = can_crit && !guarding && self.chance(0.08);
        let mut d = dmg;
        if guarding {
            d *= 0.2;
        }
        if crit {
            d *= 2.2;
        }
        let ac = ai.map(|a| ROSTER[self.fighters[a].style].look.glow).unwrap_or(0xFFFFFF);
        {
            let t = &mut self.fighters[ti];
            t.hp = (t.hp - d).max(0.0);
            t.en = (t.en + d * 0.6).min(100.0);
            t.flash = 1.0;
        }
        if let Some(a) = ai {
            let f = &mut self.fighters[a];
            f.en = (f.en + d * 0.9).min(100.0);
        }
        if guarding {
            self.sparks(tx + dir * -hu * 0.2, ty, 8, 0xFFFFFF, 0.8);
            let t = &mut self.fighters[ti];
            t.vx = kbx * 0.5;
            self.hitstop = self.hitstop.max(3);
            return;
        }
        self.sparks(tx, ty, if crit { 26 } else { 10 }, ac, if crit { 1.6 } else { 1.0 });
        self.burst(tx, ty, hu * if crit { 0.9 } else { 0.45 }, ac, if crit { 16 } else { 9 });
        self.hitstop = self.hitstop.max(if crit { 12 } else { 4 });
        self.shake = self.shake.max(if crit { hu * 0.08 } else { hu * 0.025 });
        if crit {
            self.ring(tx, ty, hu * 1.6, 0xFFFFFF, 18);
            self.ring(tx, ty, hu * 1.1, ac, 22);
            self.text(tx, ty - hu * 0.9, "CHÍ MẠNG!", 2.6, lighten(ac, 0.5), 50);
        }
        let dead = self.fighters[ti].hp <= 0.0;
        let t = &mut self.fighters[ti];
        if launch || dead || crit {
            t.set(St::Launched, 999);
            t.vx = kbx * if crit || dead { 1.6 } else { 1.0 };
            t.vy = -hu * if dead { 0.2 } else { 0.16 };
            t.grounded = false;
        } else if t.st != St::Launched {
            t.set(St::Hurt, 16);
            t.vx = kbx;
        } else {
            // Đang bay: nảy thêm (combo trên không).
            t.vy = -hu * 0.1;
            t.vx = kbx * 0.6;
        }
    }

    fn try_melee(&mut self, ai: usize) {
        let hu = self.hu;
        let Some(foe) = self.fighters[ai].foe else { return };
        let Some(ti) = self.idx(foe) else { return };
        let a = &self.fighters[ai];
        let w = a.look().weapon;
        let dx = (self.fighters[ti].x - a.x) * a.face;
        let dy = (self.fighters[ti].y - a.y).abs();
        let rch = reach(w) * hu + hu * 0.25;
        if dx < -hu * 0.15 || dx > rch || dy > hu * 0.9 {
            return;
        }
        let k = match a.st {
            St::Attack(k) => k,
            _ => 0,
        };
        let (_, _, dmg, launch) = combo_move(w, k);
        let face = a.face;
        // Hai bên cùng ra đòn: chạm vũ khí, toé lửa, cùng bật lùi.
        let (tst, tt, tface, tx, ty) = {
            let t = &self.fighters[ti];
            (t.st, t.t, t.face, t.x, t.y)
        };
        if let St::Attack(_) = tst {
            if tt >= WIND - 2 && tt <= WIND + ACTIVE && tface == -face && self.chance(0.6) {
                let (mx, my) = ((self.fighters[ai].x + tx) / 2.0, ty - hu * 0.6);
                self.sparks(mx, my, 22, 0xFFFFFF, 1.4);
                self.burst(mx, my, hu * 0.6, 0xFFFFFF, 12);
                self.ring(mx, my, hu * 0.9, 0xFFFFFF, 14);
                self.hitstop = 8;
                self.shake = hu * 0.04;
                self.fighters[ai].vx = -face * hu * 0.09;
                self.fighters[ti].vx = face * hu * 0.09;
                self.fighters[ai].hit_done = true;
                self.fighters[ti].hit_done = true;
                return;
            }
        }
        self.fighters[ai].hit_done = true;
        self.hit(Some(ai), ti, dmg, face * hu * 0.06, launch, true);
    }

    fn cast_skill(&mut self, ai: usize, k: u8) {
        let hu = self.hu;
        let st = self.fighters[ai].style;
        let (kind, name) = ROSTER[st].skills[k as usize];
        let c = ROSTER[st].look.glow;
        let (x, y, face, id) = {
            let f = &self.fighters[ai];
            (f.x, f.y, f.face, f.id)
        };
        let Some(foe) = self.fighters[ai].foe else { return };
        let Some(ti) = self.idx(foe) else { return };
        let tx = self.fighters[ti].x;
        self.text(x, y - hu * 1.35, &format!("{}!", name), 1.8, lighten(c, 0.4), 45);
        self.fighters[ai].cd[k as usize] = if k == 0 { 200 } else { 280 };
        match kind {
            SkillKind::Wave => self.projs.push(Proj { owner: id, k: PK::Wave, x: x + face * hu * 0.4, y: y - hu * 0.55, vx: face * hu * 0.12, vy: 0.0, life: 90, dmg: 10.0, c, r: hu * 0.45, t: 0 }),
            SkillKind::Orb => self.projs.push(Proj { owner: id, k: PK::Orb, x: x + face * hu * 0.45, y: y - hu * 0.6, vx: face * hu * 0.085, vy: 0.0, life: 110, dmg: 11.0, c, r: hu * 0.2, t: 0 }),
            SkillKind::Barrage => {
                for n in 0..5 {
                    let vy = (n as f32 - 2.0) * hu * 0.012;
                    self.projs.push(Proj { owner: id, k: PK::Shard, x: x + face * hu * 0.3, y: y - hu * 0.6, vx: face * hu * (0.13 + n as f32 * 0.008), vy, life: 70, dmg: 3.0, c, r: hu * 0.1, t: -(n * 4) });
                }
            }
            SkillKind::Quake => {
                self.projs.push(Proj { owner: id, k: PK::Quake, x: x + face * hu * 0.3, y: self.ground, vx: face * hu * 0.1, vy: 0.0, life: 80, dmg: 10.0, c, r: hu * 0.35, t: 0 });
                self.shake = hu * 0.04;
                self.dust(x + face * hu * 0.3, self.ground, 10);
            }
            SkillKind::Bolt | SkillKind::Pillar | SkillKind::Grab => {
                let dmg = match kind {
                    SkillKind::Bolt => 12.0,
                    SkillKind::Pillar => 11.0,
                    _ => 7.0,
                };
                self.pend.push(Pending { owner: id, target: foe, x: tx, delay: 24, k: kind, dmg, c });
            }
            SkillKind::Dash => {
                let f = &mut self.fighters[ai];
                f.set(St::Dash, 18);
                f.vx = face * hu * 0.26;
                f.invuln = 10;
                f.hit_done = false;
                self.dust(x, self.ground, 6);
            }
            SkillKind::Blink => {
                // Biến mất -> hiện ra sau lưng đối thủ, đánh ngay.
                self.burst(x, y - hu * 0.5, hu * 0.5, c, 10);
                let tf = self.fighters[ti].face;
                let nx = (tx - tf * hu * 0.6).clamp(hu * 0.4, self.w - hu * 0.4);
                let f = &mut self.fighters[ai];
                f.x = nx;
                f.face = if tx > nx { 1.0 } else { -1.0 };
                f.combo = 2;
                f.set(St::Attack(2), WIND + ACTIVE + RECOVER);
                f.t = WIND - 2;
                self.burst(nx, y - hu * 0.5, hu * 0.5, c, 10);
                self.ring(nx, y - hu * 0.5, hu * 0.8, c, 12);
            }
        }
    }

    fn cast_ult(&mut self, ai: usize) {
        let hu = self.hu;
        let st = self.fighters[ai].style;
        let (kind, name) = ROSTER[st].ult;
        let c = ROSTER[st].look.glow;
        let Some(foe) = self.fighters[ai].foe else { return };
        let Some(ti) = self.idx(foe) else { return };
        let cx = (self.fighters[ai].x + self.fighters[ti].x) / 2.0;
        let span = (self.fighters[ai].x - self.fighters[ti].x).abs() / 2.0 + hu * 1.6;
        let r = span.max(hu * 3.0).min(self.h * 1.1).min(self.w / 2.0);
        // Giữ cả vòm trong màn hình.
        let cx = cx.clamp(r, self.w - r);
        self.fighters[ai].en = 0.0;
        self.fighters[ai].set(St::UltCast, 70);
        self.domain = Some(Domain { owner: self.fighters[ai].id, target: foe, kind, c, cx, r, t: 0, name });
        self.hitstop = 0;
    }

    // ---------- Cập nhật ----------

    pub fn update(&mut self) {
        self.tick += 1;
        self.shake *= 0.82;
        if self.hitstop > 0 {
            self.hitstop -= 1;
            // Đóng băng ngắn khi trúng đòn: chỉ hiệu ứng chạy tiếp.
            self.update_fx();
            return;
        }
        let n = self.fighters.len();
        for i in 0..n {
            self.update_fighter(i);
        }
        self.update_projs();
        self.update_pending();
        self.update_domain();
        self.update_duel();
        self.update_fx();
        // Khách rời sân.
        let w = self.w;
        let hu = self.hu;
        self.fighters.retain(|f| !(f.leaving && (f.x < -hu || f.x > w + hu || f.alpha <= 0.0)));
    }

    fn slowed(&self, i: usize) -> bool {
        // Trong kết giới: đối thủ của chủ kết giới bị chậm lại.
        self.domain.as_ref().is_some_and(|d| d.target == self.fighters[i].id && d.t > 70)
    }

    fn update_fighter(&mut self, i: usize) {
        let hu = self.hu;
        let ground = self.ground;
        // Lúc niệm kết giới: mọi người khác đứng yên.
        if let Some(d) = &self.domain {
            if d.t < 70 && d.owner != self.fighters[i].id && self.fighters[i].foe.is_some() {
                let f = &mut self.fighters[i];
                skel::approach(&mut f.pose, &skel::GUARD, 0.2);
                return;
            }
        }
        if self.slowed(i) && self.tick % 2 == 0 {
            return;
        }
        {
            let f = &mut self.fighters[i];
            f.t += 1;
            for c in f.cd.iter_mut() {
                if *c > 0 {
                    *c -= 1;
                }
            }
            if f.invuln > 0 {
                f.invuln -= 1;
            }
            if f.frozen > 0 {
                f.frozen -= 1;
            }
            f.flash = (f.flash - 0.12).max(0.0);
            if f.foe.is_some() {
                f.en = (f.en + 0.06).min(100.0);
            } else if f.hp < 100.0 {
                f.hp = (f.hp + 0.08).min(100.0);
            }
            if f.leaving {
                f.alpha -= 0.01;
            }
        }
        // Vật lý.
        let held = self.held == Some(self.fighters[i].id);
        if held {
            let (cx, cy) = self.cursor;
            let f = &mut self.fighters[i];
            let nx = cx - self.held_off.0;
            let ny = cy - self.held_off.1;
            f.vx = nx - f.x;
            f.vy = ny - f.y;
            f.x = nx;
            f.y = ny.min(ground);
            f.st = St::Held;
            f.grounded = false;
            let sw = (self.tick as f32 * 0.15).sin() * 12.0;
            let mut tgt = skel::HELD;
            tgt[skel::TH_F] += sw;
            tgt[skel::TH_B] -= sw;
            skel::approach(&mut f.pose, &tgt, 0.3);
            return;
        }
        {
            let plats = &self.plats;
            let w = self.w;
            let f = &mut self.fighters[i];
            if f.st == St::Climb {
                // Leo tường: không rơi.
            } else if !f.grounded {
                let prev = f.y;
                f.vy += GRAV * hu;
                f.y += f.vy;
                f.x += f.vx;
                // Đáp xuống mép cửa sổ (trừ lúc đang đấu: đánh dưới đất).
                let mut land: Option<(f32, isize, f32)> = None;
                if f.vy > 0.0 && f.foe.is_none() {
                    for p in plats {
                        if prev <= p.top + 0.5 && f.y >= p.top && f.x >= p.l && f.x <= p.r && land.is_none_or(|(t, _, _)| p.top < t) {
                            land = Some((p.top, p.key, p.l));
                        }
                    }
                }
                if land.is_none() && f.y >= ground {
                    land = Some((ground, 0, 0.0));
                }
                if let Some((top, key, l)) = land {
                    f.y = top;
                    f.sup = key;
                    f.sup_l = l;
                    f.grounded = true;
                    let hard = f.st == St::Launched;
                    f.vy = 0.0;
                    f.vx *= 0.3;
                    if hard {
                        f.set(St::Down, if f.hp <= 0.0 { 9999 } else { 40 });
                    } else if f.st == St::Air || f.st == St::Held {
                        f.set(St::Idle, 30);
                    }
                }
            } else {
                f.x += f.vx;
                f.vx *= 0.82;
                if f.sup != 0 {
                    // Đứng trên cửa sổ: đi theo cửa sổ; cửa sổ biến mất / bước hụt thì rơi.
                    match plats.iter().find(|p| p.key == f.sup) {
                        Some(p) if f.x >= p.l - 2.0 && f.x <= p.r + 2.0 => {
                            f.x += p.l - f.sup_l;
                            f.sup_l = p.l;
                            f.y = p.top;
                        }
                        _ => {
                            f.grounded = false;
                            f.sup = 0;
                            if f.st != St::Launched {
                                f.st = St::Air;
                            }
                        }
                    }
                } else {
                    f.y = ground;
                }
            }
            if !f.leaving {
                let (l, r) = (hu * 0.35, w - hu * 0.35);
                if f.x < l || f.x > r {
                    f.x = f.x.clamp(l, r);
                    f.vx = -f.vx * 0.4;
                }
            }
        }
        let was_down = self.fighters[i].st == St::Down;
        if was_down && self.fighters[i].grounded && !self.fighters[i].leaving {
            // Rơi mạnh: bụi.
            if self.fighters[i].t == 1 {
                let (x, y) = (self.fighters[i].x, self.fighters[i].y);
                self.dust(x, y, 8);
                self.shake = self.shake.max(hu * 0.02);
            }
        }
        if self.fighters[i].foe.is_some() {
            self.duel_ai(i);
        } else {
            self.life_ai(i);
        }
        self.animate(i);
    }

    /// Chọn tư thế đích theo trạng thái rồi tiến dần tới đó.
    fn animate(&mut self, i: usize) {
        use skel::*;
        let tick = self.tick;
        let hu = self.hu;
        let f = &mut self.fighters[i];
        let w = f.look().weapon;
        let breath = ((tick as f32 + f.id as f32 * 37.0) * 0.06).sin() * 0.5 + 0.5;
        let (tgt, k): (Pose, f32) = match f.st {
            St::Idle | St::Guard if f.foe.is_some() => {
                if f.st == St::Guard {
                    (GUARD, 0.4)
                } else {
                    (lerp(&IDLE, &IDLE2, breath), 0.2)
                }
            }
            St::Spectate => {
                if f.st == St::Guard {
                    (GUARD, 0.4)
                } else {
                    (lerp(&IDLE, &IDLE2, breath), 0.2)
                }
            }
            St::Idle => (lerp(&STAND, &IDLE2, 0.15 + breath * 0.1), 0.12),
            St::Guard => (GUARD, 0.4),
            St::Walk => {
                let ph = (f.t / 8) % 4;
                ([WALK1, WALK2, WALK3, WALK4][ph as usize], 0.25)
            }
            St::Run => {
                let ph = (f.t / 5) % 4;
                ([RUN1, RUN2, RUN3, RUN4][ph as usize], 0.35)
            }
            St::Dash => (DASH, 0.5),
            St::Meditate => (MEDITATE, 0.08),
            St::Stretch => (if f.t < f.dur / 2 { STRETCH } else { STAND }, 0.08),
            St::Wave => (if (f.t / 10) % 2 == 0 { WAVE1 } else { WAVE2 }, 0.25),
            St::Shadow => {
                let ph = (f.t / 14) % 4;
                ([JAB, IDLE, CROSS, KICK][ph as usize], 0.35)
            }
            St::Air => (if f.vy < 0.0 { JUMP } else { FALL }, 0.2),
            St::Attack(k) => {
                let (wind, act, _, _) = combo_move(w, k);
                if f.t < WIND {
                    (wind, 0.35)
                } else if f.t < WIND + ACTIVE {
                    (act, 0.6)
                } else {
                    (act, 0.15)
                }
            }
            St::Skill(_) => (if f.t < 12 { CHARGE } else { CAST }, 0.35),
            St::UltCast => (SIGN, 0.2),
            St::Hurt => (HURT, 0.45),
            St::Launched => {
                let mut p = HURT;
                p[SPIN] = -((f.t as f32) * 14.0).min(300.0) * f.face.signum() * 0.0 - (f.t as f32 * 14.0).min(330.0);
                (p, 0.5)
            }
            St::Down => (LYING, 0.35),
            St::GetUp => (KNEEL, 0.25),
            St::Victory => (VICTORY, 0.15),
            St::Held => (HELD, 0.3),
            St::Climb => (if (f.t / 12) % 2 == 0 { CLIMB1 } else { CLIMB2 }, 0.25),
        };
        approach(&mut f.pose, &tgt, k);
        if f.st == St::Launched {
            f.pose[SPIN] = tgt[SPIN];
        } else if f.st != St::Down {
            f.pose[SPIN] *= 0.6;
        }
        // Vệt vũ khí.
        let active = matches!(f.st, St::Attack(_) | St::Dash) && f.t >= WIND - 2 && f.t <= WIND + ACTIVE + 2
            || (f.st == St::Dash);
        let j = joints(&f.pose);
        let pl = Place::new(f.x, f.y, hu, f.face, &j);
        let tip = weapon_tip(&pl, &j, &f.pose, w).unwrap_or_else(|| {
            let h = pl.pt(j.hand_f);
            let ft = pl.pt(j.foot_f);
            if matches!(f.st, St::Attack(2)) && matches!(w, Weapon::Fists) {
                (ft, ft)
            } else {
                (h, h)
            }
        });
        if active {
            f.trail.push(tip);
            if f.trail.len() > 7 {
                f.trail.remove(0);
            }
        } else if !f.trail.is_empty() {
            f.trail.remove(0);
        }
    }

    fn life_ai(&mut self, i: usize) {
        let hu = self.hu;
        let in_duel = self.duel.is_some();
        let duel_x = self.duel.as_ref().and_then(|d| self.idx(d.a)).map(|a| self.fighters[a].x);
        let (cx, cy) = self.cursor;
        let st = self.fighters[i].st;
        let t = self.fighters[i].t;
        let dur = self.fighters[i].dur;
        let grounded = self.fighters[i].grounded;
        if st == St::Climb {
            let top_lim = hu * 1.3;
            let f = &mut self.fighters[i];
            f.y -= hu * 0.012;
            f.face = f.wall;
            if f.y < top_lim || t > dur || in_duel {
                // Bật khỏi tường.
                f.set(St::Air, 0);
                f.grounded = false;
                f.sup = 0;
                f.vx = -f.wall * hu * 0.06;
                f.vy = -hu * 0.08;
                f.face = -f.wall;
            }
            return;
        }
        if !grounded {
            return;
        }
        match st {
            St::Down => {
                if t > self.fighters[i].dur.min(150) {
                    // Thua trận / ngã: tỉnh lại, đứng dậy.
                    let f = &mut self.fighters[i];
                    f.hp = f.hp.max(25.0);
                    f.set(St::GetUp, 30);
                }
                return;
            }
            St::GetUp | St::Hurt | St::Launched => {
                if t > dur {
                    self.fighters[i].set(St::Idle, 60);
                    self.fighters[i].invuln = 20;
                }
                return;
            }
            St::Victory if t < dur => return,
            St::Attack(_) | St::Skill(_) | St::Dash | St::UltCast | St::Guard => {
                if t > dur.max(20) {
                    self.fighters[i].set(St::Idle, 60);
                }
                return;
            }
            _ => {}
        }
        if self.fighters[i].guest && !in_duel {
            // Khách: chạy ra khỏi màn hình.
            let f = &mut self.fighters[i];
            f.leaving = true;
            f.face = if f.x > self.w / 2.0 { 1.0 } else { -1.0 };
            f.st = St::Run;
            f.x += f.face * hu * 0.07;
            return;
        }
        if let Some(dx) = duel_x {
            // Xem trận đấu.
            let f = &mut self.fighters[i];
            f.face = if dx > f.x { 1.0 } else { -1.0 };
            if f.st != St::Spectate {
                f.set(St::Spectate, 9999);
            }
            if (dx - f.x).abs() < hu * 2.2 {
                f.x -= f.face * hu * 0.03;
            }
            return;
        }
        if st == St::Spectate {
            self.fighters[i].set(St::Idle, 60);
        }
        // Con trỏ ở gần: vẫy tay chào.
        let near = (cx - self.fighters[i].x).abs() < hu * 0.9 && cy > self.fighters[i].y - hu * 1.6 && cy < self.fighters[i].y + hu * 0.3;
        if near && matches!(st, St::Idle | St::Walk) && self.chance(0.02) {
            let f = &mut self.fighters[i];
            f.face = if cx > f.x { 1.0 } else { -1.0 };
            f.set(St::Wave, 80);
            return;
        }
        match st {
            St::Walk | St::Run => {
                let w = self.w;
                let climb_dur = self.randi(200, 700);
                let f = &mut self.fighters[i];
                let d = f.target_x - f.x;
                f.face = d.signum();
                let sp = if st == St::Run { 0.045 } else { 0.012 };
                f.x += f.face * hu * sp;
                if d.abs() < hu * 0.1 || t > dur {
                    if f.wall != 0.0 && f.sup == 0 {
                        // Tới tường: bắt đầu leo.
                        f.x = if f.wall > 0.0 { w - hu * 0.36 } else { hu * 0.36 };
                        f.grounded = false;
                        f.set(St::Climb, climb_dur);
                    } else {
                        f.set(St::Idle, 120);
                    }
                }
            }
            St::Meditate => {
                let f = &mut self.fighters[i];
                if t > dur {
                    f.set(St::Idle, 90);
                }
                if t % 9 == 0 {
                    let c = f.look().glow;
                    let (x, y) = (f.x + (t as f32 * 0.7).sin() * hu * 0.3, f.y - hu * 0.2);
                    self.fx.push(Fx { k: FxK::Glow { r: hu * 0.1 }, x, y, t: 0, life: 40, c });
                }
            }
            _ => {
                if t > dur {
                    let r = self.randf(0.0, 1.0);
                    let w = self.w;
                    let f_x = self.fighters[i].x;
                    // Đi trong phạm vi chỗ đang đứng.
                    let (bl, br) = match self.plats.iter().find(|p| p.key == self.fighters[i].sup) {
                        Some(p) if self.fighters[i].sup != 0 => (p.l + hu * 0.3, (p.r - hu * 0.3).max(p.l + hu * 0.3)),
                        _ => (hu, w - hu),
                    };
                    let nx = (f_x + self.randf(-4.0, 4.0) * hu).clamp(bl, br);
                    let dur_walk = self.randi(200, 500);
                    let dur_med = self.randi(300, 700);
                    let dur_idle = self.randi(120, 300);
                    if self.roam && r < 0.16 && self.jump_somewhere(i) {
                        return;
                    }
                    if self.roam && r > 0.95 && self.fighters[i].sup == 0 {
                        // Chạy ra tường gần nhất rồi leo.
                        let f = &mut self.fighters[i];
                        f.wall = if f.x > w / 2.0 { 1.0 } else { -1.0 };
                        f.target_x = if f.wall > 0.0 { w - hu * 0.36 } else { hu * 0.36 };
                        f.set(St::Run, 600);
                        return;
                    }
                    let f = &mut self.fighters[i];
                    f.wall = 0.0;
                    if r < 0.45 {
                        f.target_x = nx;
                        f.set(St::Walk, dur_walk);
                    } else if r < 0.6 {
                        f.set(St::Meditate, dur_med);
                    } else if r < 0.75 {
                        f.set(St::Shadow, 220);
                    } else if r < 0.82 {
                        f.set(St::Stretch, 120);
                    } else {
                        f.set(St::Idle, dur_idle);
                    }
                }
            }
        }
    }

    /// Nhảy parabol tới (tx, mặt đứng ở độ cao `top`).
    fn jump_to(&mut self, i: usize, tx: f32, top: f32) {
        let hu = self.hu;
        let g = GRAV * hu;
        let f = &mut self.fighters[i];
        let h = (f.y - top).max(0.0);
        let extra = hu * 0.5;
        let vy0 = -(2.0 * g * (h + extra)).sqrt();
        let drop = extra + (top - f.y).max(0.0);
        let tt = -vy0 / g + (2.0 * drop / g).sqrt();
        f.face = if tx > f.x { 1.0 } else { -1.0 };
        f.set(St::Air, 0);
        f.grounded = false;
        f.sup = 0;
        f.vy = vy0;
        f.vx = (tx - f.x) / tt;
    }

    /// Nhảy lên một cửa sổ gần đó (hoặc nhảy xuống đất nếu đang ở trên cửa sổ).
    fn jump_somewhere(&mut self, i: usize) -> bool {
        let hu = self.hu;
        let (x, y, sup) = (self.fighters[i].x, self.fighters[i].y, self.fighters[i].sup);
        let mut cands: Vec<(f32, f32)> = Vec::new();
        for p in &self.plats {
            if p.key == sup || p.r - p.l < hu * 1.2 || p.top < hu * 1.4 {
                continue;
            }
            let rise = y - p.top;
            if rise.abs() < hu * 0.4 || rise > hu * 6.0 {
                continue;
            }
            let tx = x.clamp(p.l + hu * 0.4, p.r - hu * 0.4);
            if (tx - x).abs() > hu * 6.0 {
                continue;
            }
            // Chỗ đáp không bị cửa sổ khác (nằm trên) che.
            let covered = self.plats.iter().take_while(|q| q.key != p.key).any(|q| tx >= q.l && tx <= q.r && p.top > q.top - 2.0 && p.top < q.bottom);
            if !covered {
                cands.push((tx, p.top));
            }
        }
        if sup != 0 && (cands.is_empty() || self.chance(0.4)) {
            let tx = (x + self.randf(-2.0, 2.0) * hu).clamp(hu, self.w - hu);
            let g = self.ground;
            self.jump_to(i, tx, g);
            return true;
        }
        if cands.is_empty() {
            return false;
        }
        let k = (self.rnd() % cands.len() as u64) as usize;
        let (tx, top) = cands[k];
        self.jump_to(i, tx, top);
        true
    }

    fn duel_ai(&mut self, i: usize) {
        let hu = self.hu;
        let Some(foe) = self.fighters[i].foe else { return };
        let Some(j) = self.idx(foe) else {
            self.fighters[i].foe = None;
            return;
        };
        let duel_over = self.duel.as_ref().is_none_or(|d| d.winner.is_some());
        let (st, t, dur) = (self.fighters[i].st, self.fighters[i].t, self.fighters[i].dur);
        let (fx, ex) = (self.fighters[i].x, self.fighters[j].x);
        let dist = (ex - fx).abs();
        let w = self.fighters[i].look().weapon;
        let rch = reach(w) * hu;
        match st {
            St::Down => {
                if self.fighters[i].hp <= 0.0 {
                    return;
                }
                if t > dur {
                    self.fighters[i].set(St::GetUp, 22);
                }
                return;
            }
            St::GetUp => {
                if t > dur {
                    self.fighters[i].set(St::Idle, 20);
                    self.fighters[i].invuln = 25;
                }
                return;
            }
            St::Hurt => {
                if t > dur {
                    self.fighters[i].set(St::Idle, 10);
                }
                return;
            }
            St::Launched | St::Held => return,
            St::Air => {
                // Bổ nhào xuống khi đang bay tới gần.
                return;
            }
            St::Victory => return,
            St::UltCast => {
                if t > dur {
                    self.fighters[i].set(St::Idle, 20);
                }
                return;
            }
            St::Attack(k) => {
                if t == WIND {
                    let f = &mut self.fighters[i];
                    f.vx = f.face * hu * 0.05;
                }
                if t >= WIND && t < WIND + ACTIVE && !self.fighters[i].hit_done {
                    self.try_melee(i);
                }
                if t >= WIND + ACTIVE + RECOVER {
                    let next = k < 2 && dist < rch + hu * 0.5 && self.chance(0.75) && !duel_over;
                    let f = &mut self.fighters[i];
                    if next {
                        f.combo = k + 1;
                        f.set(St::Attack(k + 1), 0);
                    } else {
                        f.combo = 0;
                        f.set(St::Idle, 12);
                        if self.chance(0.4) {
                            let f = &mut self.fighters[i];
                            f.vx = -f.face * hu * 0.08;
                        }
                    }
                }
                return;
            }
            St::Dash => {
                // Lao qua: trúng khi đi ngang đối thủ.
                if !self.fighters[i].hit_done && dist < hu * 0.5 {
                    self.fighters[i].hit_done = true;
                    let face = self.fighters[i].face;
                    let c = self.fighters[i].look().glow;
                    let (x, y) = (ex, self.fighters[j].y - hu * 0.6);
                    self.fx.push(Fx { k: FxK::Line { x1: x + face * hu * 1.6, y1: y - hu * 0.2, w: hu * 0.05 }, x: x - face * hu * 1.6, y: y + hu * 0.2, t: 0, life: 16, c });
                    self.hit(Some(i), j, 11.0, face * hu * 0.1, true, true);
                }
                if t > dur {
                    let f = &mut self.fighters[i];
                    f.vx *= 0.3;
                    f.set(St::Idle, 16);
                }
                return;
            }
            St::Skill(k) => {
                if t == 14 {
                    self.cast_skill(i, k);
                }
                if t > 30 && self.fighters[i].st == St::Skill(k) {
                    self.fighters[i].set(St::Idle, 16);
                }
                return;
            }
            St::Guard => {
                if t > dur {
                    self.fighters[i].set(St::Idle, 10);
                }
                return;
            }
            _ => {}
        }
        if duel_over {
            return;
        }
        if !self.fighters[i].grounded {
            return;
        }
        // Đứng giữa trận: quay mặt về phía đối thủ rồi quyết định.
        let face = if ex > fx { 1.0 } else { -1.0 };
        self.fighters[i].face = face;
        let intro = self.duel.as_ref().is_some_and(|d| d.t < 50);
        if intro {
            let tx = self.fighters[i].target_x;
            let f = &mut self.fighters[i];
            if (tx - f.x).abs() > hu * 0.2 {
                f.face = (tx - f.x).signum();
                f.st = St::Run;
                f.t += 0;
                f.x += f.face * hu * 0.07;
            } else {
                f.face = face;
                f.st = St::Idle;
            }
            return;
        }
        let foe_st = self.fighters[j].st;
        let foe_winding = matches!(foe_st, St::Attack(_)) && self.fighters[j].t < WIND && dist < reach(self.fighters[j].look().weapon) * hu + hu * 0.4;
        if foe_winding && self.chance(0.2) {
            self.fighters[i].set(St::Guard, 22);
            return;
        }
        // Né đạn bay tới.
        let incoming = self.projs.iter().any(|p| p.owner == foe && (p.x - fx).abs() < hu * 1.6 && (p.vx > 0.0) == (fx > p.x));
        if incoming && self.chance(0.06) {
            let f = &mut self.fighters[i];
            f.set(St::Air, 0);
            f.grounded = false;
            f.vy = -hu * 0.19;
            f.vx = face * hu * 0.03;
            return;
        }
        let en = self.fighters[i].en;
        let cd = self.fighters[i].cd;
        if en >= 100.0 && self.domain.is_none() && self.chance(0.03) {
            self.cast_ult(i);
            return;
        }
        if cd[0] == 0 && dist > hu * 1.2 && self.chance(0.025) {
            self.fighters[i].set(St::Skill(0), 40);
            return;
        }
        if cd[1] == 0 && dist > hu * 0.9 && self.chance(0.012) {
            self.fighters[i].set(St::Skill(1), 40);
            return;
        }
        if dist > rch + hu * 0.1 {
            // Đôi khi nhảy vồ tới.
            if dist > hu * 2.0 && dist < hu * 3.2 && self.chance(0.01) {
                let f = &mut self.fighters[i];
                f.set(St::Air, 0);
                f.grounded = false;
                f.vy = -hu * 0.17;
                f.vx = face * dist / 32.0;
                return;
            }
            let f = &mut self.fighters[i];
            if f.st != St::Run {
                f.set(St::Run, 999);
            }
            f.x += face * hu * 0.065;
        } else if self.fighters[i].t > 6 || self.fighters[i].st == St::Run {
            if self.chance(0.25) || self.fighters[i].st == St::Run {
                let f = &mut self.fighters[i];
                f.combo = 0;
                f.set(St::Attack(0), 0);
            } else if self.chance(0.05) {
                let f = &mut self.fighters[i];
                f.vx = -face * hu * 0.09;
            }
        }
    }

    fn update_projs(&mut self) {
        let hu = self.hu;
        let mut k = 0;
        while k < self.projs.len() {
            let p = &mut self.projs[k];
            p.t += 1;
            if p.t < 0 {
                k += 1;
                continue;
            }
            p.x += p.vx;
            p.y += p.vy;
            p.life -= 1;
            let (px, py, owner, dmg, kind, c, vx, r) = (p.x, p.y, p.owner, p.dmg, p.k, p.c, p.vx, p.r);
            let mut dead = p.life <= 0 || px < -hu || px > self.w + hu;
            if kind == PK::Quake && p.t % 5 == 0 {
                self.dust(px, self.ground, 2);
            }
            if !dead {
                let target = self.fighters.iter().position(|f| f.foe == Some(owner) || (f.id != owner && self.fighters.iter().any(|o| o.id == owner && o.foe == Some(f.id))));
                if let Some(ti) = target {
                    let t = &self.fighters[ti];
                    let (tx, ty) = (t.x, t.y - hu * 0.55);
                    let hit = (tx - px).abs() < r * 0.6 + hu * 0.2 && (ty - py).abs() < r * 0.6 + hu * 0.5;
                    let low_ok = kind != PK::Quake || t.grounded;
                    if hit && low_ok && t.invuln == 0 {
                        let ai = self.idx(owner);
                        let launch = matches!(kind, PK::Quake | PK::Orb);
                        self.hit(ai, ti, dmg, vx.signum() * hu * 0.07, launch, false);
                        if kind == PK::Orb {
                            self.ring(px, py, hu * 1.0, c, 16);
                            self.sparks(px, py, 18, c, 1.3);
                        }
                        dead = true;
                    }
                }
            }
            if dead {
                self.projs.remove(k);
            } else {
                k += 1;
            }
        }
    }

    fn update_pending(&mut self) {
        let hu = self.hu;
        let ground = self.ground;
        let mut k = 0;
        while k < self.pend.len() {
            self.pend[k].delay -= 1;
            // Bám theo mục tiêu một chút (khó né hẳn).
            if let Some(ti) = self.idx(self.pend[k].target) {
                let tx = self.fighters[ti].x;
                let p = &mut self.pend[k];
                if p.delay > 10 {
                    p.x += (tx - p.x) * 0.06;
                }
            }
            if self.pend[k].delay > 0 {
                k += 1;
                continue;
            }
            let p = self.pend.remove(k);
            let ai = self.idx(p.owner);
            match p.k {
                SkillKind::Bolt => {
                    self.bolt(p.x, 0.0, ground, p.c);
                    self.bolt(p.x + hu * 0.1, 0.0, ground, 0xFFFFFF);
                    self.ring(p.x, ground, hu * 0.9, p.c, 14);
                    self.shake = hu * 0.05;
                }
                SkillKind::Pillar => {
                    for n in 0..3 {
                        let x = p.x + (n as f32 - 1.0) * hu * 0.3;
                        let hgt = hu * (0.9 + 0.3 * (1 - (n - 1i32).abs()) as f32);
                        self.fx.push(Fx { k: FxK::Pillar { w: hu * 0.18, hgt }, x, y: ground, t: 0, life: 40, c: p.c });
                    }
                    self.dust(p.x, ground, 8);
                }
                _ => {
                    // Bàn tay bóng tối / xích túm từ dưới đất lên.
                    self.fx.push(Fx { k: FxK::Pillar { w: hu * 0.12, hgt: hu * 0.8 }, x: p.x, y: ground, t: 0, life: 30, c: p.c });
                    self.burst(p.x, ground - hu * 0.6, hu * 0.4, p.c, 12);
                }
            }
            if let Some(ti) = self.idx(p.target) {
                let t = &self.fighters[ti];
                if (t.x - p.x).abs() < hu * 0.55 && t.y > ground - hu * 1.2 {
                    let dir = ai.map(|a| if self.fighters[a].x < t.x { 1.0 } else { -1.0 }).unwrap_or(1.0);
                    let launch = p.k == SkillKind::Pillar;
                    self.hit(ai, ti, p.dmg, dir * hu * 0.04, launch, false);
                    if p.k == SkillKind::Grab {
                        // Bị túm: kéo về phía người dùng.
                        let t = &mut self.fighters[ti];
                        t.vx = -dir * hu * 0.12;
                        t.set(St::Hurt, 34);
                    }
                }
            }
        }
    }

    fn update_domain(&mut self) {
        let hu = self.hu;
        let ground = self.ground;
        let Some(d) = &mut self.domain else { return };
        d.t += 1;
        let (t, kind, c, owner, target) = (d.t, d.kind, d.c, d.owner, d.target);
        if t == 1 {
            let (cx, name) = (d.cx, d.name);
            self.text(cx, ground - hu * 3.0, "KẾT GIỚI", 2.4, 0xFFFFFF, 120);
            self.text(cx, ground - hu * 2.55, &format!("{}!", name), 3.6, lighten(c, 0.35), 120);
            self.shake = hu * 0.05;
        }
        let (Some(oi), Some(ti)) = (self.idx(owner), self.idx(target)) else {
            self.domain = None;
            return;
        };
        if self.fighters[ti].hp <= 0.0 || t > 70 + 260 {
            // Kết giới vỡ.
            let (cx, r) = (self.domain.as_ref().map(|d| d.cx).unwrap_or(0.0), self.domain.as_ref().map(|d| d.r).unwrap_or(hu));
            for _ in 0..30 {
                let x = cx + self.randf(-r, r);
                let y = ground - self.randf(0.0, r * 0.9);
                self.sparks(x, y, 1, c, 0.8);
            }
            self.domain = None;
            return;
        }
        if t > 70 && (t - 70) % 26 == 0 {
            // Đòn tất trúng trong kết giới.
            let (tx, ty) = (self.fighters[ti].x, self.fighters[ti].y - hu * 0.55);
            match kind {
                UltKind::SwordRain => {
                    for _ in 0..4 {
                        let x = tx + self.randf(-0.5, 0.5) * hu;
                        let x0 = x + self.randf(-0.3, 0.3) * hu;
                        self.fx.push(Fx { k: FxK::Line { x1: x, y1: ty + hu * 0.3, w: hu * 0.04 }, x: x0, y: ty - hu * 2.5, t: 0, life: 14, c });
                    }
                }
                UltKind::Inferno => {
                    self.fx.push(Fx { k: FxK::Pillar { w: hu * 0.45, hgt: hu * 2.0 }, x: tx, y: ground, t: 0, life: 30, c });
                }
                UltKind::Thunder => {
                    self.bolt(tx, 0.0, ground, c);
                    self.bolt(tx + hu * 0.15, 0.0, ground, 0xFFFFFF);
                }
                UltKind::Freeze => {
                    for n in 0..5 {
                        let x = tx + (n as f32 - 2.0) * hu * 0.18;
                        self.fx.push(Fx { k: FxK::Pillar { w: hu * 0.14, hgt: hu * (0.6 + 0.2 * (2 - (n - 2i32).abs()) as f32) }, x, y: ground, t: 0, life: 40, c });
                    }
                    self.fighters[ti].frozen = 20;
                }
                UltKind::Tornado => {
                    for k in 0..3 {
                        self.fx.push(Fx { k: FxK::Ring { r0: hu * 0.2, r1: hu * (0.7 + k as f32 * 0.3) }, x: tx, y: ty - k as f32 * hu * 0.4, t: 0, life: 20, c });
                    }
                }
                UltKind::Meteor => {
                    self.fx.push(Fx { k: FxK::Line { x1: tx, y1: ty, w: hu * 0.12 }, x: tx - hu * 2.0, y: ty - hu * 3.0, t: 0, life: 12, c });
                    self.ring(tx, ty, hu * 1.3, c, 18);
                }
                UltKind::Shadow => {
                    for n in 0..3 {
                        let x = tx + (n as f32 - 1.0) * hu * 0.35;
                        self.fx.push(Fx { k: FxK::Pillar { w: hu * 0.1, hgt: hu * 1.0 }, x, y: ground, t: 0, life: 26, c });
                    }
                }
                UltKind::Chains => {
                    let r = hu * 2.4;
                    for n in 0..3 {
                        let a = (n as f32 * 1.1 + t as f32 * 0.07) % std::f32::consts::PI;
                        self.fx.push(Fx { k: FxK::Line { x1: tx + a.cos() * r, y1: ty - a.sin().abs() * r, w: hu * 0.03 }, x: tx - a.cos() * r, y: ty + hu * 0.4, t: 0, life: 16, c });
                    }
                }
            }
            let dir = if self.fighters[oi].x < tx { 1.0 } else { -1.0 };
            let last = t > 70 + 230;
            self.hit(Some(oi), ti, 3.6, dir * hu * 0.02, last, false);
            self.burst(tx, ty, hu * 0.55, c, 10);
        }
    }

    fn update_duel(&mut self) {
        let hu = self.hu;
        let Some(d) = &mut self.duel else { return };
        d.t += 1;
        let (a, b) = (d.a, d.b);
        let (ia, ib) = (self.idx(a), self.idx(b));
        let (Some(ia), Some(ib)) = (ia, ib) else {
            self.end_duel_now();
            return;
        };
        if let Some(wid) = self.duel.as_ref().and_then(|d| d.winner) {
            let d = self.duel.as_mut().unwrap();
            d.end_t += 1;
            let et = d.end_t;
            let wi = if wid == a { ia } else { ib };
            if self.fighters[wi].grounded && self.fighters[wi].st != St::Victory && !matches!(self.fighters[wi].st, St::Launched | St::Down) && et > 30 {
                self.fighters[wi].set(St::Victory, 200);
            }
            if et > 260 {
                self.end_duel_now();
            }
            return;
        }
        // Hết giờ (90 giây): ai nhiều máu hơn thắng.
        let timeout = self.duel.as_ref().is_some_and(|d| d.t > 60 * 90);
        let (ha, hb) = (self.fighters[ia].hp, self.fighters[ib].hp);
        let winner = if hb <= 0.0 && ha > 0.0 || (timeout && ha >= hb) {
            Some((ia, ib))
        } else if ha <= 0.0 || timeout {
            Some((ib, ia))
        } else {
            None
        };
        if let Some((wi, li)) = winner {
            let (wid, ws, ls) = (self.fighters[wi].id, self.fighters[wi].style, self.fighters[li].style);
            if let Some(d) = &mut self.duel {
                d.winner = Some(wid);
            }
            self.domain = None;
            self.events.push(Ev::DuelEnd(ws, ls));
            let name = ROSTER[ws].name;
            let c = ROSTER[ws].look.glow;
            let x = (self.fighters[wi].x + self.fighters[li].x) / 2.0;
            self.text(x, self.ground - hu * 2.7, &format!("{} THẮNG!", name), 3.4, lighten(c, 0.4), 200);
            self.hitstop = 20;
            self.shake = hu * 0.06;
            let (lx, ly) = (self.fighters[li].x, self.fighters[li].y - hu * 0.5);
            self.ring(lx, ly, hu * 1.8, 0xFFFFFF, 24);
            self.sparks(lx, ly, 30, c, 1.6);
        }
    }

    fn update_fx(&mut self) {
        let hu = self.hu;
        for f in &mut self.fx {
            f.t += 1;
            match &mut f.k {
                FxK::Spark { vx, vy, .. } => {
                    f.x += *vx;
                    f.y += *vy;
                    *vx *= 0.9;
                    *vy = *vy * 0.9 + hu * 0.004;
                }
                FxK::Dust { vx, vy, .. } => {
                    f.x += *vx;
                    f.y += *vy;
                    *vx *= 0.92;
                    *vy *= 0.95;
                }
                FxK::Text { .. } => {
                    if f.t < 10 {
                        f.y -= hu * 0.02;
                    }
                }
                FxK::Glow { .. } => f.y -= hu * 0.012,
                _ => {}
            }
        }
        self.fx.retain(|f| f.t < f.life);
        if self.fx.len() > 600 {
            let n = self.fx.len() - 600;
            self.fx.drain(0..n);
        }
    }

    // ---------- Chuột ----------

    /// Võ sĩ dưới con trỏ (toạ độ trong sân).
    pub fn fighter_at(&self, x: f32, y: f32) -> Option<u32> {
        let hu = self.hu;
        self.fighters
            .iter()
            .rev()
            .find(|f| (f.x - x).abs() < hu * 0.4 && y > f.y - hu * 1.1 && y < f.y + hu * 0.1)
            .map(|f| f.id)
    }

    pub fn grab(&mut self, id: u32, x: f32, y: f32) {
        if let Some(i) = self.idx(id) {
            let f = &self.fighters[i];
            self.held_off = (x - f.x, y - f.y);
            self.held = Some(id);
            self.cursor = (x, y);
        }
    }

    /// Thả ra: ném theo vận tốc kéo.
    pub fn release(&mut self) {
        let Some(id) = self.held.take() else { return };
        let hu = self.hu;
        if let Some(i) = self.idx(id) {
            let f = &mut self.fighters[i];
            let lim = hu * 0.35;
            f.vx = f.vx.clamp(-lim, lim);
            f.vy = f.vy.clamp(-lim, lim);
            let fast = f.vx.hypot(f.vy) > hu * 0.12;
            f.set(if fast { St::Launched } else { St::Air }, 999);
            f.grounded = f.y >= self.ground;
            if f.grounded {
                f.set(St::Idle, 60);
            }
        }
    }

    /// Bấm nhẹ: nhảy lên + thả hào quang.
    pub fn poke(&mut self, id: u32) {
        let hu = self.hu;
        if let Some(i) = self.idx(id) {
            if self.fighters[i].foe.is_some() || !self.fighters[i].grounded {
                return;
            }
            let c = self.fighters[i].look().glow;
            let (x, y) = (self.fighters[i].x, self.fighters[i].y);
            let f = &mut self.fighters[i];
            f.set(St::Air, 0);
            f.grounded = false;
            f.vy = -hu * 0.15;
            f.vx = 0.0;
            self.ring(x, y - hu * 0.5, hu * 0.8, c, 14);
        }
    }

    pub fn command(&mut self, id: u32, what: u8) {
        let Some(i) = self.idx(id) else { return };
        if self.fighters[i].foe.is_some() || !self.fighters[i].grounded {
            return;
        }
        let f = &mut self.fighters[i];
        match what {
            0 => f.set(St::Meditate, 600),
            1 => f.set(St::Shadow, 260),
            2 => f.set(St::Wave, 90),
            _ => f.set(St::Stretch, 120),
        }
    }

    // ---------- Vẽ ----------

    pub fn render(&self, cv: &mut Canvas) {
        let hu = self.hu;
        let ground = self.ground;
        cv.shake = if self.shake > 0.3 {
            let a = self.tick as f32 * 2.3;
            (a.sin() * self.shake, a.cos() * self.shake * 0.6)
        } else {
            (0.0, 0.0)
        };
        // Kết giới: vòm tối phía sau.
        if let Some(d) = &self.domain {
            self.render_domain(cv, d);
        }
        // Võ sĩ: người xem trước, người đấu sau.
        let mut order: Vec<usize> = (0..self.fighters.len()).collect();
        order.sort_by_key(|&i| self.fighters[i].foe.is_some());
        for &i in &order {
            let f = &self.fighters[i];
            let lk = ROSTER[f.style].look;
            let j = skel::joints(&f.pose);
            let lift = if f.st == St::Meditate { -hu * (0.2 + (self.tick as f32 * 0.05).sin() * 0.04) } else { 0.0 };
            let pl = Place::new(f.x, f.y + lift, hu, f.face, &j);
            // Vệt chém.
            if f.trail.len() >= 2 {
                for (k, w) in f.trail.windows(2).enumerate() {
                    let a = (k + 1) as f32 / f.trail.len() as f32;
                    let ((_, t0), (_, t1)) = (w[0], w[1]);
                    cv.glow_line(t0.0, t0.1, t1.0, t1.1, hu * 0.12 * a, lk.glow, 0.5 * a * f.alpha);
                    cv.line(t0.0, t0.1, t1.0, t1.1, hu * 0.025 * a, lighten(lk.glow, 0.6), 0.9 * a * f.alpha);
                }
            }
            if f.frozen > 0 {
                cv.glow_disc(f.x, f.y - hu * 0.5, hu * 0.8, 0xA8ECFF, 0.5);
            }
            if f.invuln > 0 && f.foe.is_some() && self.tick % 4 < 2 && f.st != St::Dash {
                skel::draw(cv, &pl, &f.pose, &lk, f.alpha * 0.5, f.flash, self.tick);
            } else {
                skel::draw(cv, &pl, &f.pose, &lk, f.alpha, f.flash, self.tick);
            }
            // Bóng đổ.
            if f.y >= ground - 1.0 || f.st == St::Meditate {
                let sh = (1.0 - (ground - f.y) / (hu * 2.0)).clamp(0.3, 1.0);
                cv.line(f.x - hu * 0.22 * sh, ground - 1.0, f.x + hu * 0.22 * sh, ground - 1.0, hu * 0.025, 0x000000, 0.35 * f.alpha);
            }
            if self.held.is_none() || self.held != Some(f.id) {
                cv.hit_area(f.x - hu * 0.3, f.y - hu * 1.05, f.x + hu * 0.3, f.y + 1.0);
            }
        }
        // Đạn năng lượng.
        for p in &self.projs {
            if p.t < 0 {
                continue;
            }
            let dir = p.vx.signum();
            match p.k {
                PK::Wave => {
                    let (a0, a1) = if dir > 0.0 { (-1.2, 1.2) } else { (std::f32::consts::PI + 1.2, std::f32::consts::PI - 1.2) };
                    cv.arc(p.x - dir * p.r * 0.6, p.y, p.r, hu * 0.16, a1, a0, p.c, 0.7, true);
                    cv.arc(p.x - dir * p.r * 0.6, p.y, p.r, hu * 0.06, a1, a0, lighten(p.c, 0.7), 0.95, false);
                    cv.glow_line(p.x - dir * hu * 1.2, p.y, p.x - dir * hu * 0.3, p.y, hu * 0.08, p.c, 0.3);
                }
                PK::Orb => {
                    cv.glow_disc(p.x, p.y, p.r * 3.0, p.c, 0.6);
                    cv.disc(p.x, p.y, p.r, lighten(p.c, 0.6), 1.0);
                    cv.glow_line(p.x - dir * hu * 0.9, p.y, p.x, p.y, p.r * 1.2, p.c, 0.35);
                }
                PK::Shard => {
                    cv.neon(p.x - dir * hu * 0.25, p.y, p.x, p.y, hu * 0.022, lighten(p.c, 0.7), p.c, 1.0);
                }
                PK::Quake => {
                    let hgt = hu * (0.35 + (p.t as f32 * 0.6).sin().abs() * 0.15);
                    cv.glow_line(p.x, ground, p.x, ground - hgt, hu * 0.25, p.c, 0.6);
                    for k in 0..3 {
                        let x = p.x - dir * k as f32 * hu * 0.18;
                        let hh = hgt * (1.0 - k as f32 * 0.3);
                        cv.line(x - hu * 0.06, ground, x, ground - hh, hu * 0.025, lighten(p.c, 0.5), 0.9);
                        cv.line(x + hu * 0.06, ground, x, ground - hh, hu * 0.025, lighten(p.c, 0.5), 0.9);
                    }
                }
            }
        }
        // Dấu báo trước (sét / gai / bàn tay).
        for p in &self.pend {
            let a = 1.0 - p.delay as f32 / 24.0;
            cv.ring(p.x, ground - 2.0, hu * (0.5 - a * 0.2), hu * 0.03, p.c, 0.4 + a * 0.5, true);
            cv.glow_line(p.x - hu * 0.4, ground - 1.0, p.x + hu * 0.4, ground - 1.0, hu * 0.08, p.c, 0.5 * a);
        }
        // Hiệu ứng.
        for f in &self.fx {
            let life_t = f.t as f32 / f.life as f32;
            let fade = 1.0 - life_t;
            match &f.k {
                FxK::Spark { vx, vy, len } => {
                    let sp = vx.hypot(*vy).max(0.01);
                    let (dx, dy) = (vx / sp * len * fade, vy / sp * len * fade);
                    cv.glow_line(f.x - dx, f.y - dy, f.x, f.y, hu * 0.05, f.c, 0.6 * fade);
                    cv.line(f.x - dx, f.y - dy, f.x, f.y, hu * 0.012, lighten(f.c, 0.7), fade);
                }
                FxK::Ring { r0, r1 } => {
                    let r = r0 + (r1 - r0) * crate::skel::ease(life_t.sqrt());
                    cv.ring(f.x, f.y, r, hu * 0.05 * fade + 1.0, f.c, 0.8 * fade, true);
                }
                FxK::Burst { n, r, rot } => {
                    let grow = (life_t * 3.0).min(1.0);
                    for k in 0..*n {
                        let a = (k as f32 / *n as f32 + rot) * std::f32::consts::TAU + (k % 3) as f32 * 0.2;
                        let len = r * (0.6 + ((k * 7 % 5) as f32) * 0.12) * grow;
                        let (dx, dy) = (a.cos(), a.sin());
                        let x0 = f.x + dx * r * 0.15;
                        let y0 = f.y + dy * r * 0.15;
                        cv.glow_line(x0, y0, f.x + dx * len, f.y + dy * len, hu * 0.06, f.c, 0.7 * fade);
                        cv.line(x0, y0, f.x + dx * len, f.y + dy * len, hu * 0.014 * fade + 0.4, lighten(f.c, 0.75), fade);
                    }
                    cv.glow_disc(f.x, f.y, r * 0.6, lighten(f.c, 0.5), 0.8 * fade);
                }
                FxK::Text { s, size } => {
                    let sz = size * hu / 80.0;
                    let pop = if f.t < 6 { 1.0 + (6 - f.t) as f32 * 0.08 } else { 1.0 };
                    let sz = sz * pop;
                    let tw = text_width(s, sz);
                    let a = if life_t > 0.75 { (1.0 - life_t) * 4.0 } else { 1.0 };
                    cv.text(f.x - tw / 2.0, f.y, sz, s, f.c, a);
                }
                FxK::Bolt { pts } => {
                    cv.polyline(pts, hu * 0.022 * fade + 0.5, lighten(f.c, 0.7), f.c, fade);
                }
                FxK::Pillar { w, hgt } => {
                    let grow = (life_t * 5.0).min(1.0);
                    let h = hgt * grow;
                    cv.glow_line(f.x, f.y, f.x, f.y - h, w * 1.8, f.c, 0.6 * fade);
                    // Gai nhọn.
                    cv.line(f.x - w * 0.5, f.y, f.x, f.y - h, w * 0.2, lighten(f.c, 0.5), fade);
                    cv.line(f.x + w * 0.5, f.y, f.x, f.y - h, w * 0.2, lighten(f.c, 0.5), fade);
                    cv.line(f.x, f.y, f.x, f.y - h * 0.9, w * 0.25, lighten(f.c, 0.8), fade);
                }
                FxK::Glow { r } => cv.glow_disc(f.x, f.y, *r * fade, f.c, 0.6 * fade),
                FxK::Dust { r, .. } => cv.disc(f.x, f.y, r * (0.6 + life_t), 0x9090A0, 0.35 * fade),
                FxK::Line { x1, y1, w } => {
                    cv.glow_line(f.x, f.y, *x1, *y1, w * 4.0, f.c, 0.6 * fade);
                    cv.line(f.x, f.y, *x1, *y1, *w * fade + 0.5, lighten(f.c, 0.8), fade);
                }
            }
        }
        // Thanh máu khi đang đấu.
        if let Some(d) = &self.duel {
            self.render_hud(cv, d);
        }
        // Tên khi rê chuột.
        if self.names && self.duel.is_none() && self.held.is_none() {
            let (cx, cy) = self.cursor;
            if let Some(id) = self.fighter_at(cx, cy) {
                if let Some(i) = self.idx(id) {
                    let f = &self.fighters[i];
                    let s = ROSTER[f.style].name;
                    let sz = (hu / 40.0).max(1.0);
                    let tw = text_width(s, sz);
                    cv.text(f.x - tw / 2.0, f.y - hu * 1.35, sz, s, lighten(ROSTER[f.style].look.glow, 0.4), 1.0);
                }
            }
        }
    }

    fn render_domain(&self, cv: &mut Canvas, d: &Domain) {
        let hu = self.hu;
        let ground = self.ground;
        let grow = crate::skel::ease((d.t as f32 / 40.0).min(1.0));
        let r = d.r * grow;
        let bg = darken(d.c, 0.86);
        // Vòm bán nguyệt: nền tối + viền sáng.
        let cx = d.cx;
        let steps = 28;
        for k in 0..steps {
            let y0 = ground - r * k as f32 / steps as f32;
            let y1 = ground - r * (k + 1) as f32 / steps as f32;
            let yy = (ground - y0) / r.max(1.0);
            let half = r * (1.0 - yy * yy).max(0.0).sqrt();
            cv.rect(cx - half, y1, cx + half, y0, bg, 0.72);
        }
        cv.ring(cx, ground, r, hu * 0.06, d.c, 0.9, true);
        cv.ring(cx, ground, r, hu * 0.015, lighten(d.c, 0.6), 0.9, false);
        // Hoa văn riêng từng kết giới.
        let t = self.tick as f32;
        let inside = |x: f32, y: f32| ((x - cx).powi(2) + (y - ground).powi(2)).sqrt() < r * 0.96 && y < ground;
        match d.kind {
            UltKind::SwordRain => {
                for k in 0..14 {
                    let x = cx + ((k as f32 * 0.73).sin()) * r * 0.9;
                    let y = ground - r * (0.3 + (k as f32 * 1.37).cos().abs() * 0.6);
                    if inside(x, y) {
                        cv.neon(x, y - hu * 0.3, x, y + hu * 0.3, hu * 0.012, lighten(d.c, 0.6), d.c, 0.6);
                    }
                }
            }
            UltKind::Inferno => {
                for k in 0..18 {
                    let x = cx + ((k as f32 * 0.91).sin()) * r * 0.9;
                    let ph = (t * 0.04 + k as f32 * 0.3) % 1.0;
                    let y = ground - ph * r * 0.8;
                    if inside(x, y) {
                        cv.glow_disc(x, y, hu * 0.2 * (1.0 - ph), d.c, 0.5);
                    }
                }
            }
            UltKind::Thunder | UltKind::Chains => {
                for k in 0..8 {
                    let a = k as f32 / 8.0 * std::f32::consts::PI + t * 0.004;
                    let (x1, y1) = (cx + a.cos() * r * 0.95, ground - a.sin() * r * 0.95);
                    let (x2, y2) = (cx + (a + 1.3).cos() * r * 0.95, ground - (a + 1.3).sin().abs() * r * 0.95);
                    cv.glow_line(x1, y1, x2, y2, hu * 0.05, d.c, 0.35);
                    cv.line(x1, y1, x2, y2, hu * 0.008, lighten(d.c, 0.5), 0.5);
                }
            }
            UltKind::Freeze => {
                for k in 0..16 {
                    let x = cx + ((k as f32 * 0.61).sin()) * r * 0.85;
                    let y = ground - r * (0.2 + (k as f32 * 1.9).cos().abs() * 0.65);
                    if inside(x, y) {
                        for a in 0..3 {
                            let ang = a as f32 * 1.047 + t * 0.01;
                            let (dx, dy) = (ang.cos() * hu * 0.12, ang.sin() * hu * 0.12);
                            cv.line(x - dx, y - dy, x + dx, y + dy, hu * 0.01, lighten(d.c, 0.6), 0.7);
                        }
                    }
                }
            }
            UltKind::Tornado => {
                for k in 0..5 {
                    let rr = r * (0.2 + k as f32 * 0.15);
                    let a0 = t * 0.05 + k as f32;
                    cv.arc(cx, ground - r * 0.4, rr, hu * 0.05, a0, a0 + 2.0, d.c, 0.4, true);
                }
            }
            UltKind::Meteor => {
                for k in 0..20 {
                    let x = cx + ((k as f32 * 1.13).sin()) * r * 0.9;
                    let y = ground - r * (0.3 + (k as f32 * 0.77).cos().abs() * 0.6);
                    if inside(x, y) {
                        let tw = ((t * 0.1 + k as f32).sin() * 0.5 + 0.5) * 0.8;
                        cv.glow_disc(x, y, hu * 0.08, lighten(d.c, 0.5), tw);
                    }
                }
            }
            UltKind::Shadow => {
                // Những con mắt mở trong bóng tối.
                for k in 0..10 {
                    let x = cx + ((k as f32 * 0.83).sin()) * r * 0.8;
                    let y = ground - r * (0.25 + (k as f32 * 1.41).cos().abs() * 0.6);
                    if inside(x, y) {
                        let open = ((t * 0.03 + k as f32 * 0.7).sin() * 0.5 + 0.5).powf(0.5);
                        cv.line(x - hu * 0.12, y, x + hu * 0.12, y, hu * 0.03 * open + 0.3, lighten(d.c, 0.4), 0.8);
                        cv.glow_disc(x, y, hu * 0.15, d.c, 0.4 * open);
                    }
                }
            }
        }
    }

    fn render_hud(&self, cv: &mut Canvas, d: &Duel) {
        let hu = self.hu;
        let (Some(ia), Some(ib)) = (self.idx(d.a), self.idx(d.b)) else { return };
        let (fa, fb) = (&self.fighters[ia], &self.fighters[ib]);
        let (left, right) = if fa.x <= fb.x { (fa, fb) } else { (fb, fa) };
        let mid = ((left.x + right.x) / 2.0).clamp(hu * 2.6, self.w - hu * 2.6);
        let bw = hu * 2.1;
        let bh = (hu * 0.07).max(3.0);
        let top = (self.ground - hu * 3.35).max(hu * 0.3);
        let sz = (hu / 45.0).max(1.0);
        let intro = (d.t as f32 / 20.0).min(1.0);
        for (f, side) in [(left, -1.0f32), (right, 1.0)] {
            let lk = ROSTER[f.style].look;
            let x0 = mid + side * hu * 0.25;
            let x1 = x0 + side * bw * intro;
            let (l, r) = (x0.min(x1), x0.max(x1));
            // Khung + máu.
            cv.rect(l - 1.0, top - 1.0, r + 1.0, top + bh + 1.0, 0x0A0A10, 0.75);
            let hp = (f.hp / 100.0).clamp(0.0, 1.0);
            let hx = x0 + side * bw * intro * hp;
            let (hl, hr) = (x0.min(hx), x0.max(hx));
            let hc = mix(0xFF4040, 0x40FF70, hp);
            cv.rect(hl, top, hr, top + bh, hc, 0.95);
            // Linh lực.
            let ey = top + bh + 3.0;
            let en = (f.en / 100.0).clamp(0.0, 1.0);
            let ex = x0 + side * bw * intro * en;
            cv.rect(l, ey, r, ey + bh * 0.5, 0x0A0A10, 0.7);
            cv.rect(x0.min(ex), ey, x0.max(ex), ey + bh * 0.5, lk.glow, 0.95);
            if en >= 1.0 {
                cv.glow_line(l, ey + bh * 0.25, r, ey + bh * 0.25, bh * 1.5, lk.glow, 0.3 + 0.2 * (self.tick as f32 * 0.2).sin().abs());
            }
            let name = ROSTER[f.style].name;
            let tw = text_width(name, sz);
            let tx = if side < 0.0 { r - tw } else { l };
            cv.text(tx, top - sz * 7.5, sz, name, lighten(lk.glow, 0.35), intro);
        }
        cv.text(mid - text_width("VS", sz * 1.4) / 2.0, top - sz * 1.5, sz * 1.4, "VS", 0xFFFFFF, intro);
    }

}
