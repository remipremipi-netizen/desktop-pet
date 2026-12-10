// Bộ xương stickman: tư thế = các góc khớp (độ), nội suy mượt giữa các khung khoá.
// Góc tuyệt đối khi nhìn sang phải: 0 = phía trước, 90 = xuống, -90 = lên, 180 = phía sau.

use crate::gfx::{darken, lighten, Canvas, Rgb};

/// Chỉ số trong mảng tư thế.
pub const TORSO: usize = 0;
pub const TILT: usize = 1;
pub const UA_B: usize = 2;
pub const FA_B: usize = 3;
pub const UA_F: usize = 4;
pub const FA_F: usize = 5;
pub const TH_B: usize = 6;
pub const SH_B: usize = 7;
pub const TH_F: usize = 8;
pub const SH_F: usize = 9;
/// Xoay cả người quanh hông (lộn nhào, nằm).
pub const SPIN: usize = 10;
/// Góc vũ khí cầm ở tay trước.
pub const WPN: usize = 11;

pub type Pose = [f32; 12];

// Độ dài (theo chiều cao H).
const L_TORSO: f32 = 0.30;
const L_NECK: f32 = 0.05;
pub const HEAD_R: f32 = 0.095;
const L_UA: f32 = 0.17;
const L_FA: f32 = 0.16;
const L_TH: f32 = 0.22;
const L_SH: f32 = 0.23;

pub const IDLE: Pose = [-78.0, 0.0, 70.0, -60.0, 35.0, -35.0, 118.0, 95.0, 65.0, 100.0, 0.0, -50.0];
pub const IDLE2: Pose = [-80.0, 2.0, 75.0, -55.0, 40.0, -30.0, 116.0, 96.0, 67.0, 101.0, 0.0, -45.0];
pub const STAND: Pose = [-90.0, 0.0, 95.0, 92.0, 85.0, 88.0, 95.0, 90.0, 85.0, 90.0, 0.0, 70.0];
pub const RUN1: Pose = [-62.0, 5.0, 40.0, -30.0, 140.0, 70.0, 145.0, 175.0, 25.0, 95.0, 0.0, 150.0];
pub const RUN2: Pose = [-64.0, 5.0, 95.0, 40.0, 95.0, 35.0, 95.0, 150.0, 80.0, 115.0, 0.0, 120.0];
pub const RUN3: Pose = [-62.0, 5.0, 140.0, 70.0, 40.0, -30.0, 25.0, 95.0, 145.0, 175.0, 0.0, -30.0];
pub const RUN4: Pose = [-64.0, 5.0, 95.0, 35.0, 95.0, 40.0, 80.0, 115.0, 95.0, 150.0, 0.0, 120.0];
pub const WALK1: Pose = [-86.0, 0.0, 80.0, 70.0, 105.0, 100.0, 105.0, 100.0, 72.0, 92.0, 0.0, 80.0];
pub const WALK2: Pose = [-87.0, 0.0, 92.0, 85.0, 90.0, 85.0, 90.0, 110.0, 88.0, 92.0, 0.0, 80.0];
pub const WALK3: Pose = [-86.0, 0.0, 105.0, 100.0, 78.0, 72.0, 72.0, 92.0, 105.0, 100.0, 0.0, 80.0];
pub const WALK4: Pose = [-87.0, 0.0, 90.0, 85.0, 92.0, 85.0, 88.0, 92.0, 90.0, 110.0, 0.0, 80.0];
pub const JUMP: Pose = [-80.0, -5.0, 200.0, 150.0, -40.0, -80.0, 70.0, 150.0, 20.0, 110.0, 0.0, -60.0];
pub const FALL: Pose = [-85.0, 0.0, 190.0, 160.0, -10.0, 20.0, 110.0, 120.0, 70.0, 100.0, 0.0, 10.0];
pub const JAB: Pose = [-70.0, 0.0, 100.0, -80.0, 2.0, 0.0, 130.0, 100.0, 50.0, 95.0, 0.0, 0.0];
pub const CROSS: Pose = [-58.0, 5.0, 0.0, 0.0, 100.0, -60.0, 135.0, 105.0, 45.0, 95.0, 0.0, -60.0];
pub const KICK_WIND: Pose = [-100.0, 0.0, 150.0, 110.0, 120.0, 150.0, 95.0, 90.0, 20.0, 150.0, 0.0, 120.0];
pub const KICK: Pose = [-125.0, -5.0, 165.0, 120.0, 130.0, 170.0, 95.0, 90.0, -8.0, -5.0, 0.0, 130.0];
pub const UPPER_WIND: Pose = [-60.0, 5.0, 100.0, -70.0, 120.0, 60.0, 130.0, 110.0, 40.0, 120.0, 0.0, 120.0];
pub const UPPER: Pose = [-98.0, -10.0, 120.0, 150.0, -60.0, -95.0, 110.0, 110.0, 80.0, 90.0, 0.0, -100.0];
pub const SLASH_WIND: Pose = [-80.0, 0.0, 110.0, 60.0, -120.0, -150.0, 120.0, 95.0, 60.0, 100.0, 0.0, -165.0];
pub const SLASH: Pose = [-55.0, 5.0, 150.0, 120.0, 30.0, 40.0, 135.0, 100.0, 45.0, 100.0, 0.0, 55.0];
pub const RISE_WIND: Pose = [-60.0, 5.0, 120.0, 80.0, 100.0, 120.0, 125.0, 100.0, 50.0, 110.0, 0.0, 150.0];
pub const RISE: Pose = [-100.0, -8.0, 140.0, 160.0, -50.0, -70.0, 110.0, 105.0, 75.0, 90.0, 0.0, -75.0];
pub const THRUST: Pose = [-60.0, 0.0, 150.0, 160.0, 0.0, 0.0, 140.0, 105.0, 40.0, 90.0, 0.0, 0.0];
pub const HURT: Pose = [-112.0, -20.0, 160.0, 210.0, 200.0, 230.0, 80.0, 85.0, 100.0, 105.0, 0.0, -120.0];
pub const LYING: Pose = [-90.0, 0.0, 70.0, 100.0, 110.0, 80.0, 92.0, 88.0, 85.0, 95.0, -90.0, 90.0];
pub const KNEEL: Pose = [-70.0, 10.0, 100.0, 90.0, 70.0, 95.0, 160.0, 90.0, 10.0, 95.0, 0.0, 90.0];
pub const GUARD: Pose = [-85.0, 5.0, 40.0, -80.0, 30.0, -70.0, 120.0, 100.0, 60.0, 105.0, 0.0, -80.0];
pub const CAST: Pose = [-75.0, 0.0, 8.0, 5.0, 0.0, 0.0, 128.0, 100.0, 52.0, 98.0, 0.0, 0.0];
pub const CHARGE: Pose = [-90.0, -10.0, -140.0, -120.0, -40.0, -60.0, 120.0, 95.0, 60.0, 95.0, 0.0, -60.0];
pub const SIGN: Pose = [-90.0, 5.0, 70.0, -80.0, 60.0, -100.0, 98.0, 92.0, 82.0, 90.0, 0.0, -90.0];
pub const MEDITATE: Pose = [-90.0, 8.0, 70.0, 0.0, 110.0, 180.0, 165.0, 15.0, 15.0, 165.0, 0.0, 90.0];
pub const VICTORY: Pose = [-90.0, -10.0, 110.0, 70.0, -75.0, -92.0, 100.0, 92.0, 80.0, 90.0, 0.0, -80.0];
pub const DASH: Pose = [-28.0, 10.0, 165.0, 175.0, 155.0, 170.0, 160.0, 180.0, 25.0, 70.0, 0.0, 170.0];
pub const WAVE1: Pose = [-90.0, 0.0, 95.0, 92.0, -45.0, -100.0, 95.0, 90.0, 85.0, 90.0, 0.0, 70.0];
pub const WAVE2: Pose = [-90.0, 0.0, 95.0, 92.0, -45.0, -70.0, 95.0, 90.0, 85.0, 90.0, 0.0, 70.0];
pub const HELD: Pose = [-90.0, 15.0, -100.0, -95.0, -80.0, -85.0, 100.0, 110.0, 80.0, 70.0, 0.0, 90.0];
pub const CLIMB1: Pose = [-90.0, -5.0, -110.0, -80.0, -60.0, -95.0, 120.0, 60.0, 60.0, 130.0, 0.0, 90.0];
pub const CLIMB2: Pose = [-90.0, -5.0, -60.0, -95.0, -110.0, -80.0, 60.0, 130.0, 120.0, 60.0, 0.0, 90.0];
pub const STRETCH: Pose = [-90.0, -15.0, -95.0, -90.0, -85.0, -90.0, 96.0, 90.0, 84.0, 90.0, 0.0, -90.0];

pub fn lerp(a: &Pose, b: &Pose, t: f32) -> Pose {
    let mut o = [0.0; 12];
    for i in 0..12 {
        o[i] = a[i] + (b[i] - a[i]) * t;
    }
    o
}

/// Làm mượt (dễ vào dễ ra).
pub fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Đi tới tư thế đích theo tỉ lệ k mỗi khung (đuổi mượt).
pub fn approach(cur: &mut Pose, target: &Pose, k: f32) {
    for i in 0..12 {
        cur[i] += (target[i] - cur[i]) * k;
    }
}

/// Toạ độ các khớp (đơn vị H, hông ở gốc, y hướng xuống).
pub struct Joints {
    pub hip: (f32, f32),
    pub neck: (f32, f32),
    pub head: (f32, f32),
    pub elbow_b: (f32, f32),
    pub hand_b: (f32, f32),
    pub elbow_f: (f32, f32),
    pub hand_f: (f32, f32),
    pub knee_b: (f32, f32),
    pub foot_b: (f32, f32),
    pub knee_f: (f32, f32),
    pub foot_f: (f32, f32),
}

fn dir(deg: f32) -> (f32, f32) {
    let r = deg.to_radians();
    (r.cos(), r.sin())
}

fn add(p: (f32, f32), d: (f32, f32), l: f32) -> (f32, f32) {
    (p.0 + d.0 * l, p.1 + d.1 * l)
}

pub fn joints(p: &Pose) -> Joints {
    let hip = (0.0, 0.0);
    let neck = add(hip, dir(p[TORSO]), L_TORSO);
    let head = add(neck, dir(p[TORSO] + p[TILT]), L_NECK + HEAD_R);
    let elbow_b = add(neck, dir(p[UA_B]), L_UA);
    let hand_b = add(elbow_b, dir(p[FA_B]), L_FA);
    let elbow_f = add(neck, dir(p[UA_F]), L_UA);
    let hand_f = add(elbow_f, dir(p[FA_F]), L_FA);
    let knee_b = add(hip, dir(p[TH_B]), L_TH);
    let foot_b = add(knee_b, dir(p[SH_B]), L_SH);
    let knee_f = add(hip, dir(p[TH_F]), L_TH);
    let foot_f = add(knee_f, dir(p[SH_F]), L_SH);
    let mut j = Joints { hip, neck, head, elbow_b, hand_b, elbow_f, hand_f, knee_b, foot_b, knee_f, foot_f };
    if p[SPIN].abs() > 0.01 {
        let (c, s) = (p[SPIN].to_radians().cos(), p[SPIN].to_radians().sin());
        let rot = |q: &mut (f32, f32)| {
            let (x, y) = *q;
            *q = (x * c - y * s, x * s + y * c);
        };
        for q in [
            &mut j.neck, &mut j.head, &mut j.elbow_b, &mut j.hand_b, &mut j.elbow_f, &mut j.hand_f, &mut j.knee_b,
            &mut j.foot_b, &mut j.knee_f, &mut j.foot_f,
        ] {
            rot(q);
        }
    }
    j
}

impl Joints {
    /// Điểm thấp nhất (để đặt chân chạm đất).
    pub fn lowest(&self) -> f32 {
        [
            self.foot_b.1, self.foot_f.1, self.knee_b.1, self.knee_f.1, self.hand_b.1, self.hand_f.1, self.head.1 + HEAD_R,
            self.hip.1, self.neck.1,
        ]
        .iter()
        .cloned()
        .fold(f32::MIN, f32::max)
    }
}

/// Kiểu vũ khí.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weapon {
    Fists,
    Katana,
    Staff,
    Spear,
    Daggers,
    Gauntlets,
    Chain,
    Scythe,
}

/// Màu & dáng một stickman.
#[derive(Clone, Copy)]
pub struct Look {
    /// Màu thân (lõi nét).
    pub body: Rgb,
    /// Màu phát sáng (viền, mắt, năng lượng).
    pub glow: Rgb,
    pub weapon: Weapon,
    /// Lửa / điện toả quanh người.
    pub aura: bool,
}

/// Toạ độ màn hình (px) từ khớp: gốc chân (x, y), chiều cao h, quay mặt `face` (±1).
pub struct Place {
    pub x: f32,
    pub y: f32,
    pub h: f32,
    pub face: f32,
    /// Bù để chân chạm y.
    pub base: f32,
}

impl Place {
    pub fn new(x: f32, y: f32, h: f32, face: f32, j: &Joints) -> Place {
        Place { x, y, h, face, base: j.lowest() }
    }
    #[inline]
    pub fn pt(&self, q: (f32, f32)) -> (f32, f32) {
        (self.x + q.0 * self.h * self.face, self.y + (q.1 - self.base) * self.h)
    }
}

/// Đầu mũi vũ khí (px) để tính vệt chém / va chạm.
pub fn weapon_tip(pl: &Place, j: &Joints, p: &Pose, w: Weapon) -> Option<((f32, f32), (f32, f32))> {
    let len = match w {
        Weapon::Katana => 0.42,
        Weapon::Staff => 0.55,
        Weapon::Spear => 0.62,
        Weapon::Daggers => 0.16,
        Weapon::Scythe => 0.5,
        _ => return None,
    };
    let hand = pl.pt(j.hand_f);
    let ang = (p[WPN] + p[SPIN]).to_radians();
    let back = if matches!(w, Weapon::Staff | Weapon::Spear | Weapon::Scythe) { 0.25 } else { 0.05 };
    let (dx, dy) = (ang.cos() * pl.face, ang.sin());
    let tail = (hand.0 - dx * back * pl.h, hand.1 - dy * back * pl.h);
    let tip = (hand.0 + dx * len * pl.h, hand.1 + dy * len * pl.h);
    Some((tail, tip))
}

/// Vẽ một stickman. `alpha` để mờ dần; `flash` > 0 = loé trắng khi trúng đòn.
pub fn draw(cv: &mut Canvas, pl: &Place, p: &Pose, lk: &Look, alpha: f32, flash: f32, tick: u64) {
    let j = joints(p);
    let h = pl.h;
    let r = (h * 0.03).max(1.5);
    let body = if flash > 0.0 { lighten(lk.body, flash) } else { lk.body };
    let back = darken(body, 0.25);
    let glow = lk.glow;
    let ga = 0.42 * alpha;
    let seg = |cv: &mut Canvas, a: (f32, f32), b: (f32, f32), c: Rgb, rr: f32| {
        let (pa, pb) = (pl.pt(a), pl.pt(b));
        cv.glow_line(pa.0, pa.1, pb.0, pb.1, rr * 4.5, glow, ga);
        cv.line(pa.0, pa.1, pb.0, pb.1, rr, c, alpha);
    };
    // Hào quang lửa / điện.
    if lk.aura {
        let hip = pl.pt(j.hip);
        let nk = pl.pt(j.neck);
        for k in 0..5 {
            let ph = (tick as f32 * 0.21 + k as f32 * 1.7).sin();
            let t = (tick as f32 * 0.05 + k as f32 * 0.2) % 1.0;
            let x = hip.0 + (nk.0 - hip.0) * t + ph * h * 0.07;
            let y = hip.1 + (nk.1 - hip.1) * t - t * h * 0.15;
            cv.glow_disc(x, y, h * (0.12 - t * 0.08), glow, 0.35 * alpha);
        }
    }
    // Chân sau, tay sau.
    seg(cv, j.hip, j.knee_b, back, r);
    seg(cv, j.knee_b, j.foot_b, back, r);
    seg(cv, j.neck, j.elbow_b, back, r);
    seg(cv, j.elbow_b, j.hand_b, back, r);
    if lk.weapon == Weapon::Daggers {
        // Dao ở tay sau.
        let hb = pl.pt(j.hand_b);
        let ang = (p[FA_B] + p[SPIN]).to_radians();
        let (dx, dy) = (ang.cos() * pl.face, ang.sin());
        cv.neon(hb.0, hb.1, hb.0 + dx * h * 0.16, hb.1 + dy * h * 0.16, r * 0.7, lighten(glow, 0.6), glow, alpha);
    }
    // Thân, đầu.
    seg(cv, j.hip, j.neck, body, r * 1.1);
    let hd = pl.pt(j.head);
    let hr = HEAD_R * h;
    cv.glow_disc(hd.0, hd.1, hr * 2.6, glow, ga * 0.9);
    cv.disc(hd.0, hd.1, hr, body, alpha);
    // Mắt phát sáng (nhìn về phía trước).
    let ang = (p[TORSO] + p[TILT] + p[SPIN] + 90.0).to_radians();
    let (fx, fy) = (ang.cos() * pl.face, ang.sin());
    let (ux, uy) = ((p[TORSO] + p[TILT] + p[SPIN]).to_radians().cos() * pl.face, (p[TORSO] + p[TILT] + p[SPIN]).to_radians().sin());
    let ex = hd.0 + fx * hr * 0.35 + ux * hr * 0.05;
    let ey = hd.1 + fy * hr * 0.35 + uy * hr * 0.05;
    let eye = lighten(glow, 0.5);
    cv.glow_disc(ex, ey, hr * 1.1, glow, 0.7 * alpha);
    cv.line(ex - fy * hr * 0.0 - ux * hr * 0.2, ey - uy * hr * 0.2, ex + ux * hr * 0.2, ey + uy * hr * 0.2, (hr * 0.16).max(0.9), eye, alpha);
    let ex2 = ex + fx * hr * 0.42;
    let ey2 = ey + fy * hr * 0.42;
    cv.line(ex2 - ux * hr * 0.15, ey2 - uy * hr * 0.15, ex2 + ux * hr * 0.15, ey2 + uy * hr * 0.15, (hr * 0.13).max(0.8), eye, alpha * 0.8);
    // Chân trước, tay trước.
    seg(cv, j.hip, j.knee_f, body, r);
    seg(cv, j.knee_f, j.foot_f, body, r);
    seg(cv, j.neck, j.elbow_f, body, r);
    seg(cv, j.elbow_f, j.hand_f, body, r);
    // Vũ khí.
    let core = lighten(glow, 0.65);
    match lk.weapon {
        Weapon::Gauntlets => {
            for q in [j.hand_f, j.hand_b] {
                let c = pl.pt(q);
                cv.glow_disc(c.0, c.1, h * 0.09, glow, 0.6 * alpha);
                cv.disc(c.0, c.1, r * 1.9, core, alpha);
            }
        }
        Weapon::Chain => {
            let hf = pl.pt(j.hand_f);
            let ang = (p[WPN] + p[SPIN]).to_radians();
            let (dx, dy) = (ang.cos() * pl.face, ang.sin());
            let mut prev = hf;
            for k in 1..=7 {
                let t = k as f32 / 7.0;
                let sag = (t * std::f32::consts::PI).sin() * h * 0.06;
                let q = (hf.0 + dx * h * 0.5 * t - dy * sag, hf.1 + dy * h * 0.5 * t + dx.abs() * sag);
                cv.neon(prev.0, prev.1, q.0, q.1, r * 0.55, core, glow, alpha);
                prev = q;
            }
            cv.disc(prev.0, prev.1, r * 1.6, core, alpha);
        }
        Weapon::Fists => {}
        w => {
            if let Some((tail, tip)) = weapon_tip(pl, &j, p, w) {
                let rw = match w {
                    Weapon::Staff | Weapon::Spear => r * 0.75,
                    _ => r * 0.85,
                };
                if matches!(w, Weapon::Staff | Weapon::Spear | Weapon::Scythe) {
                    cv.line(tail.0, tail.1, tip.0, tip.1, rw, darken(glow, 0.55), alpha);
                    cv.glow_line(tail.0, tail.1, tip.0, tip.1, rw * 4.0, glow, 0.3 * alpha);
                } else {
                    cv.neon(tail.0, tail.1, tip.0, tip.1, rw, core, glow, alpha);
                }
                let ang = (p[WPN] + p[SPIN]).to_radians();
                let (dx, dy) = (ang.cos() * pl.face, ang.sin());
                match w {
                    Weapon::Spear => {
                        let b = (tip.0 - dx * h * 0.1, tip.1 - dy * h * 0.1);
                        cv.neon(b.0, b.1, tip.0 + dx * h * 0.05, tip.1 + dy * h * 0.05, rw * 1.5, core, glow, alpha);
                    }
                    Weapon::Scythe => {
                        // Lưỡi hái cong về phía trước.
                        let (nx, ny) = (-dy, dx);
                        let s = if pl.face > 0.0 { 1.0 } else { -1.0 };
                        let mut prev = tip;
                        for k in 1..=5 {
                            let t = k as f32 / 5.0;
                            let q = (
                                tip.0 + nx * s * h * 0.28 * t - dx * h * 0.12 * t * t,
                                tip.1 + ny * s * h * 0.28 * t - dy * h * 0.12 * t * t,
                            );
                            cv.neon(prev.0, prev.1, q.0, q.1, rw * (1.3 - t * 0.8), core, glow, alpha);
                            prev = q;
                        }
                    }
                    Weapon::Katana => {
                        // Chuôi kiếm.
                        let hf = pl.pt(j.hand_f);
                        cv.line(hf.0 - dy * h * 0.03, hf.1 + dx * h * 0.03, hf.0 + dy * h * 0.03, hf.1 - dx * h * 0.03, rw * 0.9, darken(glow, 0.3), alpha);
                    }
                    _ => {}
                }
            }
        }
    }
}
