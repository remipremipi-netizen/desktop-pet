// Bộ xương stickman: tư thế = các góc khớp (độ), nội suy mượt giữa các khung khoá.
// Góc tuyệt đối khi nhìn sang phải: 0 = phía trước, 90 = xuống, -90 = lên, 180 = phía sau.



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
pub const SIGN: Pose = [-90.0, 5.0, 70.0, -80.0, 60.0, -100.0, 98.0, 92.0, 82.0, 90.0, 0.0, -90.0];
pub const VICTORY: Pose = [-90.0, -10.0, 110.0, 70.0, -75.0, -92.0, 100.0, 92.0, 80.0, 90.0, 0.0, -80.0];
pub const DASH: Pose = [-28.0, 10.0, 165.0, 175.0, 155.0, 170.0, 160.0, 180.0, 25.0, 70.0, 0.0, 170.0];
pub const HELD: Pose = [-90.0, 15.0, -100.0, -95.0, -80.0, -85.0, 100.0, 110.0, 80.0, 70.0, 0.0, 90.0];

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
    Katana,
    Staff,
    Spear,
    Scythe,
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
        Weapon::Scythe => 0.5,
    };
    let hand = pl.pt(j.hand_f);
    let ang = (p[WPN] + p[SPIN]).to_radians();
    let back = if matches!(w, Weapon::Staff | Weapon::Spear | Weapon::Scythe) { 0.25 } else { 0.05 };
    let (dx, dy) = (ang.cos() * pl.face, ang.sin());
    let tail = (hand.0 - dx * back * pl.h, hand.1 - dy * back * pl.h);
    let tip = (hand.0 + dx * len * pl.h, hand.1 + dy * len * pl.h);
    Some((tail, tip))
}

