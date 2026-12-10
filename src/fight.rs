// Trận đấu tay đôi liên tục giữa 2 stickman nét mực: đòn nhanh, vệt chém, chớp đỏ khi trúng đòn,
// bụi khói; mỗi lần tung chiêu chọn ngẫu nhiên một kỹ năng trong kho chung.
// Không phụ thuộc Windows để có thể chạy thử / xuất video trên máy khác.

use crate::gfx::{mix, text_width, Canvas, Rgb};
use crate::skel::{self as sk, joints, weapon_tip, Pose, Weapon, FA_F, HEAD_R, SPIN, TORSO, UA_F};
use crate::skel::Place;

pub const NAMES: [&str; 2] = ["Hỏa Phong", "Lam Vũ"];
pub const SCARF: [Rgb; 2] = [0xE8322E, 0x2F8BFF];
const INK: Rgb = 0x121215;
const RIM: Rgb = 0xF2F2F2;
const GRAV: f32 = 0.0105;
pub const HP: f32 = 100.0;

// ---- Tư thế bổ sung (độ; 0 = phía trước, 90 = xuống, -90 = lên) ----
const ROUND_WIND: Pose = [-100.0, 0.0, 160.0, 120.0, 80.0, 40.0, 95.0, 90.0, -30.0, 100.0, 0.0, 0.0];
const ROUND: Pose = [-135.0, -5.0, 170.0, 150.0, 60.0, 30.0, 100.0, 92.0, -25.0, -20.0, 0.0, 0.0];
const SWEEP_WIND: Pose = [-60.0, 10.0, 120.0, 60.0, 60.0, 90.0, 150.0, 70.0, 60.0, 130.0, 0.0, 30.0];
const SWEEP: Pose = [-40.0, 10.0, 150.0, 100.0, 40.0, 80.0, 170.0, 100.0, 40.0, 20.0, 0.0, 20.0];
const KNEE_WIND: Pose = [-85.0, 0.0, -60.0, -100.0, -40.0, -100.0, 110.0, 95.0, 80.0, 100.0, 0.0, 0.0];
const KNEE: Pose = [-75.0, 5.0, 30.0, 80.0, 20.0, 70.0, 100.0, 92.0, -40.0, 95.0, 0.0, 0.0];
const AXE_UP: Pose = [-105.0, 0.0, 150.0, 130.0, 50.0, 20.0, 95.0, 90.0, -95.0, -95.0, 0.0, 0.0];
const AXE: Pose = [-60.0, 10.0, 150.0, 120.0, 40.0, 60.0, 105.0, 92.0, 50.0, 55.0, 0.0, 0.0];
const FLY_WIND: Pose = [-70.0, 10.0, 140.0, 100.0, 60.0, 0.0, 140.0, 60.0, 60.0, 120.0, 0.0, 0.0];
const FLYKICK: Pose = [-120.0, 0.0, 200.0, 170.0, -30.0, -60.0, 60.0, 150.0, 5.0, 0.0, 0.0, 0.0];
const TUCK: Pose = [-80.0, 0.0, 40.0, -40.0, 20.0, -40.0, 0.0, 120.0, -20.0, 110.0, 0.0, 0.0];
const THROW_WIND: Pose = [-100.0, -5.0, 60.0, 0.0, -150.0, -110.0, 110.0, 92.0, 70.0, 95.0, 0.0, 0.0];
const THROW: Pose = [-62.0, 5.0, 140.0, 120.0, 5.0, 10.0, 140.0, 100.0, 40.0, 95.0, 0.0, 0.0];
const BREATH_WIND: Pose = [-105.0, -10.0, -40.0, -160.0, -30.0, -150.0, 105.0, 92.0, 75.0, 92.0, 0.0, 0.0];
const BREATH: Pose = [-68.0, 15.0, 10.0, -130.0, 0.0, -140.0, 135.0, 100.0, 45.0, 95.0, 0.0, 0.0];
const PALM: Pose = [-80.0, 5.0, 20.0, -10.0, 30.0, 0.0, 130.0, 100.0, 55.0, 100.0, 0.0, 0.0];
const CLAW: Pose = [-60.0, 10.0, 60.0, -70.0, 150.0, 170.0, 140.0, 70.0, 55.0, 120.0, 0.0, 0.0];
const PUNCH: Pose = [-55.0, 5.0, 100.0, -80.0, -5.0, -5.0, 140.0, 100.0, 40.0, 95.0, 0.0, 0.0];
const SLAM: Pose = [-40.0, 20.0, 60.0, 80.0, 70.0, 90.0, 150.0, 70.0, 60.0, 120.0, 0.0, 0.0];
const HURT2: Pose = [-40.0, 20.0, 120.0, 150.0, 110.0, 140.0, 100.0, 85.0, 80.0, 95.0, 0.0, 0.0];
const THRUST_WIND: Pose = [-85.0, 0.0, 150.0, 160.0, 160.0, 180.0, 120.0, 95.0, 60.0, 100.0, 0.0, 180.0];

#[derive(Clone, Copy, PartialEq)]
enum Limb {
    HandF,
    HandB,
    FootF,
    KneeF,
    Wpn,
}

struct Mv {
    wind: Pose,
    hit: Pose,
    w: i32,
    a: i32,
    r: i32,
    limb: Limb,
    dmg: f32,
    kb: (f32, f32),
    lunge: f32,
    hop: f32,
    heavy: bool,
    launch: bool,
}

const fn mv(wind: Pose, hit: Pose, w: i32, a: i32, r: i32, limb: Limb, dmg: f32, kb: (f32, f32), lunge: f32, hop: f32, heavy: bool, launch: bool) -> Mv {
    Mv { wind, hit, w, a, r, limb, dmg, kb, lunge, hop, heavy, launch }
}

const MOVES: [Mv; 12] = [
    mv(sk::GUARD, sk::JAB, 3, 3, 7, Limb::HandF, 3.0, (0.03, 0.0), 0.05, 0.0, false, false),
    mv(sk::JAB, sk::CROSS, 3, 3, 8, Limb::HandB, 4.0, (0.04, 0.0), 0.06, 0.0, false, false),
    mv(sk::KICK_WIND, sk::KICK, 5, 4, 10, Limb::FootF, 6.0, (0.09, -0.02), 0.04, 0.0, false, false),
    mv(sk::UPPER_WIND, sk::UPPER, 5, 4, 12, Limb::HandF, 6.0, (0.03, -0.17), 0.04, 0.0, true, true),
    mv(ROUND_WIND, ROUND, 6, 4, 12, Limb::FootF, 7.0, (0.13, -0.04), 0.05, 0.0, true, false),
    mv(SWEEP_WIND, SWEEP, 5, 4, 12, Limb::FootF, 5.0, (0.02, -0.09), 0.03, 0.0, false, true),
    mv(KNEE_WIND, KNEE, 4, 3, 9, Limb::KneeF, 5.0, (0.03, -0.02), 0.05, 0.0, false, false),
    mv(AXE_UP, AXE, 7, 5, 12, Limb::FootF, 8.0, (0.05, 0.03), 0.04, 0.0, true, false),
    mv(FLY_WIND, FLYKICK, 6, 12, 10, Limb::FootF, 8.0, (0.16, -0.06), 0.2, 0.09, true, true),
    mv(sk::SLASH_WIND, sk::SLASH, 5, 4, 10, Limb::Wpn, 8.0, (0.08, -0.02), 0.06, 0.0, false, false),
    mv(sk::RISE_WIND, sk::RISE, 5, 4, 12, Limb::Wpn, 7.0, (0.03, -0.17), 0.04, 0.0, true, true),
    mv(THRUST_WIND, sk::THRUST, 6, 4, 11, Limb::Wpn, 8.0, (0.13, -0.02), 0.14, 0.0, true, false),
];
const M_FLYKICK: usize = 8;
const M_AXE: usize = 7;

/// Kỹ năng (tên tự đặt).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sk {
    Clone,
    Shuriken,
    Fireball,
    Sphere,
    Lightning,
    Wave,
    Blink,
    Quake,
    Barrage,
    Arms,
    Domain,
}

pub const SKILLS: [(Sk, &str, f32); 11] = [
    (Sk::Clone, "Ảnh Phân Thân", 35.0),
    (Sk::Shuriken, "Phi Tiêu Liên Hoàn", 15.0),
    (Sk::Fireball, "Hỏa Long Đạn", 30.0),
    (Sk::Sphere, "Bạo Xoáy Chưởng", 45.0),
    (Sk::Lightning, "Lôi Trảo", 45.0),
    (Sk::Wave, "Nguyệt Nhận", 20.0),
    (Sk::Blink, "Thuấn Ảnh Cước", 20.0),
    (Sk::Quake, "Chấn Địa Quyền", 30.0),
    (Sk::Barrage, "Bách Liên Quyền", 25.0),
    (Sk::Arms, "Triệu Binh Khí", 20.0),
    (Sk::Domain, "Kết Giới", 100.0),
];
pub const SUBST_NAME: &str = "Thế Mộc Thuật";

fn sk_name(s: Sk) -> &'static str {
    SKILLS.iter().find(|x| x.0 == s).map(|x| x.1).unwrap_or("")
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum St {
    Idle,
    Run,
    Hop,
    Jump,
    Attack,
    Skill,
    Guard,
    Hurt,
    Air,
    Down,
    GetUp,
    Held,
    Victory,
}

enum Act {
    None,
    Move(usize),
    Skill(Sk),
    Run,
    Hop,
    JumpIn,
}

type P2 = (f32, f32);

fn dist2(a: P2, b: P2) -> f32 {
    ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt()
}

fn seg_dist(p: P2, a: P2, b: P2) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let l2 = (dx * dx + dy * dy).max(1e-4);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / l2).clamp(0.0, 1.0);
    dist2(p, (a.0 + dx * t, a.1 + dy * t))
}

fn sgn(v: f32) -> f32 {
    if v >= 0.0 {
        1.0
    } else {
        -1.0
    }
}

fn run_pose(t: i32) -> Pose {
    [sk::RUN1, sk::RUN2, sk::RUN3, sk::RUN4][((t / 4) % 4) as usize]
}

/// Khung xương có lò xo (mềm, hơi vượt đích rồi về) + khăn bay.
#[derive(Clone)]
struct Body {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    face: f32,
    ground: bool,
    pose: Pose,
    vel: Pose,
    target: Pose,
    base: f32,
    scarf: [P2; 7],
    sprev: [P2; 7],
}

impl Body {
    fn new(x: f32, y: f32, face: f32) -> Body {
        Body {
            x,
            y,
            vx: 0.0,
            vy: 0.0,
            face,
            ground: true,
            pose: sk::IDLE,
            vel: [0.0; 12],
            target: sk::IDLE,
            base: joints(&sk::IDLE).lowest(),
            scarf: [(x, y); 7],
            sprev: [(x, y); 7],
        }
    }

    fn place(&self, h: f32) -> (Place, sk::Joints) {
        let j = joints(&self.pose);
        (Place { x: self.x, y: self.y, h, face: self.face, base: self.base }, j)
    }

    fn animate(&mut self, h: f32, k: f32, air: bool, tick: u64) {
        for i in 0..12 {
            let d = self.target[i] - self.pose[i];
            self.vel[i] = self.vel[i] * 0.5 + d * k;
            self.pose[i] += self.vel[i];
        }
        let j = joints(&self.pose);
        let tb = if air { 0.45 } else { j.lowest() };
        self.base += (tb - self.base) * 0.35;
        // Khăn: verlet đơn giản.
        let (pl, j) = self.place(h);
        let a = pl.pt((j.head.0 - HEAD_R * 0.75, j.head.1 - HEAD_R * 0.15));
        let seg = h * 0.07;
        if dist2(self.scarf[0], a) > h * 2.0 {
            self.scarf = [a; 7];
            self.sprev = [a; 7];
        }
        self.scarf[0] = a;
        self.sprev[0] = a;
        for i in 1..7 {
            let p = self.scarf[i];
            let pv = self.sprev[i];
            let flutter = ((tick as f32) * 0.3 + i as f32 * 0.9).sin() * h * 0.0025;
            self.sprev[i] = p;
            self.scarf[i] = (p.0 + (p.0 - pv.0) * 0.86 - self.face * h * 0.001, p.1 + (p.1 - pv.1) * 0.86 + h * 0.0022 + flutter);
        }
        for _ in 0..2 {
            for i in 1..7 {
                let (p, q) = (self.scarf[i - 1], self.scarf[i]);
                let d = dist2(p, q).max(1e-3);
                self.scarf[i] = (p.0 + (q.0 - p.0) * seg / d, p.1 + (q.1 - p.1) * seg / d);
            }
        }
    }

    fn tip(&self, h: f32, limb: Limb, wpn: Option<Weapon>) -> (P2, Option<(P2, P2)>) {
        let (pl, j) = self.place(h);
        match limb {
            Limb::HandF => (pl.pt(j.hand_f), None),
            Limb::HandB => (pl.pt(j.hand_b), None),
            Limb::FootF => (pl.pt(j.foot_f), None),
            Limb::KneeF => (pl.pt(j.knee_f), None),
            Limb::Wpn => match wpn.and_then(|w| weapon_tip(&pl, &j, &self.pose, w)) {
                Some((tail, tip)) => (tip, Some((tail, tip))),
                None => (pl.pt(j.hand_f), None),
            },
        }
    }

    /// Các đoạn thân để tính trúng đòn.
    fn segs(&self, h: f32) -> Vec<(P2, P2, f32)> {
        let (pl, j) = self.place(h);
        let p = |q| pl.pt(q);
        vec![
            (p(j.hip), p(j.neck), h * 0.05),
            (p(j.head), p(j.head), HEAD_R * h),
            (p(j.hip), p(j.knee_f), h * 0.04),
            (p(j.hip), p(j.knee_b), h * 0.04),
            (p(j.knee_f), p(j.foot_f), h * 0.035),
        ]
    }

    fn bbox(&self, h: f32) -> (f32, f32, f32, f32) {
        let (pl, j) = self.place(h);
        let pts = [j.head, j.hip, j.neck, j.foot_b, j.foot_f, j.hand_b, j.hand_f, j.knee_b, j.knee_f].map(|q| pl.pt(q));
        let mut b = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for q in pts {
            b = (b.0.min(q.0), b.1.min(q.1), b.2.max(q.0), b.3.max(q.1));
        }
        let m = h * 0.12;
        (b.0 - m, b.1 - m, b.2 + m, b.3 + m * 0.5)
    }
}

fn near(segs: &[(P2, P2, f32)], p: P2) -> f32 {
    segs.iter().map(|(a, b, r)| seg_dist(p, *a, *b) - r).fold(f32::MAX, f32::min)
}

pub struct Fighter {
    b: Body,
    pub hp: f32,
    pub en: f32,
    st: St,
    t: i32,
    k: f32,
    mv: usize,
    combo: i32,
    combo_max: i32,
    hit_done: bool,
    landed: bool,
    sk: Sk,
    sk_hit: bool,
    sub: i32,
    wpn: Option<Weapon>,
    wpn_uses: i32,
    flash: f32,
    trail: Vec<P2>,
    wtrail: Vec<(P2, P2)>,
    think: i32,
    stun: i32,
    subst_cd: i32,
    pub ko: bool,
    bounced: bool,
    spin_v: f32,
    flip: i32,
    hurt_pose: Pose,
    charge: f32,
    forced: Option<Sk>,
    jump_atk: bool,
    pub wins: u32,
}

impl Fighter {
    fn new(x: f32, y: f32, face: f32) -> Fighter {
        Fighter {
            b: Body::new(x, y, face),
            hp: HP,
            en: 30.0,
            st: St::Idle,
            t: 0,
            k: 0.25,
            mv: 0,
            combo: 0,
            combo_max: 1,
            hit_done: false,
            landed: false,
            sk: Sk::Wave,
            sk_hit: false,
            sub: 0,
            wpn: None,
            wpn_uses: 0,
            flash: 0.0,
            trail: Vec::new(),
            wtrail: Vec::new(),
            think: 40,
            stun: 0,
            subst_cd: 300,
            ko: false,
            bounced: false,
            spin_v: 0.0,
            flip: 0,
            hurt_pose: sk::HURT,
            charge: 0.0,
            forced: None,
            jump_atk: false,
            wins: 0,
        }
    }
    fn set(&mut self, st: St) {
        self.st = st;
        self.t = 0;
    }
}

struct Shadow {
    b: Body,
    owner: usize,
    t: i32,
    phase: u8,
    hit: bool,
    dead: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum PK {
    Star,
    Fire,
    Wave,
}

struct Proj {
    k: PK,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    owner: usize,
    life: i32,
    rot: f32,
    size: f32,
}

struct Ghost {
    b: Body,
    life: i32,
    max: i32,
    col: Rgb,
}

enum FxK {
    Spark { r: f32, col: Rgb, ang: f32 },
    Dust { r: f32, vx: f32 },
    Smoke { r: f32 },
    Ring { r: f32, col: Rgb },
    Log { vy: f32, rot: f32 },
    Text { s: String, size: f32, col: Rgb },
    Bolt { len: f32, seed: u32 },
    Ember { vx: f32, vy: f32, col: Rgb },
    Rock { vx: f32, vy: f32 },
    Speed { len: f32 },
    Fist { ang: f32 },
}

struct Fx {
    k: FxK,
    x: f32,
    y: f32,
    t: i32,
    life: i32,
}

fn fx(k: FxK, x: f32, y: f32, life: i32) -> Fx {
    Fx { k, x, y, t: 0, life }
}

struct Dom {
    owner: usize,
    cx: f32,
    t: i32,
}

pub struct Duel {
    pub w: f32,
    pub h: f32,
    pub hu: f32,
    floor: f32,
    pub f: [Fighter; 2],
    shadows: Vec<Shadow>,
    proj: Vec<Proj>,
    ghosts: Vec<Ghost>,
    fx: Vec<Fx>,
    rng: u64,
    pub tick: u64,
    freeze: i32,
    shake: f32,
    dom: Option<Dom>,
    ko_t: i32,
    pub paused: bool,
    /// Người thắng mỗi trận (chỉ số 0/1).
    pub events: Vec<usize>,
    held: Option<usize>,
    pub cursor: P2,
    pub names: bool,
}

impl Duel {
    pub fn new(w: f32, h: f32, hu: f32, seed: u64) -> Duel {
        let floor = h - 2.0;
        let mut d = Duel {
            w,
            h,
            hu,
            floor,
            f: [Fighter::new(w * 0.5 - hu * 1.6, floor, 1.0), Fighter::new(w * 0.5 + hu * 1.6, floor, -1.0)],
            shadows: Vec::new(),
            proj: Vec::new(),
            ghosts: Vec::new(),
            fx: Vec::new(),
            rng: seed | 1,
            tick: 0,
            freeze: 0,
            shake: 0.0,
            dom: None,
            ko_t: 0,
            paused: false,
            events: Vec::new(),
            held: None,
            cursor: (0.0, 0.0),
            names: true,
        };
        d.f[1].think = 55;
        d
    }

    pub fn resize(&mut self, w: f32, h: f32, hu: f32) {
        self.w = w;
        self.h = h;
        self.hu = hu;
        self.floor = h - 2.0;
        let lo = hu * 0.3;
        for f in self.f.iter_mut() {
            f.b.x = f.b.x.clamp(lo, (w - lo).max(lo));
            f.b.y = f.b.y.min(self.floor);
            f.b.ground = false;
        }
    }

    fn rnd(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        (x >> 40) as f32 / (1u64 << 24) as f32
    }

    fn clamp_x(&self, x: f32) -> f32 {
        let lo = self.hu * 0.3;
        x.clamp(lo, (self.w - lo).max(lo))
    }

    fn text(&mut self, s: &str, x: f32, y: f32, size: f32, col: Rgb) {
        // Tránh đè lên chữ vừa hiện.
        let mut y = y;
        while self.fx.iter().any(|e| matches!(e.k, FxK::Text { .. }) && e.t < 40 && (e.y - y).abs() < size * 6.5) {
            y -= size * 7.0;
        }
        self.fx.push(fx(FxK::Text { s: s.to_string(), size, col }, x, y, 55));
    }

    fn smoke(&mut self, x: f32, y: f32) {
        let r = self.hu * 0.16;
        self.fx.push(fx(FxK::Smoke { r }, x, y, 24));
    }

    fn ghost(&mut self, i: usize, life: i32) {
        let b = self.f[i].b.clone();
        self.ghosts.push(Ghost { b, life, max: life, col: SCARF[i] });
    }

    // ------------------------------------------------------------------ cập nhật

    pub fn update(&mut self) {
        self.tick += 1;
        self.ghosts.retain_mut(|g| {
            g.life -= 1;
            g.life > 0
        });
        if self.freeze > 0 {
            self.freeze -= 1;
            self.shake *= 0.9;
            return;
        }
        self.shake *= 0.82;
        self.update_fx();
        for i in 0..2 {
            self.step(i);
        }
        self.update_shadows();
        self.update_proj();
        self.separate();
        self.update_domain();
        self.update_ko();
    }

    fn update_ko(&mut self) {
        if self.ko_t == 0 {
            if let Some(l) = (0..2).find(|&k| self.f[k].ko) {
                self.ko_t = 1;
                let w = 1 - l;
                self.f[w].wins += 1;
                self.events.push(w);
                self.shadows.clear();
                self.proj.clear();
                self.dom = None;
            }
            return;
        }
        self.ko_t += 1;
        let l = if self.f[0].ko { 0 } else { 1 };
        let w = 1 - l;
        if self.ko_t > 60 && self.f[w].st == St::Idle {
            self.f[w].set(St::Victory);
        }
        if self.ko_t >= 240 {
            self.ko_t = 0;
            for f in self.f.iter_mut() {
                f.hp = HP;
                f.en = 25.0;
                f.ko = false;
                f.wpn = None;
                f.forced = None;
            }
            self.f[l].stun = 0;
            if self.f[w].st == St::Victory {
                self.f[w].set(St::Idle);
            }
            self.f[w].think = 40;
            self.f[l].think = 30;
        }
    }

    fn separate(&mut self) {
        let hu = self.hu;
        let [a, b] = &mut self.f;
        if a.st == St::Held || b.st == St::Held || !a.b.ground || !b.b.ground {
            return;
        }
        if matches!(a.st, St::Down) || matches!(b.st, St::Down) {
            return;
        }
        let dx = b.b.x - a.b.x;
        let min = hu * 0.32;
        if dx.abs() < min {
            let push = (min - dx.abs()) * 0.5 * sgn(dx);
            a.b.x -= push;
            b.b.x += push;
        }
        let lo = hu * 0.3;
        let hi = (self.w - lo).max(lo);
        a.b.x = a.b.x.clamp(lo, hi);
        b.b.x = b.b.x.clamp(lo, hi);
    }

    fn step(&mut self, i: usize) {
        let o = 1 - i;
        let hu = self.hu;
        let floor = self.floor;
        let rs = [self.rnd(), self.rnd(), self.rnd(), self.rnd()];
        let (ox, ost, oko) = {
            let g = &self.f[o];
            (g.b.x, g.st, g.ko)
        };
        let o_air = ost == St::Air;
        let o_down = matches!(ost, St::Down | St::GetUp);
        let bound = self.dom.as_ref().is_some_and(|d| d.owner == o && d.t > 0);
        let quiet = self.paused || self.ko_t > 0 || ost == St::Held;
        let mut act = Act::None;
        {
            let f = &mut self.f[i];
            f.t += 1;
            f.flash *= 0.6;
            if f.subst_cd > 0 {
                f.subst_cd -= 1;
            }
            if !quiet {
                f.en = (f.en + 0.05).min(100.0);
            }
            let dx = ox - f.b.x;
            let dist = dx.abs() / hu;
            let toward = sgn(dx);
            f.k = 0.24;
            match f.st {
                St::Idle => {
                    f.b.target = if self.paused || self.ko_t > 0 {
                        sk::STAND
                    } else if (f.t / 28) % 2 == 0 {
                        sk::IDLE
                    } else {
                        sk::IDLE2
                    };
                    if !f.ko {
                        f.b.face = toward;
                    }
                    f.b.vx *= 0.7;
                    if !quiet && !oko && !f.ko {
                        f.think -= if bound { 0 } else { 1 };
                        if f.think <= 0 {
                            act = decide(f, dist, o_air, o_down, rs);
                        }
                    }
                }
                St::Run => {
                    f.b.face = toward;
                    f.b.target = run_pose(f.t);
                    f.k = 0.35;
                    let sp = if bound { 0.03 } else { 0.085 };
                    f.b.vx = f.b.face * sp * hu;
                    if f.t % 10 == 0 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.04, vx: -f.b.face * hu * 0.004 }, f.b.x - f.b.face * hu * 0.1, floor, 16));
                    }
                    if dist < 0.75 || f.t > 100 || quiet || o_down {
                        f.set(St::Idle);
                        f.think = if dist < 0.75 { 0 } else { 10 };
                    }
                }
                St::Hop | St::Jump => {
                    if f.flip > 0 {
                        f.flip -= 1;
                        f.b.pose[SPIN] += f.spin_v;
                        if f.flip == 0 {
                            f.b.pose[SPIN] = 0.0;
                        }
                        f.b.target = TUCK;
                        f.b.target[SPIN] = f.b.pose[SPIN];
                        f.k = 0.4;
                    } else {
                        f.b.target = if f.st == St::Hop { TUCK } else if f.b.vy < 0.0 { sk::JUMP } else { sk::FALL };
                    }
                    if f.st == St::Jump && f.jump_atk && f.t == 12 {
                        f.jump_atk = false;
                        act = Act::Move(M_AXE);
                    }
                }
                St::Attack => {
                    let m = &MOVES[f.mv];
                    let (w, a) = (m.w, m.a);
                    if f.t <= w {
                        f.b.target = m.wind;
                        f.k = 0.5;
                    } else if f.t <= w + a {
                        f.b.target = m.hit;
                        f.k = 0.62;
                        if f.t == w + 1 {
                            f.b.vx = f.b.face * m.lunge * hu;
                            if m.hop > 0.0 {
                                f.b.vy = -m.hop * hu;
                                f.b.ground = false;
                            }
                        }
                    } else {
                        f.b.target = m.hit;
                        f.k = 0.22;
                        if f.t > w + a + m.r / 2 {
                            f.b.target = sk::IDLE;
                        }
                    }
                    if f.b.ground && f.t > w + 2 {
                        f.b.vx *= 0.8;
                    }
                    let chain_at = w + a + m.r / 3;
                    if f.t >= chain_at && f.landed && f.combo < f.combo_max && f.b.ground && !oko && !quiet {
                        act = Act::Move(next_move(f, rs));
                    } else if f.t > w + a + m.r && f.b.ground {
                        if f.wpn.is_some() && f.wpn_uses <= 0 {
                            f.wpn = None;
                            let (pl, j) = f.b.place(hu);
                            let hp = pl.pt(j.hand_f);
                            self.fx.push(fx(FxK::Smoke { r: hu * 0.12 }, hp.0, hp.1, 22));
                        }
                        f.set(St::Idle);
                        f.think = 6 + (rs[3] * 16.0) as i32;
                    }
                }
                St::Skill => {}
                St::Guard => {
                    f.b.target = sk::GUARD;
                    f.k = 0.5;
                    f.b.vx *= 0.8;
                    if f.t > f.stun {
                        f.set(St::Idle);
                        f.think = (rs[0] * 8.0) as i32;
                    }
                }
                St::Hurt => {
                    f.b.target = f.hurt_pose;
                    f.k = 0.55;
                    f.b.vx *= 0.85;
                    if f.t > f.stun {
                        f.set(St::Idle);
                        f.think = 4 + (rs[0] * 10.0) as i32;
                    }
                }
                St::Air => {
                    f.b.pose[SPIN] += f.spin_v;
                    f.b.target = sk::HURT;
                    f.b.target[SPIN] = f.b.pose[SPIN];
                    f.k = 0.3;
                    if !f.ko && f.t > 18 && f.b.vy > 0.0 && rs[0] < 0.07 {
                        // Lộn người tiếp đất.
                        f.b.pose[SPIN] = (f.b.pose[SPIN] + 180.0).rem_euclid(360.0) - 180.0;
                        f.set(St::Jump);
                        f.flip = 14;
                        f.spin_v = -f.b.pose[SPIN] / 14.0 + 360.0 / 14.0 * -sgn(f.b.vx) * f.b.face;
                        f.b.vx *= 0.5;
                    }
                }
                St::Down => {
                    f.b.target = sk::LYING;
                    f.k = 0.3;
                    f.b.vx *= 0.8;
                    if !f.ko && f.t > f.stun {
                        f.set(St::GetUp);
                    }
                }
                St::GetUp => {
                    f.b.target = if f.t < 10 { sk::KNEEL } else { sk::IDLE };
                    f.k = 0.3;
                    if f.t > 18 {
                        f.set(St::Idle);
                        f.think = 6;
                    }
                }
                St::Held => {
                    let (cx, cy) = self.cursor;
                    let (nx, ny) = (cx, cy + hu * 0.75);
                    f.b.vx = (nx - f.b.x) * 0.6 + f.b.vx * 0.4;
                    f.b.vy = (ny - f.b.y) * 0.6 + f.b.vy * 0.4;
                    f.b.x = nx;
                    f.b.y = ny;
                    f.b.target = sk::HELD;
                    f.k = 0.3;
                }
                St::Victory => {
                    f.b.target = if (f.t / 20) % 2 == 0 { sk::VICTORY } else { sk::STAND };
                    f.k = 0.2;
                    f.b.vx *= 0.7;
                }
            }

            // Vật lý.
            if f.st != St::Held {
                if !f.b.ground {
                    f.b.vy += GRAV * hu;
                }
                f.b.x += f.b.vx;
                f.b.y += f.b.vy;
                if f.b.y >= floor {
                    let was_air = !f.b.ground;
                    f.b.y = floor;
                    let vy = f.b.vy;
                    f.b.vy = 0.0;
                    f.b.ground = true;
                    if was_air {
                        match f.st {
                            St::Air => {
                                f.b.pose[SPIN] = (f.b.pose[SPIN] + 180.0).rem_euclid(360.0) - 180.0;
                                for s in [-1.0, 1.0] {
                                    self.fx.push(fx(FxK::Dust { r: hu * 0.07, vx: s * hu * 0.012 }, f.b.x, floor, 22));
                                }
                                if vy > 0.12 * hu && !f.bounced {
                                    f.bounced = true;
                                    f.b.vy = -vy * 0.35;
                                    f.b.ground = false;
                                    f.b.vx *= 0.6;
                                } else {
                                    f.set(St::Down);
                                    f.stun = 30 + (rs[1] * 40.0) as i32;
                                }
                            }
                            St::Hop | St::Jump => {
                                f.b.pose[SPIN] = 0.0;
                                f.flip = 0;
                                f.set(St::Idle);
                                f.think = 2 + (rs[1] * 8.0) as i32;
                                self.fx.push(fx(FxK::Dust { r: hu * 0.045, vx: 0.0 }, f.b.x, floor, 16));
                            }
                            St::Attack => {
                                self.fx.push(fx(FxK::Dust { r: hu * 0.05, vx: 0.0 }, f.b.x, floor, 16));
                            }
                            _ => {}
                        }
                    }
                } else {
                    f.b.ground = false;
                }
                let lo = hu * 0.3;
                let hi = (self.w - lo).max(lo);
                if f.b.x < lo || f.b.x > hi {
                    f.b.x = f.b.x.clamp(lo, hi);
                    if f.st == St::Air {
                        f.b.vx = -f.b.vx * 0.5;
                        self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: 0.0 }, f.b.x, f.b.y - hu * 0.5, 18));
                    } else {
                        f.b.vx = 0.0;
                    }
                }
            }
        }
        match act {
            Act::None => {}
            Act::Move(m) => {
                let chain = self.f[i].st == St::Attack;
                self.start_move(i, m, chain);
            }
            Act::Skill(s) => self.start_skill(i, s),
            Act::Run => self.f[i].set(St::Run),
            Act::Hop => {
                let f = &mut self.f[i];
                f.set(St::Hop);
                f.b.vx = -f.b.face * 0.1 * hu;
                f.b.vy = -0.08 * hu;
                f.b.ground = false;
            }
            Act::JumpIn => {
                let f = &mut self.f[i];
                f.set(St::Jump);
                f.b.vx = f.b.face * 0.07 * hu;
                f.b.vy = -0.17 * hu;
                f.b.ground = false;
                f.jump_atk = true;
            }
        }
        if self.f[i].st == St::Skill {
            self.skill_step(i);
        }
        if self.f[i].st == St::Attack {
            self.check_melee(i);
        }
        // Vệt chém.
        {
            let f = &mut self.f[i];
            let mut push = None;
            if f.st == St::Attack {
                let m = &MOVES[f.mv];
                if f.t >= m.w - 1 && f.t <= m.w + m.a + 2 {
                    push = Some(m.limb);
                }
            }
            if f.st == St::Skill && f.sk == Sk::Domain && f.sub > 0 && f.t - f.sub < 6 {
                push = Some(Limb::FootF);
            }
            match push {
                Some(l) => {
                    let (tip, ws) = f.b.tip(hu, l, f.wpn);
                    if let Some((tail, tp)) = ws {
                        let mid = ((tail.0 + tp.0) * 0.5, (tail.1 + tp.1) * 0.5);
                        f.wtrail.push((mid, tp));
                        if f.wtrail.len() > 6 {
                            f.wtrail.remove(0);
                        }
                    } else {
                        f.trail.push(tip);
                        if f.trail.len() > 5 {
                            f.trail.remove(0);
                        }
                    }
                }
                None => {
                    if !f.trail.is_empty() {
                        f.trail.remove(0);
                    }
                    if !f.wtrail.is_empty() {
                        f.wtrail.remove(0);
                    }
                }
            }
            let air = matches!(f.st, St::Air | St::Held) || f.flip > 0;
            let k = f.k;
            f.b.animate(hu, k, air, self.tick);
        }
    }

    fn start_move(&mut self, i: usize, m: usize, chain: bool) {
        let o = 1 - i;
        let ox = self.f[o].b.x;
        let f = &mut self.f[i];
        if !chain {
            f.combo = 0;
        } else {
            f.combo += 1;
        }
        f.set(St::Attack);
        f.mv = m;
        f.hit_done = false;
        f.landed = false;
        f.b.face = sgn(ox - f.b.x);
        if MOVES[m].limb == Limb::Wpn {
            f.wpn_uses -= 1;
        }
        if m == M_FLYKICK {
            self.ghost(i, 10);
        }
        self.react(o, MOVES[m].w);
    }

    /// Đối thủ phản ứng với đòn sắp tới: đỡ, nhảy lùi.
    fn react(&mut self, d: usize, wind: i32) {
        let r = self.rnd();
        let f = &mut self.f[d];
        if !matches!(f.st, St::Idle | St::Run) || f.ko || !f.b.ground {
            return;
        }
        if r < 0.24 {
            f.set(St::Guard);
            f.stun = 14 + wind;
        } else if r < 0.31 {
            let hu = self.hu;
            f.set(St::Hop);
            f.b.vx = -f.b.face * 0.12 * hu;
            f.b.vy = -0.08 * hu;
            f.b.ground = false;
        }
    }

    /// Đối thủ thấy phi tiêu / cầu lửa bay tới: nhảy qua hoặc đỡ.
    fn react_proj(&mut self, d: usize) {
        let r = self.rnd();
        let hu = self.hu;
        let f = &mut self.f[d];
        if !matches!(f.st, St::Idle | St::Run) || f.ko || !f.b.ground {
            return;
        }
        if r < 0.3 {
            f.set(St::Jump);
            f.b.vy = -0.17 * hu;
            f.b.vx = f.b.face * 0.05 * hu;
            f.b.ground = false;
            f.flip = 16;
            f.spin_v = -360.0 / 16.0;
        } else if r < 0.5 {
            f.set(St::Guard);
            f.stun = 40;
        }
    }

    fn start_skill(&mut self, i: usize, s: Sk) {
        let hu = self.hu;
        let cost = SKILLS.iter().find(|x| x.0 == s).map(|x| x.2).unwrap_or(0.0);
        let (x, y) = {
            let f = &mut self.f[i];
            f.en = (f.en - cost).max(0.0);
            f.set(St::Skill);
            f.sk = s;
            f.sk_hit = false;
            f.sub = 0;
            f.charge = 0.0;
            (f.b.x, f.b.y)
        };
        let col = mix(SCARF[i], 0xFFFFFF, 0.45);
        let name = sk_name(s);
        let tw = text_width(name, (hu * 0.045).max(2.0));
        self.text(name, x - tw / 2.0, y - hu * 1.55, (hu * 0.045).max(2.0), col);
    }

    fn end_skill(&mut self, i: usize) {
        let r = self.rnd();
        let f = &mut self.f[i];
        f.set(St::Idle);
        f.think = 8 + (r * 14.0) as i32;
        f.charge = 0.0;
    }

    fn skill_step(&mut self, i: usize) {
        let o = 1 - i;
        let hu = self.hu;
        let floor = self.floor;
        let r = self.rnd();
        let r2 = self.rnd();
        let (ox, oy, ost, oface) = {
            let g = &self.f[o];
            (g.b.x, g.b.y, g.st, g.b.face)
        };
        let s = self.f[i].sk;
        let t = self.f[i].t;
        let mut end = false;
        let mut react = false;
        match s {
            Sk::Clone => {
                let f = &mut self.f[i];
                f.b.target = sk::SIGN;
                f.k = 0.4;
                f.b.vx *= 0.7;
                let (x, face) = (f.b.x, f.b.face);
                if t == 18 {
                    for side in [-1.0f32, 1.0] {
                        let sx = self.clamp_x(x + side * 0.8 * hu);
                        self.smoke(sx, floor - hu * 0.45);
                        let mut b = Body::new(sx, floor, face);
                        b.pose = sk::SIGN;
                        self.shadows.push(Shadow { b, owner: i, t: 0, phase: 0, hit: false, dead: false });
                    }
                }
                if t >= 28 {
                    end = true;
                }
            }
            Sk::Shuriken => {
                let f = &mut self.f[i];
                f.b.target = if t < 8 { THROW_WIND } else { THROW };
                f.k = 0.5;
                f.b.vx *= 0.7;
                if t == 8 || (t == 18 && r < 0.6) {
                    let (pl, j) = f.b.place(hu);
                    let hand = pl.pt(j.hand_f);
                    let face = f.b.face;
                    let spd = 0.17 * hu;
                    let ty = oy - 0.55 * hu;
                    let frames = ((ox - hand.0).abs() / spd).max(4.0);
                    let vy0 = ((ty - hand.1) / frames).clamp(-0.05 * hu, 0.05 * hu);
                    for k in -1..=1 {
                        self.proj.push(Proj { k: PK::Star, x: hand.0, y: hand.1, vx: face * spd, vy: vy0 + k as f32 * 0.01 * hu, owner: i, life: 140, rot: 0.0, size: 0.085 * hu });
                    }
                    react = true;
                }
                if t >= 30 {
                    end = true;
                }
            }
            Sk::Fireball => {
                let f = &mut self.f[i];
                f.b.target = if t < 20 { BREATH_WIND } else { BREATH };
                f.k = 0.4;
                f.b.vx *= 0.7;
                let (pl, j) = f.b.place(hu);
                let mouth = pl.pt((j.head.0 + HEAD_R * 1.2, j.head.1));
                if t < 20 {
                    f.charge = t as f32 / 20.0;
                    if t % 2 == 0 {
                        self.fx.push(fx(FxK::Ember { vx: (r - 0.5) * hu * 0.02, vy: -hu * 0.01, col: 0xFF8A1E }, mouth.0, mouth.1, 18));
                    }
                }
                if t == 20 {
                    f.charge = 0.0;
                    let face = f.b.face;
                    let spd = 0.085 * hu;
                    let frames = ((ox - mouth.0).abs() / spd).max(4.0);
                    let vy0 = ((oy - 0.5 * hu - mouth.1) / frames).clamp(-0.03 * hu, 0.03 * hu);
                    self.proj.push(Proj { k: PK::Fire, x: mouth.0 + face * hu * 0.1, y: mouth.1, vx: face * spd, vy: vy0, owner: i, life: 220, rot: 0.0, size: 0.2 * hu });
                    f.b.vx = -face * 0.04 * hu;
                    self.shake = self.shake.max(hu * 0.04);
                    react = true;
                }
                if t >= 40 {
                    end = true;
                }
            }
            Sk::Sphere | Sk::Lightning => {
                let light = s == Sk::Lightning;
                let charge_t = if light { 26 } else { 34 };
                let dash_end = if light { 52 } else { 92 };
                if self.f[i].sk_hit {
                    let f = &mut self.f[i];
                    f.b.target = PUNCH;
                    f.k = 0.3;
                    f.b.vx *= 0.8;
                    if t >= f.sub + 18 {
                        end = true;
                    }
                } else if t < charge_t {
                    let f = &mut self.f[i];
                    f.b.target = if light { CLAW } else { PALM };
                    f.k = 0.35;
                    f.b.vx *= 0.7;
                    f.charge = t as f32 / charge_t as f32;
                    f.b.face = sgn(ox - f.b.x);
                    if light && t % 3 == 0 {
                        let (pl, j) = f.b.place(hu);
                        let hp = pl.pt(j.hand_f);
                        self.fx.push(fx(FxK::Bolt { len: hu * (0.25 + r * 0.25), seed: (self.tick as u32).wrapping_mul(2654435761) }, hp.0, hp.1, 5));
                    }
                } else if t < dash_end {
                    if t == charge_t {
                        react = true;
                    }
                    let f = &mut self.f[i];
                    f.charge = 1.0;
                    let mut p = if light { sk::DASH } else { run_pose(t) };
                    p[TORSO] = if light { -30.0 } else { -50.0 };
                    p[UA_F] = 5.0;
                    p[FA_F] = 0.0;
                    f.b.target = p;
                    f.k = 0.45;
                    f.b.vx = f.b.face * if light { 0.24 } else { 0.13 } * hu;
                    let (x, face) = (f.b.x, f.b.face);
                    if t % 2 == 0 {
                        self.ghost(i, if light { 12 } else { 8 });
                    }
                    if light || t % 6 == 0 {
                        self.fx.push(fx(FxK::Speed { len: hu * (0.4 + r * 0.5) }, x - face * hu * 0.3, floor - hu * (0.2 + r2 * 0.8), 8));
                    }
                    let (hand, _) = self.f[i].b.tip(hu, Limb::HandF, None);
                    let segs = self.f[o].b.segs(hu);
                    if near(&segs, hand) < hu * 0.12 {
                        let (dmg, kb) = if light { (14.0, (0.13, -0.07)) } else { (15.0, (0.22, -0.08)) };
                        let ok = self.apply_hit(i, o, face, dmg, kb, true, true, hand, true, 10);
                        if ok {
                            if light {
                                for k in 0..7 {
                                    self.fx.push(fx(FxK::Bolt { len: hu * 0.6, seed: k * 7919 + self.tick as u32 }, hand.0, hand.1, 10));
                                }
                                self.fx.push(fx(FxK::Ring { r: hu * 0.9, col: 0x9FD8FF }, hand.0, hand.1, 16));
                            } else {
                                for k in 0..4 {
                                    self.fx.push(fx(FxK::Ring { r: hu * (0.5 + k as f32 * 0.3), col: 0x5FB4FF }, hand.0, hand.1, 14 + k * 4));
                                }
                            }
                            let f = &mut self.f[i];
                            f.sk_hit = true;
                            f.sub = t;
                            f.charge = 0.0;
                        } else {
                            end = true;
                        }
                    }
                } else {
                    let (hand, _) = self.f[i].b.tip(hu, Limb::HandF, None);
                    self.smoke(hand.0, hand.1);
                    end = true;
                }
            }
            Sk::Wave => {
                let f = &mut self.f[i];
                f.b.target = if t < 9 { sk::SLASH_WIND } else { sk::SLASH };
                f.b.target[sk::WPN] = 0.0;
                f.k = 0.55;
                f.b.vx *= 0.7;
                if t == 9 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.neck);
                    let face = f.b.face;
                    self.proj.push(Proj { k: PK::Wave, x: hp.0 + face * hu * 0.3, y: hp.1 + hu * 0.05, vx: face * 0.15 * hu, vy: 0.0, owner: i, life: 120, rot: 0.0, size: 0.42 * hu });
                    react = true;
                }
                if t >= 24 {
                    end = true;
                }
            }
            Sk::Blink => {
                {
                    let f = &mut self.f[i];
                    f.b.target = sk::SIGN;
                    f.k = 0.5;
                    f.b.vx *= 0.6;
                }
                if t == 6 {
                    let (x, y) = (self.f[i].b.x, self.f[i].b.y);
                    self.ghost(i, 14);
                    self.smoke(x, y - hu * 0.45);
                    let nx = self.clamp_x(ox - oface * 0.65 * hu);
                    let f = &mut self.f[i];
                    f.b.x = nx;
                    f.b.y = floor - hu * 1.0;
                    f.b.vy = -0.03 * hu;
                    f.b.vx = 0.0;
                    f.b.ground = false;
                    f.b.face = sgn(ox - nx);
                    self.smoke(nx, floor - hu * 1.3);
                    self.start_move(i, M_AXE, false);
                }
            }
            Sk::Quake => {
                let f = &mut self.f[i];
                if t < 8 {
                    f.b.target = SWEEP_WIND;
                    f.k = 0.45;
                    f.b.vx *= 0.7;
                } else if t == 8 {
                    f.b.vy = -0.2 * hu;
                    f.b.vx = ((ox - f.b.x) / 38.0).clamp(-0.1 * hu, 0.1 * hu);
                    f.b.ground = false;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = TUCK;
                } else if !f.sk_hit {
                    f.b.target = if f.b.vy < 0.0 { TUCK } else { SLAM };
                    f.k = 0.4;
                    if f.b.ground && t > 10 {
                        f.sk_hit = true;
                        f.sub = t;
                        f.b.vx = 0.0;
                        let (x, face) = (f.b.x, f.b.face);
                        self.shake = self.shake.max(hu * 0.1);
                        self.freeze = self.freeze.max(4);
                        for k in 1..6 {
                            for s in [-1.0, 1.0] {
                                self.fx.push(fx(FxK::Dust { r: hu * (0.1 - k as f32 * 0.012), vx: s * hu * 0.01 }, x + s * k as f32 * hu * 0.28, floor, 18 + k * 3));
                            }
                        }
                        for k in 0..8 {
                            let a = k as f32 * 0.8 + r * 3.0;
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.05, vy: -hu * (0.08 + (a * 1.7).sin().abs() * 0.06) }, x + face * hu * 0.2, floor - 2.0, 40));
                        }
                        self.fx.push(fx(FxK::Ring { r: hu * 1.5, col: 0xFFD9A0 }, x, floor, 16));
                        if self.f[o].b.ground && (ox - x).abs() < 1.7 * hu && !matches!(ost, St::Down | St::GetUp) {
                            self.apply_hit(i, o, sgn(ox - x), 10.0, (0.05, -0.15), true, true, (ox, floor - hu * 0.2), true, 6);
                        }
                    }
                } else {
                    f.b.target = SLAM;
                    f.k = 0.3;
                    if t >= f.sub + 18 {
                        end = true;
                    }
                }
            }
            Sk::Barrage => {
                let f = &mut self.f[i];
                f.b.face = sgn(ox - f.b.x);
                if t <= 36 {
                    f.b.target = if (t / 3) % 2 == 0 { sk::JAB } else { sk::CROSS };
                    f.k = 0.8;
                    f.b.vx = f.b.face * 0.012 * hu;
                    let (pl, j) = f.b.place(hu);
                    let sh = pl.pt(j.neck);
                    let face = f.b.face;
                    if t % 2 == 0 {
                        self.fx.push(fx(FxK::Fist { ang: (r - 0.5) * 0.6 }, sh.0 + face * hu * (0.35 + r2 * 0.12), sh.1 + hu * (r - 0.4) * 0.3, 6));
                    }
                    if t % 4 == 0 && (ox - sh.0).abs() < 0.85 * hu && !matches!(ost, St::Down | St::GetUp | St::Air) {
                        let at = (ox - face * hu * 0.08, sh.1 + hu * (r2 - 0.5) * 0.2);
                        self.apply_hit(i, o, face, 1.3, (0.012, 0.0), false, false, at, false, 0);
                    }
                } else if t <= 50 {
                    f.b.target = PUNCH;
                    f.k = 0.7;
                    if t == 39 {
                        let (hand, _) = f.b.tip(hu, Limb::HandF, None);
                        let face = f.b.face;
                        let segs = self.f[o].b.segs(hu);
                        if near(&segs, hand) < hu * 0.25 {
                            self.apply_hit(i, o, face, 6.0, (0.15, -0.05), true, true, hand, false, 8);
                        }
                    }
                } else {
                    end = true;
                }
            }
            Sk::Arms => {
                let f = &mut self.f[i];
                f.b.target = sk::SIGN;
                f.k = 0.45;
                f.b.vx *= 0.7;
                if t == 12 {
                    f.wpn = Some([Weapon::Katana, Weapon::Spear, Weapon::Scythe, Weapon::Staff][(r * 4.0) as usize % 4]);
                    f.wpn_uses = 5;
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    self.fx.push(fx(FxK::Smoke { r: hu * 0.12 }, hp.0, hp.1, 22));
                }
                if t >= 20 {
                    end = true;
                }
            }
            Sk::Domain => {
                if t < 56 {
                    let f = &mut self.f[i];
                    f.b.target = sk::SIGN;
                    f.k = 0.3;
                    f.b.vx *= 0.7;
                    f.charge = t as f32 / 56.0;
                    if t % 8 == 0 {
                        let (x, y) = (f.b.x, f.b.y - hu * 0.5);
                        self.fx.push(fx(FxK::Ring { r: hu * 0.8, col: mix(SCARF[i], 0xFFFFFF, 0.3) }, x, y, 14));
                    }
                } else if t == 56 {
                    let cx = self.clamp_x((self.f[i].b.x + ox) / 2.0);
                    let r3 = hu * 2.8;
                    let cx = cx.clamp(r3.min(self.w / 2.0), (self.w - r3).max(self.w / 2.0));
                    self.dom = Some(Dom { owner: i, cx, t: 0 });
                    self.shake = self.shake.max(hu * 0.12);
                    self.freeze = self.freeze.max(6);
                    self.f[i].charge = 0.0;
                    let tw = text_width("KẾT GIỚI!", hu * 0.08);
                    self.text("KẾT GIỚI!", cx - tw / 2.0, floor - hu * 2.2, hu * 0.08, 0xFFFFFF);
                } else if t < 236 && self.dom.is_some() {
                    let k = (t - 56) % 18;
                    if k == 0 {
                        let side = if ((t - 56) / 18) % 2 == 0 { -1.0 } else { 1.0 };
                        self.ghost(i, 10);
                        let nx = self.clamp_x(ox + side * 0.55 * hu);
                        let pose = [sk::KICK, ROUND, PUNCH, sk::UPPER, AXE][(r * 5.0) as usize % 5];
                        let f = &mut self.f[i];
                        f.b.x = nx;
                        f.b.y = floor;
                        f.b.ground = true;
                        f.b.face = -side;
                        f.b.target = pose;
                        f.sub = t;
                    }
                    let f = &mut self.f[i];
                    f.k = 0.7;
                    if k > 8 {
                        f.b.target = sk::IDLE;
                        f.k = 0.3;
                    }
                    if k == 4 && !matches!(ost, St::Down | St::GetUp | St::Held) {
                        let face = f.b.face;
                        let at = (ox - face * hu * 0.1, oy - hu * (0.4 + r2 * 0.4));
                        self.apply_hit(i, o, face, 3.2, (0.03, 0.0), false, false, at, true, 3);
                    }
                } else {
                    if self.dom.is_some() {
                        let cx = self.dom.as_ref().map(|d| d.cx).unwrap_or(0.0);
                        self.dom = None;
                        for k in 0..10 {
                            let a = k as f32 * 0.63;
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.08, vy: -a.sin().abs() * hu * 0.12 }, cx + a.cos() * hu * 2.6, floor - a.sin().abs() * hu * 2.6, 40));
                        }
                        self.fx.push(fx(FxK::Ring { r: hu * 3.4, col: 0xFFFFFF }, cx, floor, 18));
                    }
                    self.f[i].b.target = sk::IDLE;
                    if t > 244 || t < 236 {
                        end = true;
                    }
                }
            }
        }
        if react {
            self.react_proj(o);
        }
        if end && self.f[i].st == St::Skill {
            self.end_skill(i);
        }
    }

    fn check_melee(&mut self, i: usize) {
        let hu = self.hu;
        let o = 1 - i;
        let (m, t, hit_done, wpn, face) = {
            let f = &self.f[i];
            (f.mv, f.t, f.hit_done, f.wpn, f.b.face)
        };
        let mvd = &MOVES[m];
        if hit_done || t <= mvd.w || t > mvd.w + mvd.a {
            return;
        }
        let (tip, wseg) = self.f[i].b.tip(hu, mvd.limb, wpn);
        let segs = self.f[o].b.segs(hu);
        let mut d = near(&segs, tip);
        let mut at = tip;
        if let Some((tail, tp)) = wseg {
            for k in 0..5 {
                let q = k as f32 / 4.0;
                let p = (tail.0 + (tp.0 - tail.0) * q, tail.1 + (tp.1 - tail.1) * q);
                let dd = near(&segs, p);
                if dd < d {
                    d = dd;
                    at = p;
                }
            }
        }
        if d < hu * 0.09 {
            self.f[i].hit_done = true;
            let (dmg, heavy) = if wpn.is_some() && mvd.limb == Limb::Wpn { (mvd.dmg * 1.25, true) } else { (mvd.dmg, mvd.heavy) };
            let freeze = if heavy { 6 } else { 3 };
            if self.apply_hit(i, o, face, dmg, mvd.kb, heavy, mvd.launch, at, false, freeze) {
                self.f[i].landed = true;
            }
        }
    }

    /// Trúng đòn. Trả về true nếu đòn ăn (không bị đỡ / thế thân).
    fn apply_hit(&mut self, a: usize, d: usize, dir: f32, dmg: f32, kb: (f32, f32), heavy: bool, launch: bool, at: P2, unblock: bool, freeze: i32) -> bool {
        let hu = self.hu;
        let floor = self.floor;
        let (r1, r2, r3) = (self.rnd(), self.rnd(), self.rnd());
        {
            let df = &self.f[d];
            if matches!(df.st, St::Down | St::GetUp | St::Held) || df.ko || self.ko_t > 0 {
                return false;
            }
        }
        // Thế thân: để lại khúc gỗ, hiện ra sau lưng đối thủ.
        let in_dom = self.dom.is_some();
        if !in_dom && self.f[d].subst_cd == 0 && !matches!(self.f[d].st, St::Air) && r1 < 0.14 && self.f[d].hp < 85.0 {
            let (x, y) = (self.f[d].b.x, self.f[d].b.y);
            self.smoke(x, y - hu * 0.5);
            self.fx.push(fx(FxK::Log { vy: -hu * 0.03, rot: 0.0 }, x, y - hu * 0.5, 50));
            let ax = self.f[a].b.x;
            let aface = self.f[a].b.face;
            let nx = self.clamp_x(ax - aface * 0.6 * hu);
            {
                let f = &mut self.f[d];
                f.b.x = nx;
                f.b.y = floor;
                f.b.vx = 0.0;
                f.b.vy = 0.0;
                f.b.ground = true;
                f.b.face = sgn(ax - nx);
                f.subst_cd = 700;
                f.set(St::Idle);
            }
            self.smoke(nx, floor - hu * 0.5);
            let tw = text_width(SUBST_NAME, hu * 0.045);
            self.text(SUBST_NAME, nx - tw / 2.0, floor - hu * 1.55, hu * 0.045, mix(SCARF[d], 0xFFFFFF, 0.45));
            {
                let f = &mut self.f[a];
                f.combo = f.combo_max;
                if f.st == St::Skill && matches!(f.sk, Sk::Sphere | Sk::Lightning | Sk::Barrage) {
                    f.set(St::Idle);
                    f.think = 10;
                    f.charge = 0.0;
                }
            }
            self.start_move(d, 4, false);
            return false;
        }
        // Đỡ đòn.
        let facing = (self.f[a].b.x - self.f[d].b.x) * self.f[d].b.face >= 0.0;
        if self.f[d].st == St::Guard && facing && !unblock {
            let f = &mut self.f[d];
            f.hp = (f.hp - dmg * 0.1).max(1.0);
            f.b.vx = dir * 0.06 * hu;
            f.en = (f.en + 3.0).min(100.0);
            f.stun = f.t + 8;
            self.fx.push(fx(FxK::Spark { r: hu * 0.18, col: 0xE8F0FF, ang: r2 * std::f32::consts::TAU }, at.0, at.1, 7));
            self.freeze = self.freeze.max(2);
            let af = &mut self.f[a];
            af.combo = af.combo_max;
            return false;
        }
        let crit = r3 < 0.08 && dmg >= 3.0;
        let dmg = if crit { dmg * 1.8 } else { dmg };
        let heavy = heavy || crit;
        {
            let af = &mut self.f[a];
            af.en = (af.en + 4.0).min(100.0);
        }
        if self.dom.as_ref().is_some_and(|x| x.owner == d) {
            self.dom = None;
        }
        let f = &mut self.f[d];
        f.hp -= dmg;
        f.flash = if freeze == 0 { 0.5 } else { 1.0 };
        f.en = (f.en + 3.0).min(100.0);
        f.combo = 0;
        f.charge = 0.0;
        f.trail.clear();
        f.wtrail.clear();
        f.b.face = -dir;
        f.bounced = false;
        let air = !f.b.ground;
        if f.hp <= 0.0 {
            f.hp = 0.0;
            f.ko = true;
            f.set(St::Air);
            f.b.vx = dir * 0.15 * hu;
            f.b.vy = -0.17 * hu;
            f.b.ground = false;
            f.spin_v = -dir * f.b.face * 11.0;
            self.freeze = self.freeze.max(16);
            self.shake = self.shake.max(hu * 0.14);
            let tw = text_width("K.O.", hu * 0.12);
            self.text("K.O.", at.0 - tw / 2.0, at.1 - hu * 1.0, hu * 0.12, 0xFF3B30);
        } else if launch || air {
            f.set(St::Air);
            f.b.vx = dir * kb.0 * hu;
            f.b.vy = if kb.1 < -0.01 { kb.1 * hu } else { -0.06 * hu };
            f.b.ground = false;
            f.spin_v = (8.0 + r2 * 8.0) * if r1 < 0.5 { 1.0 } else { -1.0 };
        } else {
            f.set(St::Hurt);
            f.stun = if heavy { 20 } else { 11 };
            f.b.vx = dir * kb.0 * hu;
            f.hurt_pose = if r2 < 0.5 { sk::HURT } else { HURT2 };
            // Bật đầu ngược lại tức thì cho rõ cú đánh.
            f.b.vel[TORSO] += if r2 < 0.5 { -12.0 } else { 18.0 };
        }
        self.freeze = self.freeze.max(freeze + if crit { 4 } else { 0 });
        if heavy {
            self.shake = self.shake.max(hu * 0.07);
        }
        let big = if heavy { 0.34 } else { 0.22 };
        self.fx.push(fx(FxK::Spark { r: hu * big, col: 0xFF2A1A, ang: r2 * std::f32::consts::TAU }, at.0, at.1, if heavy { 12 } else { 8 }));
        if crit {
            let tw = text_width("CHÍ MẠNG!", hu * 0.05);
            self.text("CHÍ MẠNG!", at.0 - tw / 2.0, at.1 - hu * 0.6, hu * 0.05, 0xFFD23F);
        }
        if heavy && self.f[d].b.ground {
            let x = self.f[d].b.x;
            self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: dir * hu * 0.01 }, x, floor, 18));
        }
        true
    }

    fn update_shadows(&mut self) {
        let hu = self.hu;
        let floor = self.floor;
        let tick = self.tick;
        let segs = [self.f[0].b.segs(hu), self.f[1].b.segs(hu)];
        let foes = [self.f[0].b.x, self.f[1].b.x];
        let busy = self.ko_t > 0 || self.paused;
        let mut hits = Vec::new();
        for s in self.shadows.iter_mut() {
            s.t += 1;
            let o = 1 - s.owner;
            let dx = foes[o] - s.b.x;
            let mut k = 0.4;
            match s.phase {
                0 => {
                    s.b.face = sgn(dx);
                    s.b.target = run_pose(s.t);
                    s.b.vx = s.b.face * 0.1 * hu;
                    if s.t < 6 {
                        s.b.target = sk::SIGN;
                        s.b.vx = 0.0;
                    }
                    if dx.abs() < 0.8 * hu && s.t > 6 {
                        s.phase = 1;
                        s.t = 0;
                        s.b.vy = -0.08 * hu;
                        s.b.vx = s.b.face * 0.11 * hu;
                        s.b.ground = false;
                    }
                }
                1 => {
                    s.b.target = if s.t < 4 { FLY_WIND } else { FLYKICK };
                    k = 0.6;
                    if !s.hit && s.t > 3 {
                        let (tip, _) = s.b.tip(hu, Limb::FootF, None);
                        if near(&segs[o], tip) < hu * 0.1 {
                            s.hit = true;
                            hits.push((s.owner, s.b.face, tip));
                        }
                    }
                    if s.t > 24 || (s.b.ground && s.t > 6) {
                        s.dead = true;
                    }
                }
                _ => {}
            }
            if s.t > 160 || busy {
                s.dead = true;
            }
            if !s.b.ground {
                s.b.vy += GRAV * hu;
            }
            s.b.x += s.b.vx;
            s.b.y += s.b.vy;
            if s.b.y >= floor {
                s.b.y = floor;
                s.b.vy = 0.0;
                s.b.ground = true;
            }
            s.b.animate(hu, k, false, tick);
        }
        for (owner, dir, at) in hits {
            self.apply_hit(owner, 1 - owner, dir, 4.0, (0.08, -0.05), false, false, at, false, 3);
        }
        let dead: Vec<P2> = self.shadows.iter().filter(|s| s.dead).map(|s| (s.b.x, s.b.y - hu * 0.45)).collect();
        for (x, y) in dead {
            self.smoke(x, y);
        }
        self.shadows.retain(|s| !s.dead);
    }

    fn update_proj(&mut self) {
        let hu = self.hu;
        let segs = [self.f[0].b.segs(hu), self.f[1].b.segs(hu)];
        let mut hits = Vec::new();
        let mut embers = Vec::new();
        let (w, h) = (self.w, self.h);
        for p in self.proj.iter_mut() {
            p.x += p.vx;
            p.y += p.vy;
            p.life -= 1;
            p.rot += 0.45;
            if p.k == PK::Fire && p.life % 2 == 0 {
                embers.push((p.x - p.vx * 1.5, p.y + (p.rot.sin()) * p.size * 0.3));
            }
            let o = 1 - p.owner;
            let reach = match p.k {
                PK::Star => hu * 0.06,
                PK::Fire => p.size * 0.6,
                PK::Wave => p.size * 0.45,
            };
            if near(&segs[o], (p.x, p.y)) < reach {
                hits.push((p.owner, sgn(p.vx), p.k, (p.x, p.y)));
                p.life = 0;
            }
            if p.x < -hu || p.x > w + hu || p.y < -hu || p.y > h + hu {
                p.life = 0;
            }
        }
        for (x, y) in embers {
            let r = self.rnd();
            self.fx.push(fx(FxK::Ember { vx: (r - 0.5) * hu * 0.015, vy: -hu * 0.008, col: if r < 0.5 { 0xFF6A00 } else { 0xFFC23A } }, x, y, 16));
        }
        self.proj.retain(|p| p.life > 0);
        for (owner, dir, k, at) in hits {
            let ok = match k {
                PK::Star => self.apply_hit(owner, 1 - owner, dir, 3.0, (0.03, 0.0), false, false, at, false, 1),
                PK::Fire => self.apply_hit(owner, 1 - owner, dir, 11.0, (0.12, -0.12), true, true, at, false, 8),
                PK::Wave => self.apply_hit(owner, 1 - owner, dir, 8.0, (0.1, -0.06), true, true, at, false, 6),
            };
            if k == PK::Fire {
                self.fx.push(fx(FxK::Ring { r: hu * 0.8, col: 0xFF7A1A }, at.0, at.1, 14));
                for n in 0..10 {
                    let a = n as f32 * 0.628;
                    self.fx.push(fx(FxK::Ember { vx: a.cos() * hu * 0.03, vy: a.sin() * hu * 0.03, col: 0xFF8A1E }, at.0, at.1, 20));
                }
            }
            let _ = ok;
        }
    }

    fn update_domain(&mut self) {
        if let Some(d) = self.dom.as_mut() {
            d.t += 1;
            let o = 1 - d.owner;
            let f = &mut self.f[o];
            if matches!(f.st, St::Idle | St::Run) {
                f.b.vx *= 0.5;
            }
            if self.f[d.owner].st != St::Skill {
                self.dom = None;
            }
        }
    }

    fn update_fx(&mut self) {
        let hu = self.hu;
        let floor = self.floor;
        for e in self.fx.iter_mut() {
            e.t += 1;
            match &mut e.k {
                FxK::Dust { vx, .. } => {
                    e.x += *vx;
                    *vx *= 0.9;
                    e.y -= hu * 0.002;
                }
                FxK::Log { vy, rot } => {
                    *vy += GRAV * hu;
                    e.y = (e.y + *vy).min(floor - hu * 0.05);
                    *rot += 0.12;
                }
                FxK::Ember { vx, vy, .. } => {
                    e.x += *vx;
                    e.y += *vy;
                    *vx *= 0.92;
                    *vy *= 0.92;
                }
                FxK::Rock { vx, vy } => {
                    *vy += GRAV * hu;
                    e.x += *vx;
                    e.y += *vy;
                    if e.y > floor {
                        e.y = floor;
                        *vy = -*vy * 0.3;
                        *vx *= 0.6;
                    }
                }
                FxK::Text { .. } => e.y -= hu * 0.006,
                _ => {}
            }
        }
        self.fx.retain(|e| e.t < e.life);
    }

    // ------------------------------------------------------------------ chuột

    /// Điểm giữa hai võ sĩ (để chạy thử / quay phim).
    #[allow(dead_code)]
    pub fn center(&self) -> f32 {
        (self.f[0].b.x + self.f[1].b.x) / 2.0
    }

    pub fn fighter_at(&self, x: f32, y: f32) -> Option<usize> {
        (0..2).rev().find(|&i| {
            let (x0, y0, x1, y1) = self.f[i].b.bbox(self.hu);
            x >= x0 && x <= x1 && y >= y0 && y <= y1
        })
    }

    pub fn grab(&mut self, i: usize) {
        if self.dom.as_ref().is_some_and(|d| d.owner == i) {
            self.dom = None;
        }
        let f = &mut self.f[i];
        f.set(St::Held);
        f.b.ground = false;
        f.charge = 0.0;
        f.b.pose[SPIN] = 0.0;
        self.held = Some(i);
    }

    pub fn release(&mut self) {
        if let Some(i) = self.held.take() {
            let hu = self.hu;
            let f = &mut self.f[i];
            f.set(St::Air);
            f.b.vx = f.b.vx.clamp(-0.4 * hu, 0.4 * hu);
            f.b.vy = f.b.vy.clamp(-0.4 * hu, 0.4 * hu);
            f.spin_v = f.b.vx / hu * 30.0;
            f.bounced = false;
        }
    }

    pub fn poke(&mut self, i: usize) {
        let hu = self.hu;
        let f = &mut self.f[i];
        if f.b.ground && matches!(f.st, St::Idle | St::Run | St::Victory) {
            f.set(St::Jump);
            f.b.vy = -0.17 * hu;
            f.b.ground = false;
            f.flip = 18;
            f.spin_v = -f.b.face * 20.0;
        }
    }

    pub fn force_skill(&mut self, i: usize, s: Sk) {
        let f = &mut self.f[i];
        f.forced = Some(s);
        f.en = f.en.max(SKILLS.iter().find(|x| x.0 == s).map(|x| x.2).unwrap_or(0.0));
        f.think = 0;
    }

    // ------------------------------------------------------------------ vẽ

    pub fn render(&self, cv: &mut Canvas) {
        let hu = self.hu;
        let sh = self.shake;
        cv.shake = if sh > 0.4 { ((self.tick as f32 * 2.7).sin() * sh, (self.tick as f32 * 3.9).cos() * sh * 0.5) } else { (0.0, 0.0) };
        if let Some(d) = &self.dom {
            self.draw_domain(cv, d);
        }
        for e in &self.fx {
            if matches!(e.k, FxK::Dust { .. } | FxK::Speed { .. }) {
                draw_fx(cv, e, hu);
            }
        }
        for g in &self.ghosts {
            let a = g.life as f32 / g.max as f32;
            draw_body(cv, &g.b, hu, g.col, 0.0, 0.35 * a, None, false, mix(INK, g.col, 0.35));
        }
        for s in &self.shadows {
            draw_body(cv, &s.b, hu, SCARF[s.owner], 0.0, 0.85, None, true, INK);
            if s.phase == 1 && s.t > 3 {
                let (tip, _) = s.b.tip(hu, Limb::FootF, None);
                cv.glow_disc(tip.0, tip.1, hu * 0.12, mix(SCARF[s.owner], 0xFFFFFF, 0.3), 0.5);
            }
        }
        for i in 0..2 {
            self.draw_fighter(cv, i);
        }
        for p in &self.proj {
            draw_proj(cv, p, hu);
        }
        for e in &self.fx {
            if !matches!(e.k, FxK::Dust { .. } | FxK::Speed { .. }) {
                draw_fx(cv, e, hu);
            }
        }
        // Tên khi rê chuột.
        if self.names {
            if let Some(i) = self.fighter_at(self.cursor.0, self.cursor.1) {
                let f = &self.f[i];
                let s = (hu * 0.04).max(2.0);
                let name = NAMES[i];
                let tw = text_width(name, s);
                let (_, y0, _, _) = f.b.bbox(hu);
                cv.text(f.b.x - tw / 2.0, y0 - s * 8.0, s, name, mix(SCARF[i], 0xFFFFFF, 0.4), 1.0);
            }
        }
        cv.shake = (0.0, 0.0);
        for f in &self.f {
            let (x0, y0, x1, y1) = f.b.bbox(hu);
            cv.hit_area(x0, y0, x1, y1);
        }
    }

    fn draw_fighter(&self, cv: &mut Canvas, i: usize) {
        let hu = self.hu;
        let f = &self.f[i];
        // Vệt vũ khí (lưỡi liềm xám).
        let n = f.wtrail.len();
        for k in 1..n {
            let (m0, t0) = f.wtrail[k - 1];
            let (m1, t1) = f.wtrail[k];
            let a = 0.6 * k as f32 / n as f32;
            cv.tri(m0, t0, t1, 0xC4C8CE, a);
            cv.tri(m0, t1, m1, 0xC4C8CE, a);
        }
        // Vệt tay / chân.
        let n = f.trail.len();
        let r = (hu * 0.038).max(2.0);
        for k in 1..n {
            let (p, q) = (f.trail[k - 1], f.trail[k]);
            let t = k as f32 / n as f32;
            cv.line(p.0, p.1, q.0, q.1, r * (0.6 + 1.4 * t), 0xE2E4E8, 0.55 * t);
        }
        draw_body(cv, &f.b, hu, SCARF[i], f.flash, 1.0, f.wpn, true, INK);
        // Năng lượng tụ trên tay.
        if f.st == St::Skill && f.charge > 0.0 {
            let (pl, j) = f.b.place(hu);
            let hand = pl.pt(j.hand_f);
            let c = f.charge;
            match f.sk {
                Sk::Sphere => {
                    let rr = hu * 0.17 * c.max(0.25);
                    let (hx, hy) = (hand.0 + f.b.face * rr * 0.8, hand.1);
                    cv.glow_disc(hx, hy, rr * 2.6, 0x3FA0FF, 0.75);
                    cv.disc(hx, hy, rr, 0xCFEAFF, 0.95);
                    for k in 0..3 {
                        let a0 = self.tick as f32 * 0.45 + k as f32 * 2.09;
                        cv.arc(hx, hy, rr * 0.75, rr * 0.25, a0, a0 + 1.6, 0x3F8FFF, 0.9, false);
                    }
                    cv.ring(hx, hy, rr * 1.15, (rr * 0.12).max(1.0), 0x2F7FFF, 0.8, false);
                }
                Sk::Lightning => {
                    cv.glow_disc(hand.0, hand.1, hu * 0.3 * c.max(0.3), 0x7FC8FF, 0.8);
                    let seed = (self.tick as u32).wrapping_mul(747796405);
                    for k in 0..4 {
                        let pts = bolt_pts(hand, hu * 0.3 * c.max(0.4), seed.wrapping_add(k * 911));
                        cv.polyline(&pts, (hu * 0.008).max(0.8), 0xF0FAFF, 0x6FB8FF, 0.9);
                    }
                    cv.disc(hand.0, hand.1, hu * 0.035, 0xFFFFFF, 1.0);
                }
                Sk::Fireball => {
                    let mouth = pl.pt((j.head.0 + HEAD_R * 1.2, j.head.1));
                    cv.glow_disc(mouth.0, mouth.1, hu * 0.25 * c, 0xFF6A00, 0.8);
                    cv.disc(mouth.0, mouth.1, hu * 0.05 * c, 0xFFE9A0, 1.0);
                }
                Sk::Domain => {
                    let nk = pl.pt(j.neck);
                    cv.glow_disc(nk.0, nk.1, hu * (0.5 + 0.3 * c), SCARF[i], 0.45 * c);
                }
                _ => {}
            }
        }
    }

    fn draw_domain(&self, cv: &mut Canvas, d: &Dom) {
        let hu = self.hu;
        let g = (d.t as f32 / 12.0).min(1.0);
        let r = hu * 2.8 * (0.2 + 0.8 * g);
        let cy = self.floor;
        cv.disc(d.cx, cy, r, 0x0B0B12, 0.62 * g);
        let col = mix(SCARF[d.owner], 0xFFFFFF, 0.25);
        cv.ring(d.cx, cy, r, (hu * 0.03).max(2.0), RIM, 0.95 * g, false);
        cv.ring(d.cx, cy, r * 0.97, (hu * 0.015).max(1.0), col, 0.9 * g, false);
        // Vạch ấn xoay trong kết giới.
        for k in 0..8 {
            let a = -(k as f32 / 8.0) * std::f32::consts::PI - d.t as f32 * 0.01;
            let (c, s) = (a.cos(), a.sin());
            if s > -0.05 {
                continue;
            }
            cv.line(d.cx + c * r * 0.55, cy + s * r * 0.55, d.cx + c * r * 0.9, cy + s * r * 0.9, (hu * 0.012).max(1.0), col, 0.5 * g);
        }
        cv.arc(d.cx, cy, r * 0.45, hu * 0.02, -2.8 + d.t as f32 * 0.03, -0.4 + d.t as f32 * 0.03, col, 0.5 * g, true);
    }
}

/// Icon: một võ sĩ đứng thủ thế.
pub fn draw_icon(cv: &mut Canvas, x: f32, y: f32, h: f32) {
    let mut b = Body::new(x, y, 1.0);
    b.scarf = [(x - h * 0.15, y - h * 0.8), (x - h * 0.25, y - h * 0.78), (x - h * 0.35, y - h * 0.72), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66)];
    draw_body(cv, &b, h, SCARF[0], 0.0, 1.0, None, true, INK);
}

fn decide(f: &mut Fighter, dist: f32, o_air: bool, o_down: bool, r: [f32; 4]) -> Act {
    f.think = 5 + (r[3] * 14.0) as i32;
    if let Some(s) = f.forced.take() {
        return Act::Skill(s);
    }
    if o_down {
        return if dist < 1.2 { Act::Hop } else { Act::None };
    }
    if o_air && dist < 2.2 && r[0] < 0.5 {
        return Act::Move(M_FLYKICK);
    }
    if r[0] < 0.22 {
        let opts: Vec<Sk> = SKILLS
            .iter()
            .filter(|(s, _, c)| {
                f.en >= *c
                    && match s {
                        Sk::Domain => r[1] < 0.6,
                        Sk::Arms => f.wpn.is_none(),
                        Sk::Barrage => dist < 1.3,
                        Sk::Shuriken | Sk::Fireball | Sk::Wave => dist > 1.2,
                        _ => true,
                    }
            })
            .map(|x| x.0)
            .collect();
        if !opts.is_empty() {
            return Act::Skill(opts[(r[2] * opts.len() as f32) as usize % opts.len()]);
        }
    }
    if dist > 0.95 {
        if dist > 1.5 && dist < 2.8 && r[1] < 0.2 {
            return Act::Move(M_FLYKICK);
        }
        if r[1] > 0.92 {
            return Act::JumpIn;
        }
        return Act::Run;
    }
    if dist < 0.4 && r[1] < 0.3 {
        return Act::Hop;
    }
    f.combo_max = 1 + (r[1] * 4.0) as i32;
    Act::Move(pick_move(f, r[2]))
}

fn pick_move(f: &Fighter, r: f32) -> usize {
    let set: &[usize] = if f.wpn.is_some() { &[9, 10, 11, 9, 2, 4] } else { &[0, 1, 2, 3, 4, 5, 6, 7, 0, 2] };
    set[(r * set.len() as f32) as usize % set.len()]
}

fn next_move(f: &Fighter, r: [f32; 4]) -> usize {
    let last = f.combo + 1 >= f.combo_max;
    if last {
        let fin: &[usize] = if f.wpn.is_some() { &[10, 11, 4] } else { &[3, 4, 7, 5] };
        return fin[(r[0] * fin.len() as f32) as usize % fin.len()];
    }
    match f.mv {
        0 => 1,
        1 => {
            if r[0] < 0.5 {
                2
            } else {
                6
            }
        }
        _ => pick_move(f, r[2]),
    }
}

fn bolt_pts(o: P2, len: f32, seed: u32) -> Vec<P2> {
    let mut s = seed | 1;
    let mut rnd = || {
        s ^= s << 13;
        s ^= s >> 17;
        s ^= s << 5;
        (s % 10000) as f32 / 10000.0
    };
    let a = rnd() * std::f32::consts::TAU;
    let (dx, dy) = (a.cos(), a.sin());
    let mut pts = vec![o];
    let n = 5;
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let j = (rnd() - 0.5) * len * 0.35;
        pts.push((o.0 + dx * len * t - dy * j, o.1 + dy * len * t + dx * j));
    }
    pts
}

/// Chi cong mềm qua khớp giữa (bezier bậc 2 đi qua `m`).
fn curve(cv: &mut Canvas, a: P2, m: P2, c: P2, r0: f32, r1: f32, col: Rgb, alpha: f32) {
    let q = (2.0 * m.0 - (a.0 + c.0) * 0.5, 2.0 * m.1 - (a.1 + c.1) * 0.5);
    let n = 6;
    let pt = |t: f32| {
        let u = 1.0 - t;
        (u * u * a.0 + 2.0 * u * t * q.0 + t * t * c.0, u * u * a.1 + 2.0 * u * t * q.1 + t * t * c.1)
    };
    let mut prev = a;
    for k in 1..=n {
        let t = k as f32 / n as f32;
        let p = pt(t);
        let r = r0 + (r1 - r0) * t;
        cv.line(prev.0, prev.1, p.0, p.1, r, col, alpha);
        prev = p;
    }
}

/// Vẽ stickman nét mực đặc, viền sáng mảnh để nhìn rõ trên mọi nền.
fn draw_body(cv: &mut Canvas, b: &Body, h: f32, scarf: Rgb, flash: f32, alpha: f32, wpn: Option<Weapon>, rim: bool, ink: Rgb) {
    let (pl, j) = b.place(h);
    let r = (h * 0.036).max(2.0);
    let ow = (h * 0.013).max(1.1);
    let ink = mix(ink, 0xE02020, (flash * 0.7).min(0.7));
    let p = |q: P2| pl.pt(q);
    let hd = p(j.head);
    let hr = HEAD_R * h * 1.08;
    // Khăn bay sau lưng.
    let sw = (h * 0.03).max(1.6);
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        for k in 1..b.scarf.len() {
            let t = k as f32 / b.scarf.len() as f32;
            let w = sw * (1.0 - t * 0.6);
            let (a, c) = (b.scarf[k - 1], b.scarf[k]);
            if pass == 0 {
                cv.line(a.0, a.1, c.0, c.1, w + ow, RIM, alpha * 0.9);
            } else {
                cv.line(a.0, a.1, c.0, c.1, w, scarf, alpha);
            }
        }
    }
    let back = [(j.neck, j.elbow_b, j.hand_b, 0.9), (j.hip, j.knee_b, j.foot_b, 1.0)];
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        let (add, col) = if pass == 0 { (ow, RIM) } else { (0.0, mix(ink, 0x3A3A44, 0.25)) };
        for (a, m, c, s) in back {
            curve(cv, p(a), p(m), p(c), r * s * 1.05 + add, r * s * 0.85 + add, col, alpha);
        }
    }
    let front = [(j.hip, j.knee_f, j.foot_f, 1.0), (j.neck, j.elbow_f, j.hand_f, 0.9)];
    let wgeo = wpn.and_then(|w| weapon_tip(&pl, &j, &b.pose, w).map(|g| (w, g)));
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        let (add, col) = if pass == 0 { (ow, RIM) } else { (0.0, ink) };
        let (hp, nk) = (p(j.hip), p(j.neck));
        cv.line(hp.0, hp.1, nk.0, nk.1, r * 1.15 + add, col, alpha);
        cv.line(nk.0, nk.1, hd.0, hd.1, r * 0.8 + add, col, alpha);
        cv.disc(hd.0, hd.1, hr + add, col, alpha);
        if let Some((w, (tail, tip))) = wgeo {
            let rw = r * 0.45 + add;
            cv.line(tail.0, tail.1, tip.0, tip.1, rw, col, alpha);
            let ang = (b.pose[sk::WPN] + b.pose[SPIN]).to_radians();
            let (dx, dy) = (ang.cos() * b.face, ang.sin());
            let (nx, ny) = (-dy, dx);
            match w {
                Weapon::Spear => {
                    let l = h * 0.13;
                    let base = (tip.0 - dx * l * 0.2, tip.1 - dy * l * 0.2);
                    let wd = h * 0.035 + add;
                    cv.tri((base.0 + nx * wd, base.1 + ny * wd), (base.0 - nx * wd, base.1 - ny * wd), (tip.0 + dx * (l + add), tip.1 + dy * (l + add)), col, alpha);
                }
                Weapon::Scythe => {
                    let s = if b.face > 0.0 { 1.0 } else { -1.0 };
                    let mut prev = tip;
                    for k in 1..=6 {
                        let t = k as f32 / 6.0;
                        let q = (tip.0 + nx * s * h * 0.3 * t - dx * h * 0.13 * t * t, tip.1 + ny * s * h * 0.3 * t - dy * h * 0.13 * t * t);
                        cv.line(prev.0, prev.1, q.0, q.1, r * (0.9 - t * 0.6) + add, col, alpha);
                        prev = q;
                    }
                }
                Weapon::Katana => {
                    let hf = p(j.hand_f);
                    cv.line(hf.0 - nx * h * 0.04, hf.1 - ny * h * 0.04, hf.0 + nx * h * 0.04, hf.1 + ny * h * 0.04, r * 0.4 + add, col, alpha);
                    if pass == 1 {
                        // Lưỡi kiếm sáng.
                        let mid = ((hf.0 + tip.0) * 0.5, (hf.1 + tip.1) * 0.5);
                        cv.line(mid.0, mid.1, tip.0, tip.1, r * 0.2, 0xD8DDE4, alpha);
                    }
                }
                _ => {}
            }
        }
        for (a, m, c, s) in front {
            curve(cv, p(a), p(m), p(c), r * s * 1.05 + add, r * s * 0.85 + add, col, alpha);
        }
    }
    // Băng đô.
    let (ux, uy) = {
        let nk = p(j.neck);
        let (dx, dy) = (hd.0 - nk.0, hd.1 - nk.1);
        let l = (dx * dx + dy * dy).sqrt().max(1e-3);
        (dx / l, dy / l)
    };
    let (nx, ny) = (-uy, ux);
    let c = (hd.0 + ux * hr * 0.2, hd.1 + uy * hr * 0.2);
    cv.line(c.0 - nx * hr * 0.92, c.1 - ny * hr * 0.92, c.0 + nx * hr * 0.92, c.1 + ny * hr * 0.92, (hr * 0.2).max(1.0), scarf, alpha);
}

fn draw_proj(cv: &mut Canvas, p: &Proj, hu: f32) {
    match p.k {
        PK::Star => {
            let s = p.size;
            let r = (s * 0.2).max(1.2);
            for pass in 0..2 {
                let (add, col) = if pass == 0 { ((hu * 0.012).max(1.0), RIM) } else { (0.0, INK) };
                for k in 0..4 {
                    let a = p.rot + k as f32 * std::f32::consts::FRAC_PI_2;
                    cv.line(p.x, p.y, p.x + a.cos() * s, p.y + a.sin() * s, r * (1.0 - 0.3 * pass as f32) + add, col, 1.0);
                }
            }
            cv.line(p.x - p.vx * 2.0, p.y - p.vy * 2.0, p.x - p.vx * 0.5, p.y - p.vy * 0.5, r * 0.5, 0xE0E0E0, 0.5);
        }
        PK::Fire => {
            let s = p.size;
            let wob = (p.rot * 1.3).sin() * s * 0.08;
            cv.glow_disc(p.x - p.vx * 1.5, p.y, s * 1.7, 0xFF3A00, 0.55);
            cv.glow_disc(p.x, p.y, s * 1.5, 0xFF6A00, 0.85);
            cv.disc(p.x, p.y, s * 0.62 + wob, 0xFF9A1E, 0.95);
            cv.disc(p.x + p.vx * 0.3, p.y, s * 0.36, 0xFFF0B0, 1.0);
        }
        PK::Wave => {
            let s = p.size;
            let (a0, a1) = if p.vx > 0.0 { (-1.15, 1.15) } else { (std::f32::consts::PI + 1.15, std::f32::consts::PI - 1.15) };
            let cx = p.x - sgn(p.vx) * s * 0.55;
            cv.arc(cx, p.y, s, s * 0.32, a0, a1, 0x9FD0FF, 0.7, true);
            cv.arc(cx, p.y, s, s * 0.2, a0, a1, 0xFFFFFF, 0.95, false);
        }
    }
}

fn draw_fx(cv: &mut Canvas, e: &Fx, hu: f32) {
    let k = e.t as f32 / e.life as f32;
    let fade = 1.0 - k;
    let ow = (hu * 0.012).max(1.0);
    match &e.k {
        FxK::Spark { r, col, ang } => {
            let rr = r * (0.7 + 0.5 * k);
            cv.glow_disc(e.x, e.y, rr * 1.6, *col, 0.95 * fade);
            cv.disc(e.x, e.y, (rr * 0.5 * fade).max(0.5), *col, 0.8 * fade);
            cv.disc(e.x, e.y, (rr * 0.3 * fade).max(0.5), 0xFFF2EE, fade);
            for s in 0..6 {
                let a = ang + s as f32 * 1.047 + (s as f32 * 2.3).sin() * 0.3;
                let (c, sn) = (a.cos(), a.sin());
                let l0 = rr * (0.25 + 0.6 * k);
                let l1 = rr * (0.7 + 0.9 * k) * (0.7 + 0.3 * ((s * 7 % 5) as f32 / 4.0));
                cv.line(e.x + c * l0, e.y + sn * l0, e.x + c * l1, e.y + sn * l1, (rr * 0.06).max(0.8), *col, fade);
            }
        }
        FxK::Dust { r, .. } | FxK::Smoke { r } => {
            let smoke = matches!(e.k, FxK::Smoke { .. });
            let rr = r * (0.6 + 0.9 * k.sqrt());
            let n = if smoke { 6 } else { 3 };
            let fill = if smoke { 0xD8D8DC } else { 0xF4F4F4 };
            for pass in 0..2 {
                for q in 0..n {
                    let a = q as f32 * std::f32::consts::TAU / n as f32 + 0.4;
                    let spread = if smoke { rr * 0.7 } else { rr * 0.9 };
                    let (x, y) = (e.x + a.cos() * spread, e.y - rr * 0.5 + a.sin() * spread * if smoke { 1.0 } else { 0.35 });
                    let lr = rr * if smoke { 0.65 } else { 0.55 } * (1.0 - 0.2 * ((q % 2) as f32));
                    if pass == 0 {
                        cv.disc(x, y, lr + ow, INK, 0.85 * fade);
                    } else {
                        cv.disc(x, y, lr, fill, 0.95 * fade);
                    }
                }
            }
        }
        FxK::Ring { r, col } => {
            let rr = r * (0.2 + 0.8 * k.sqrt());
            cv.ring(e.x, e.y, rr, (hu * 0.03 * fade).max(1.0), *col, 0.9 * fade, true);
            cv.ring(e.x, e.y, rr, (hu * 0.012 * fade).max(0.8), 0xFFFFFF, 0.8 * fade, false);
        }
        FxK::Log { rot, .. } => {
            let l = hu * 0.28;
            let (c, s) = ((rot + 1.4).cos(), (rot + 1.4).sin());
            let a = (e.x - c * l, e.y - s * l);
            let b = (e.x + c * l, e.y + s * l);
            let al = if k > 0.7 { (1.0 - k) / 0.3 } else { 1.0 };
            cv.line(a.0, a.1, b.0, b.1, hu * 0.09 + ow, INK, al);
            cv.line(a.0, a.1, b.0, b.1, hu * 0.09, 0x9A6432, al);
            for t in [0.3f32, 0.65] {
                let m = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                cv.line(m.0 - s * hu * 0.08, m.1 + c * hu * 0.08, m.0 + s * hu * 0.08, m.1 - c * hu * 0.08, ow * 0.7, 0x5A3A1C, al);
            }
            cv.disc(b.0, b.1, hu * 0.08, 0xC89A5E, al);
            cv.ring(b.0, b.1, hu * 0.04, ow * 0.7, 0x5A3A1C, al, false);
        }
        FxK::Text { s, size, col } => {
            let a = if k > 0.7 { (1.0 - k) / 0.3 } else { 1.0 };
            cv.text(e.x, e.y, *size, s, *col, a);
        }
        FxK::Bolt { len, seed } => {
            let pts = bolt_pts((e.x, e.y), *len, seed.wrapping_add(e.t as u32 * 31));
            cv.polyline(&pts, (hu * 0.01).max(0.8), 0xF4FBFF, 0x6FB8FF, fade);
        }
        FxK::Ember { col, .. } => {
            cv.glow_disc(e.x, e.y, hu * 0.07 * fade + 1.0, *col, 0.8 * fade);
        }
        FxK::Rock { .. } => {
            let rr = hu * 0.035 * (1.0 - k * 0.5);
            cv.disc(e.x, e.y, rr + ow, RIM, fade);
            cv.disc(e.x, e.y, rr, INK, fade);
        }
        FxK::Speed { len } => {
            cv.line(e.x - len * 0.5, e.y, e.x + len * 0.5, e.y, (hu * 0.008).max(0.8), 0xD0D4DA, 0.75 * fade);
        }
        FxK::Fist { ang } => {
            let rr = hu * 0.05;
            cv.line(e.x - ang.cos() * rr * 2.5, e.y - ang.sin() * rr * 2.5, e.x, e.y, rr * 0.8, 0xE4E6EA, 0.5 * fade);
            cv.disc(e.x, e.y, rr + ow, RIM, 0.8 * fade);
            cv.disc(e.x, e.y, rr, INK, 0.8 * fade);
        }
    }
}
