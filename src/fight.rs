// Trận đấu tay đôi liên tục giữa 2 stickman nét mực: đòn nhanh, vệt chém, chớp đỏ khi trúng đòn,
// bụi khói; mỗi lần tung chiêu chọn ngẫu nhiên một kỹ năng trong kho chung.
// Không phụ thuộc Windows để có thể chạy thử / xuất video trên máy khác.

use crate::gfx::{mix, Canvas, Rgb};
use crate::skel::{self as sk, joints, weapon_tip, Pose, Weapon, FA_F, HEAD_R, SPIN, TORSO, UA_F};
use crate::skel::Place;

pub const NAMES: [&str; 2] = ["Hỏa Phong", "Lam Vũ"];
pub const SCARF: [Rgb; 2] = [0xE8322E, 0x2F8BFF];
const INK: Rgb = 0x121215;
const RIM: Rgb = 0xF2F2F2;
const GRAV: f32 = 0.0105;
/// Khoá của đài khí (không chiến) - tách hẳn khỏi khoá cửa sổ.
const SKY_KEY: isize = isize::MIN / 2;
/// Độ đậm hiệu ứng chiêu (nhân độ đục) và độ rực màu.
const VIV: (f32, f32) = (1.55, 1.4);

/// Tầng bay vô hình giữa màn hình: hai võ sĩ mọc cánh, lơ lửng đánh nhau trên đó.
#[derive(Clone, Copy)]
struct Sky {
    y: f32,
    t: i32,
    life: i32,
    ph: f32,
}

fn is_sky(k: Option<isize>) -> bool {
    k.is_some_and(|k| k <= SKY_KEY)
}
/// Máu tối đa (trâu: một hiệp kéo dài khoảng 1,5–2 phút).
pub const HP: f32 = 460.0;
const RALLY_BUFF: i32 = 360;
const RALLY_HEAL: f32 = 0.06;

// ---- Tư thế bổ sung (độ; 0 = phía trước, 90 = xuống, -90 = lên) ----
pub const ROUND_WIND: Pose = [-100.0, 0.0, 160.0, 120.0, 80.0, 40.0, 95.0, 90.0, -30.0, 100.0, 0.0, 0.0];
pub const ROUND: Pose = [-135.0, -5.0, 170.0, 150.0, 60.0, 30.0, 100.0, 92.0, -25.0, -20.0, 0.0, 0.0];
pub const SWEEP_WIND: Pose = [-58.0, 10.0, 60.0, -40.0, 40.0, -60.0, 52.0, 140.0, 30.0, 125.0, 0.0, 30.0];
pub const SWEEP: Pose = [-40.0, 10.0, 150.0, 100.0, 40.0, 80.0, 170.0, 100.0, 40.0, 20.0, 0.0, 20.0];
pub const KNEE_WIND: Pose = [-85.0, 0.0, -60.0, -100.0, -40.0, -100.0, 110.0, 95.0, 80.0, 100.0, 0.0, 0.0];
pub const KNEE: Pose = [-75.0, 5.0, 30.0, 80.0, 20.0, 70.0, 100.0, 92.0, -40.0, 95.0, 0.0, 0.0];
pub const AXE_UP: Pose = [-112.0, -5.0, 150.0, 130.0, 60.0, 20.0, 98.0, 90.0, -72.0, -78.0, 0.0, 0.0];
pub const AXE: Pose = [-60.0, 10.0, 150.0, 120.0, 40.0, 60.0, 105.0, 92.0, 50.0, 55.0, 0.0, 0.0];
pub const FLY_WIND: Pose = [-58.0, 10.0, 160.0, 130.0, 150.0, 110.0, 62.0, 135.0, 35.0, 120.0, 0.0, 0.0];
pub const FLYKICK: Pose = [-120.0, 0.0, 200.0, 170.0, -30.0, -60.0, 60.0, 150.0, 5.0, 0.0, 0.0, 0.0];
pub const TUCK: Pose = [-80.0, 0.0, 40.0, -40.0, 20.0, -40.0, 0.0, 120.0, -20.0, 110.0, 0.0, 0.0];
pub const THROW_WIND: Pose = [-100.0, -5.0, 60.0, 0.0, -150.0, -110.0, 110.0, 92.0, 70.0, 95.0, 0.0, 0.0];
pub const THROW: Pose = [-62.0, 5.0, 140.0, 120.0, 5.0, 10.0, 140.0, 100.0, 40.0, 95.0, 0.0, 0.0];
pub const BREATH_WIND: Pose = [-105.0, -10.0, -40.0, -160.0, -30.0, -150.0, 105.0, 92.0, 75.0, 92.0, 0.0, 0.0];
pub const BREATH: Pose = [-68.0, 15.0, 10.0, -130.0, 0.0, -140.0, 135.0, 100.0, 45.0, 95.0, 0.0, 0.0];
pub const PALM: Pose = [-80.0, 5.0, 20.0, -10.0, 30.0, 0.0, 130.0, 100.0, 55.0, 100.0, 0.0, 0.0];
pub const CLAW: Pose = [-65.0, 10.0, 30.0, -40.0, 140.0, 160.0, 140.0, 100.0, 45.0, 105.0, 0.0, 0.0];
pub const PUNCH: Pose = [-55.0, 5.0, 100.0, -80.0, -5.0, -5.0, 140.0, 100.0, 40.0, 95.0, 0.0, 0.0];
pub const SLAM: Pose = [-40.0, 20.0, 60.0, 80.0, 70.0, 90.0, 150.0, 70.0, 60.0, 120.0, 0.0, 0.0];
pub const HURT2: Pose = [-40.0, 20.0, 120.0, 150.0, 110.0, 140.0, 100.0, 85.0, 80.0, 95.0, 0.0, 0.0];
/// Đạp khí: hai bước luân phiên, và thế đặt chân lên tường trước khi bật.
pub const FLY_DASH: Pose = [-38.0, 8.0, 150.0, 165.0, 25.0, -30.0, 150.0, 160.0, 130.0, 150.0, 0.0, 30.0];
pub const STEP_A: Pose = [-84.0, -6.0, 150.0, 110.0, 25.0, -25.0, 15.0, 105.0, 105.0, 95.0, 0.0, 0.0];
pub const STEP_B: Pose = [-84.0, -6.0, 25.0, -25.0, 150.0, 110.0, 105.0, 95.0, 15.0, 105.0, 0.0, 0.0];
pub const WALL_PLANT: Pose = [-68.0, 0.0, 165.0, 130.0, -25.0, -70.0, -5.0, 25.0, 115.0, 100.0, 0.0, 0.0];
/// Dáng hổ bò bốn chân, hổ vồ, hạc giang cánh, vai húc.
pub const TIGER: Pose = [-12.0, -18.0, 100.0, 85.0, 70.0, 95.0, 125.0, 75.0, 75.0, 115.0, 0.0, 0.0];
pub const POUNCE: Pose = [-6.0, -12.0, 10.0, -20.0, -12.0, -35.0, 160.0, 170.0, 150.0, 165.0, 0.0, 0.0];
pub const CRANE: Pose = [-88.0, 0.0, -160.0, -150.0, -20.0, -30.0, 90.0, 92.0, 10.0, 100.0, 0.0, 0.0];
pub const SHOULDER: Pose = [-40.0, 10.0, 120.0, 60.0, 60.0, -60.0, 140.0, 120.0, 50.0, 100.0, 0.0, 0.0];
pub const CHARGE: Pose = [-92.0, -14.0, 125.0, 105.0, 55.0, 75.0, 122.0, 95.0, 58.0, 85.0, 0.0, 0.0];
pub const CUP: Pose = [-82.0, 5.0, 150.0, 60.0, 150.0, 50.0, 130.0, 100.0, 50.0, 100.0, 0.0, 0.0];
pub const THRUST_WIND: Pose = [-85.0, 0.0, 150.0, 160.0, 160.0, 180.0, 120.0, 95.0, 60.0, 100.0, 0.0, 180.0];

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

const MOVES: [Mv; 13] = [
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
    // Bổ nhào từ trên tường / trên cao (vận tốc đặt riêng).
    mv(FLY_WIND, FLYKICK, 2, 40, 10, Limb::FootF, 9.0, (0.15, -0.07), 0.0, 0.0, true, true),
];
const M_DIVE: usize = 12;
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
    Beam,
    Dragon,
    SwordRain,
    IceSpikes,
    Tornado,
    Meteor,
    Chains,
    Flash,
    Hand,
    PowerUp,
    Hole,
    WallRun,
    Counter,
    SkyBolt,
    Blades,
    Tide,
    Pillar,
    Iai,
    Dome,
    Vanish,
    Heli,
    Freeze,
    Boomer,
    Blasts,
    Fissure,
    Grab,
    Shield,
    Armor,
    InkDive,
    Crane,
    Tiger,
    Crows,
    Seal,
    Shoulder,
    Drain,
}

pub const SKILLS: [(Sk, &str, f32); 46] = [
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
    (Sk::Beam, "Thiên Quang Pháo", 50.0),
    (Sk::Dragon, "Viêm Long Phệ", 40.0),
    (Sk::SwordRain, "Thiên Kiếm Vũ", 40.0),
    (Sk::IceSpikes, "Băng Trụ Liên Hoàn", 30.0),
    (Sk::Tornado, "Cuồng Phong Lốc", 30.0),
    (Sk::Meteor, "Thiên Thạch Quyền", 45.0),
    (Sk::Chains, "Xích Ảnh Trói", 30.0),
    (Sk::Flash, "Bát Phương Thuấn Sát", 55.0),
    (Sk::Hand, "Cự Thủ Ấn", 45.0),
    (Sk::PowerUp, "Bộc Phát Khí", 40.0),
    (Sk::Hole, "Hắc Động", 45.0),
    (Sk::WallRun, "Phi Bích Cước", 15.0),
    (Sk::Counter, "Phản Kích Thức", 15.0),
    (Sk::SkyBolt, "Thiên Lôi Giáng", 35.0),
    (Sk::Blades, "Phong Nhận Liên Trảm", 25.0),
    (Sk::Tide, "Thủy Long Ba", 35.0),
    (Sk::Pillar, "Thạch Bích Đột", 25.0),
    (Sk::Iai, "Nhất Thiểm Bạt Đao", 30.0),
    (Sk::Dome, "Toàn Phong Hộ Thể", 25.0),
    (Sk::Vanish, "Ẩn Thân Bộ", 20.0),
    (Sk::Heli, "Toàn Phong Cước", 25.0),
    (Sk::Freeze, "Băng Phong Ấn", 35.0),
    (Sk::Boomer, "Hồi Phong Nhận", 20.0),
    (Sk::Blasts, "Liên Hoàn Khí Đạn", 30.0),
    (Sk::Fissure, "Địa Liệt Trảm", 30.0),
    (Sk::Grab, "Phi Long Quật Địa", 35.0),
    (Sk::Shield, "Kim Cương Thuẫn", 20.0),
    (Sk::Armor, "Kim Cang Thân", 30.0),
    (Sk::InkDive, "Mặc Ảnh Độn", 30.0),
    (Sk::Crane, "Hạc Vũ Cước", 30.0),
    (Sk::Tiger, "Mãnh Hổ Phác", 25.0),
    (Sk::Crows, "Mặc Nha Quần", 35.0),
    (Sk::Seal, "Nhất Bút Phong Ấn", 40.0),
    (Sk::Shoulder, "Thiết Sơn Kháo", 25.0),
    (Sk::Drain, "Hấp Tinh Chưởng", 35.0),
];

/// Hệ số sát thương theo chiêu (đo bằng mô phỏng để mỗi điểm nội lực đáng giá ngang nhau).
fn sk_mult(s: Sk) -> f32 {
    match s {
        Sk::Barrage => 0.85,
        Sk::Flash => 1.2,
        Sk::Shuriken | Sk::Tide | Sk::Hole => 1.3,
        Sk::Iai | Sk::Pillar | Sk::Grab => 1.5,
        Sk::Blasts | Sk::Wave => 1.7,
        Sk::Meteor | Sk::Dragon | Sk::IceSpikes | Sk::Dome | Sk::Freeze | Sk::Chains => 2.0,
        Sk::Quake | Sk::Blades | Sk::Tornado | Sk::Fissure | Sk::Beam => 2.2,
        Sk::Clone => 2.5,
        Sk::Lightning | Sk::Fireball | Sk::Boomer => 3.0,
        Sk::Domain => 6.0,
        Sk::Crows | Sk::Shoulder => 1.4,
        Sk::Tiger => 1.6,
        Sk::InkDive | Sk::Drain | Sk::Seal => 2.5,
        Sk::Crane => 3.0,
        Sk::SkyBolt => 3.3,
        Sk::Heli => 4.0,
        Sk::Sphere => 3.6,
        Sk::SwordRain => 4.4,
        Sk::Hand => 6.0,
        _ => 1.0,
    }
}

/// Số ô thống kê: mỗi chiêu một ô, ô cuối cho đòn thường.
pub const NSK: usize = SKILLS.len() + 1;

fn sk_idx(s: Sk) -> usize {
    SKILLS.iter().position(|x| x.0 == s).unwrap_or(NSK - 1)
}

/// Chiêu đánh được khi đối thủ ở tầng khác (trên cửa sổ / dưới đất).
fn ranged(s: Sk) -> bool {
    matches!(
        s,
        Sk::Shuriken | Sk::Fireball | Sk::Dragon | Sk::SwordRain | Sk::IceSpikes | Sk::Hand | Sk::SkyBolt | Sk::Hole | Sk::Blink | Sk::Meteor | Sk::Chains | Sk::Flash | Sk::PowerUp | Sk::Clone | Sk::Blades | Sk::Pillar | Sk::Vanish | Sk::Freeze | Sk::Boomer | Sk::Blasts | Sk::Shield | Sk::Armor | Sk::Crows
    )
}
pub const SUBST_NAME: &str = "Thế Mộc Thuật";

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
    Climb,
}

/// Mặt trên một cửa sổ (đứng được) — toạ độ trong vùng làm việc.
#[derive(Clone, Copy, Debug)]
pub struct Plat {
    pub key: isize,
    pub l: f32,
    pub r: f32,
    pub top: f32,
    pub bottom: f32,
}

/// Bức tường đang leo: x, đỉnh, hướng mặt vào tường, cửa sổ, leo để đá bật.
#[derive(Clone, Copy)]
struct Wall {
    x: f32,
    top: f32,
    side: f32,
    key: Option<isize>,
    kick: bool,
}

/// Đích di chuyển (chạy tới x rồi leo nếu có tường).
#[derive(Clone, Copy)]
struct Nav {
    x: f32,
    wall: Option<Wall>,
}

/// Mặt đỡ chân khi rơi từ y0 xuống y1 tại x.
fn support(plats: &[Plat], floor: f32, x: f32, y0: f32, y1: f32) -> Option<(f32, Option<isize>)> {
    let mut best = if y1 >= floor { Some((floor, None)) } else { None };
    for p in plats {
        if x >= p.l && x <= p.r && y0 <= p.top + 1.0 && y1 >= p.top && best.is_none_or(|b: (f32, Option<isize>)| p.top < b.0) {
            best = Some((p.top, Some(p.key)));
        }
    }
    best
}

/// Như ground_below nhưng bỏ qua tầng bay vô hình (mực, đá rơi thật xuống đất).
fn ground_below_solid(plats: &[Plat], floor: f32, x: f32, y: f32) -> f32 {
    let mut g = floor;
    for p in plats {
        if p.key > SKY_KEY && x >= p.l && x <= p.r && p.top >= y - 2.0 && p.top < g {
            g = p.top;
        }
    }
    g
}

/// Mặt đất gần nhất bên dưới điểm (x, y).
fn ground_below(plats: &[Plat], floor: f32, x: f32, y: f32) -> f32 {
    let mut g = floor;
    for p in plats {
        if x >= p.l && x <= p.r && p.top >= y - 2.0 && p.top < g {
            g = p.top;
        }
    }
    g
}

enum Act {
    None,
    Nav(Nav),
    SuperJump(f32, f32, bool),
    Climb,
    WallKick,
    Move(usize),
    Skill(Sk),
    Run,
    Hop,
    JumpIn,
    Guard(i32),
    Dodge,
}

type P2 = (f32, f32);
/// Đòn trúng chờ xử lý: người đánh, hướng, sát thương, đẩy, nặng, hất, điểm trúng, phá đỡ, đứng hình.
type Hit = (usize, f32, f32, (f32, f32), bool, bool, P2, bool, i32, Option<Sk>);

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

/// Dáng chạy sinh theo pha (mượt hơn khung khoá).
fn run_pose(t: i32) -> Pose {
    run_phase(t as f32 * 0.27)
}

fn run_phase(ph: f32) -> Pose {
    let leg = |p: f32| {
        let th = 90.0 - 52.0 * p.sin();
        // Gập gối nhiều khi chân vung về trước.
        let bend = 18.0 + 85.0 * p.cos().max(0.0);
        (th, th + bend)
    };
    let (thf, shf) = leg(ph);
    let (thb, shb) = leg(ph + std::f32::consts::PI);
    let ua_f = 95.0 + 60.0 * ph.sin();
    let ua_b = 95.0 - 60.0 * ph.sin();
    [-70.0 + 3.0 * (ph * 2.0).sin(), 6.0, ua_b, ua_b - 95.0, ua_f, ua_f - 95.0, thb, shb, thf, shf, 0.0, 150.0]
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
    /// Đích đã làm mềm: tư thế chuyển dần sang đích mới thay vì giật.
    tsm: Pose,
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
            tsm: sk::IDLE,
        }
    }

    fn place(&self, h: f32) -> (Place, sk::Joints) {
        let j = joints(&self.pose);
        (Place { x: self.x, y: self.y, h, face: self.face, base: self.base }, j)
    }

    fn animate(&mut self, h: f32, k: f32, air: bool, tick: u64) {
        // Đòn nhanh (k cao) gần như theo đích ngay; tư thế chậm được làm mềm nhiều hơn.
        let blend = (0.32 + k * 0.58).min(0.85);
        let damp = if k >= 0.6 { 0.5 } else { 0.56 };
        for i in 0..12 {
            if i == SPIN {
                self.tsm[i] = self.target[i];
            } else {
                let dt = (self.target[i] - self.tsm[i] + 180.0).rem_euclid(360.0) - 180.0;
                self.tsm[i] += dt * blend;
            }
            let mut d = self.tsm[i] - self.pose[i];
            if i != SPIN {
                // Xoay theo đường ngắn nhất, tránh tay chân lật vòng.
                d = (d + 180.0).rem_euclid(360.0) - 180.0;
            }
            self.vel[i] = self.vel[i] * damp + d * k;
            self.pose[i] += self.vel[i];
        }
        let j = joints(&self.pose);
        let tb = if air { 0.45 } else { j.lowest() };
        self.base += (tb - self.base) * 0.35;
        // Khăn: verlet đơn giản.
        let (pl, j) = self.place(h);
        let a = pl.pt((j.head.0 - HEAD_R * 0.85, j.head.1 - HEAD_R * 0.2));
        let seg = h * 0.055;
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
    /// Chiêu nối tiếp sau đòn vừa trúng (chiêu, số khung còn hiệu lực).
    link: Option<(Sk, i32)>,
    /// Máu hiển thị trễ (vệt máu vừa mất trên thanh máu).
    hp_lag: f32,
    /// Bị phong ấn: không tung được chiêu (số khung còn lại).
    sealed: i32,
    jump_atk: bool,
    pub wins: u32,
    plat: Option<isize>,
    nav: Option<Nav>,
    wall: Option<Wall>,
    buff: i32,
    aux: P2,
    frozen: i32,
    /// Khiên trước mặt: thời gian còn lại, độ bền, chớp khi đỡ.
    shield: i32,
    shield_hp: i32,
    shield_fl: f32,
    /// Giáp cứng: trúng đòn không bị khựng, giảm sát thương.
    armor: i32,
    /// Đã bùng nổ hồi quang trong hiệp này chưa.
    rally: bool,
    /// Tính cách: 0 = áp sát, 1 = khống chế từ xa.
    style: u8,
    /// Ba chiêu vừa dùng (tránh lặp).
    recent: [Option<Sk>; 3],
    /// Sát thương đã nhận từ đòn tay chân / chiêu (để đoán lối đánh của đối thủ).
    hurt_melee: f32,
    hurt_proj: f32,
    /// Chạy thử: tắt phản xạ và chấm điểm chiêu (AI kiểu cũ) để so sánh.
    dumb: bool,
}

impl Fighter {
    /// Đang ẩn thân / độn thổ: không bị đánh trúng.
    fn under(&self) -> bool {
        self.st == St::Skill && ((self.sk == Sk::Vanish && self.t >= 10 && self.t < 40) || (self.sk == Sk::InkDive && self.t >= 10 && self.sub == 0))
    }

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
            link: None,
            hp_lag: HP,
            sealed: 0,
            jump_atk: false,
            wins: 0,
            plat: None,
            nav: None,
            wall: None,
            buff: 0,
            aux: (0.0, 0.0),
            frozen: 0,
            shield: 0,
            shield_hp: 0,
            shield_fl: 0.0,
            armor: 0,
            rally: false,
            style: 0,
            recent: [None; 3],
            hurt_melee: 0.0,
            hurt_proj: 0.0,
            dumb: false,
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
    Dragon,
    Tornado,
    Hole,
    Sword,
    Spike,
    Strike,
    Hand,
    Orb,
    Ice,
    Tide,
    Pillar,
    Boomer,
    Crack,
    Crow,
}

#[derive(Clone)]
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
    /// Tuổi, trễ trước khi kích hoạt, hồi giữa hai lần trúng, mặt đất bên dưới, vệt đuôi.
    t: i32,
    delay: i32,
    hitcd: i32,
    gy: f32,
    trail: Vec<P2>,
    /// Chiêu sinh ra (để thống kê).
    sk: Option<Sk>,
}

impl Proj {
    fn z() -> Proj {
        Proj { k: PK::Star, x: 0.0, y: 0.0, vx: 0.0, vy: 0.0, owner: 0, life: 0, rot: 0.0, size: 0.0, t: 0, delay: 0, hitcd: 0, gy: 0.0, trail: Vec::new(), sk: None }
    }
}

struct Ghost {
    b: Body,
    life: i32,
    max: i32,
    col: Rgb,
}

#[derive(Clone)]
enum FxK {
    Spark { r: f32, col: Rgb, ang: f32 },
    Dust { r: f32, vx: f32 },
    Smoke { r: f32 },
    Ring { r: f32, col: Rgb },
    Log { vy: f32, rot: f32, gy: f32 },
    Bolt { len: f32, seed: u32 },
    Ember { vx: f32, vy: f32, col: Rgb },
    Rock { vx: f32, vy: f32, gy: f32 },
    Speed { len: f32 },
    Fist { ang: f32 },
    /// Sao chói 4 cánh kiểu anime.
    Star { r: f32, col: Rgb, rot: f32 },
    /// Tia lửa văng có trọng lực.
    Shard { vx: f32, vy: f32, col: Rgb },
    /// Vạch xung lực toả tròn.
    Burst { r: f32, rot: f32 },
    /// Giọt mực bay, chạm đất thành vết loang.
    Ink { vx: f32, vy: f32, r: f32, col: Rgb, land: bool },
    /// Nét bút lông lớn chém ngang (kết liễu).
    Brush { len: f32, ang: f32, w: f32, seed: u32 },
    /// Màn hình nứt vỡ như kính (kết liễu).
    Glass { r: f32, seed: u32 },
    /// Vòng tròn thiền vẽ bằng bút lông phía sau trận đấu.
    Enso { r: f32, a0: f32, col: Rgb },
    /// Lông vũ rơi lả tả, đung đưa.
    Feather { vx: f32, vy: f32, col: Rgb, rot: f32 },
}

#[derive(Clone)]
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
    cy: f32,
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
    /// Hiện thanh máu / nội lực trên đầu võ sĩ.
    pub show_hp: bool,
    /// Quay chậm: số khung thật còn lại, tốc độ (bước mô phỏng / khung), phần dư tích luỹ.
    slow: i32,
    slow_rate: f32,
    slow_acc: f32,
    /// Dáng trước bước mô phỏng gần nhất, để nội suy mượt khi quay chậm.
    prevb: [Body; 2],
    /// Cửa sổ cần rung (khoá cửa sổ, độ mạnh) - main.rs xử lý.
    pub jolts: Vec<(isize, f32)>,
    /// Hồi chiêu cho cảnh quay chậm của đòn lớn (không phải kết liễu).
    cine_cd: i32,
    /// Thống kê theo chiêu (chỉ số cuối = đòn thường): số lần dùng, sát thương gây ra.
    #[allow(dead_code)]
    pub st_use: [u32; NSK],
    #[allow(dead_code)]
    pub st_dmg: [f32; NSK],
    src: Option<Sk>,
    held: Option<usize>,
    pub cursor: P2,
    plats: Vec<Plat>,
    /// Cửa sổ thật (từ main.rs) và đài khí tự tạo.
    wins: Vec<Plat>,
    sky: Vec<Sky>,
    sky_cd: i32,
    /// Độ mọc cánh (0..1) của mỗi võ sĩ.
    wing: [f32; 2],
    /// Pha vỗ cánh tích luỹ.
    wph: [f32; 2],
    /// Thống kê: sát thương gây ra [võ sĩ][0 = dưới đất, 1 = đang bay].
    #[allow(dead_code)]
    pub fdmg: [[f32; 2]; 2],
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
            show_hp: false,
            slow: 0,
            slow_rate: 1.0,
            slow_acc: 0.0,
            prevb: [Body::new(0.0, 0.0, 1.0), Body::new(0.0, 0.0, 1.0)],
            cine_cd: 0,
            jolts: Vec::new(),
            st_use: [0; NSK],
            st_dmg: [0.0; NSK],
            src: None,
            held: None,
            cursor: (0.0, 0.0),
            plats: Vec::new(),
            wins: Vec::new(),
            sky: Vec::new(),
            sky_cd: 900,
            wing: [0.0; 2],
            wph: [0.0; 2],
            fdmg: [[0.0; 2]; 2],
        };
        d.f[1].think = 55;
        d.f[1].style = 1;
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

    /// Cập nhật các nóc cửa sổ; võ sĩ đứng / leo trên cửa sổ đi theo khi cửa sổ di chuyển.
    pub fn set_plats(&mut self, new: Vec<Plat>) {
        self.wins = new;
        self.sync_plats();
    }

    fn sky_plats(&self) -> Vec<Plat> {
        let hu = self.hu;
        self.sky
            .iter()
            .enumerate()
            .map(|(k, s)| {
                let mut y = s.y + (s.t as f32 * 0.004 + s.ph).sin() * hu * 0.9;
                let left = s.life - s.t;
                if left < 150 {
                    // Hạ cánh từ từ xuống đất trước khi cánh tan.
                    let e = 1.0 - left.max(0) as f32 / 150.0;
                    y += (self.floor - y) * e * e * (3.0 - 2.0 * e);
                }
                Plat { key: SKY_KEY - k as isize, l: -self.w, r: self.w * 2.0, top: y, bottom: y + hu * 0.1 }
            })
            .collect()
    }

    #[allow(dead_code)]
    pub fn sky_dbg(&self) -> String {
        let top = self.plats.iter().find(|p| p.key == SKY_KEY).map(|p| p.top);
        format!("sky {:?} wing {:.2},{:.2} f0 y{:.0} plat{:?} st{:?} | f1 y{:.0} plat{:?} st{:?}", top, self.wing[0], self.wing[1], self.f[0].b.y, self.f[0].plat.map(|k| k <= SKY_KEY), self.f[0].st, self.f[1].b.y, self.f[1].plat.map(|k| k <= SKY_KEY), self.f[1].st)
    }

    fn sync_plats(&mut self) {
        let mut all = self.wins.clone();
        all.extend(self.sky_plats());
        self.apply_plats(all);
    }

    /// Không chiến: định kỳ hai võ sĩ mọc cánh, bay lên giữa màn hình đánh nhau.
    fn update_sky(&mut self) {
        let hu = self.hu;
        let had = !self.sky.is_empty();
        for s in self.sky.iter_mut() {
            s.t += 1;
            if self.ko_t > 0 && s.life - s.t > 200 {
                s.life = s.t + 200;
            }
        }
        self.sky.retain(|s| s.t < s.life);
        if self.sky.is_empty() {
            if self.sky_cd > 0 {
                self.sky_cd -= 1;
            } else if self.ko_t == 0 && !self.paused && self.floor > hu * 6.0 && self.w > hu * 9.0 {
                let r = [self.rnd(), self.rnd(), self.rnd()];
                self.sky_cd = 1300 + (r[0] * 900.0) as i32;
                let top = hu * 2.4;
                let cy = (self.h * (0.42 + 0.14 * r[1])).clamp(top, self.floor - hu * 3.2);
                let life = 1300 + (r[2] * 500.0) as i32;
                self.sky.push(Sky { y: cy, t: 0, life, ph: r[2] * 6.0 });
                // Bung cánh: lông vũ toả ra quanh hai võ sĩ.
                for (k, &sc) in SCARF.iter().enumerate() {
                    let (x, y) = (self.f[k].b.x, self.f[k].b.y - hu * 0.6);
                    self.fx.push(fx(FxK::Ring { r: hu * 0.7, col: sc }, x, y, 18));
                    for q in 0..10 {
                        let a = q as f32 * 0.628;
                        self.fx.push(fx(FxK::Shard { vx: a.cos() * hu * 0.05, vy: a.sin() * hu * 0.05 - hu * 0.02, col: if q % 2 == 0 { sc } else { 0xFFFFFF } }, x, y, 24));
                    }
                }
            }
        }
        let on = self.sky.first().is_some_and(|s| s.life - s.t > 40);
        #[allow(clippy::needless_range_loop)]
        for k in 0..2 {
            let tgt = if on && !self.f[k].ko { 1.0 } else { 0.0 };
            self.wing[k] += (tgt - self.wing[k]) * 0.06;
            if self.wing[k] < 0.01 && tgt == 0.0 {
                self.wing[k] = 0.0;
            }
            if self.wing[k] > 0.0 {
                let f = &self.f[k];
                let busy = !f.b.ground || f.st == St::Run || f.b.vx.abs() > 0.05 * hu;
                let sp = if busy { 0.3 } else { 0.14 };
                let before = (self.wph[k] / std::f32::consts::TAU) as i32;
                self.wph[k] += sp;
                // Mỗi nhịp vỗ đôi khi rụng một chiếc lông.
                if (self.wph[k] / std::f32::consts::TAU) as i32 != before && self.wing[k] > 0.6 && !f.under() {
                    let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                    let r = [self.rnd(), self.rnd()];
                    if r[0] < if busy { 0.2 } else { 0.08 } {
                        self.fx.push(fx(FxK::Feather { vx: -face * hu * 0.02 * r[1], vy: -hu * 0.01, col: SCARF[k], rot: r[1] * 6.0 }, x - face * hu * 0.35, y - hu * 0.85, 110));
                    }
                }
            }
        }
        if had || !self.sky.is_empty() {
            self.sync_plats();
        }
    }

    /// Đôi cánh mực sau lưng, vỗ theo nhịp; đầu lông vũ rực màu khăn.
    fn draw_wings(&self, cv: &mut Canvas, i: usize, bd: &Body) {
        let w = self.wing[i];
        if w <= 0.02 {
            return;
        }
        let hu = self.hu;
        let f = &self.f[i];
        let (pl, j) = bd.place(hu);
        let sh = pl.pt(j.shoulder);
        let nk = pl.pt(j.neck);
        let a = (sh.0 * 0.6 + nk.0 * 0.4 - bd.face * hu * 0.03, sh.1 * 0.6 + nk.1 * 0.4);
        let _ = f;
        let col = SCARF[i];
        let th = (hu * 0.03).max(2.0);
        for (wing, ph, dark) in [(0, 0.5f32, 0.35f32), (1, 0.0, 0.0)] {
            // Vỗ xuống nhanh, nâng lên chậm.
            let q = self.wph[i] + ph;
            let flap = (q - 0.45 * q.cos()).sin();
            let ang = 0.75 + 0.55 * flap + if wing == 0 { 0.25 } else { 0.0 };
            let (dx, dy) = (-bd.face * ang.cos(), -ang.sin());
            let l1 = hu * 0.42 * w;
            let el = (a.0 + dx * l1, a.1 + dy * l1);
            let a2 = ang + 0.55 + 0.25 * flap;
            let (ex, ey) = (-bd.face * a2.cos(), -a2.sin());
            let l2 = hu * 0.36 * w;
            let tip = (el.0 + ex * l2 * 1.0, el.1 + ey * l2);
            let ink = mix(INK, 0x404858, dark);
            // Lông vũ xoè hình quạt dọc xương cánh: gần vai rủ xuống, ra đầu cánh thì chĩa theo cánh.
            let along = |u: f32| -> P2 {
                if u < 0.5 {
                    let t = u * 2.0;
                    (a.0 + (el.0 - a.0) * t, a.1 + (el.1 - a.1) * t)
                } else {
                    let t = (u - 0.5) * 2.0;
                    (el.0 + (tip.0 - el.0) * t, el.1 + (tip.1 - el.1) * t)
                }
            };
            let n = 10;
            let mut prim = Vec::with_capacity(n);
            let mut cov = Vec::with_capacity(n);
            for k in 0..n {
                let u = 0.08 + 0.92 * k as f32 / (n - 1) as f32;
                let b = along(u);
                let fa = ang - 2.35 + u * 1.95 - 0.2 * flap * (1.0 - u);
                let fl = hu * w * (0.2 + 0.3 * u * u);
                let (dx2, dy2) = (-bd.face * fa.cos(), -fa.sin());
                prim.push((b, (b.0 + dx2 * fl, b.1 + dy2 * fl)));
                let cl = fl * 0.5;
                let fa2 = fa + 0.25;
                cov.push((b, (b.0 - bd.face * fa2.cos() * cl, b.1 - fa2.sin() * cl)));
            }
            let fw = th * 1.25;
            // Viền sáng cả khối cánh trước, rồi đổ mực lên trên.
            for &(p0, p1) in prim.iter().chain(cov.iter()) {
                cv.line(p0.0, p0.1, p1.0, p1.1, fw + 1.4, RIM, 0.9);
            }
            cv.line(a.0, a.1, el.0, el.1, th * 1.3 + 1.6, RIM, 0.95);
            cv.line(el.0, el.1, tip.0, tip.1, th + 1.6, RIM, 0.95);
            for &(p0, p1) in &prim {
                let m = (p0.0 + (p1.0 - p0.0) * 0.55, p0.1 + (p1.1 - p0.1) * 0.55);
                cv.line(p0.0, p0.1, m.0, m.1, fw, ink, 1.0);
                cv.line(m.0, m.1, p1.0, p1.1, fw * 0.7, ink, 1.0);
            }
            let ink2 = mix(ink, col, 0.18);
            for &(p0, p1) in &cov {
                cv.line(p0.0, p0.1, p1.0, p1.1, fw * 1.1, ink2, 1.0);
            }
            cv.line(a.0, a.1, el.0, el.1, th * 1.3, ink, 1.0);
            cv.line(el.0, el.1, tip.0, tip.1, th, ink, 1.0);
            // Vệt gió từ đầu cánh khi lao đi.
            if wing == 1 && bd.vx.abs() > 0.08 * hu {
                let k = ((bd.vx.abs() - 0.08 * hu) / (0.1 * hu)).min(1.0);
                let last = prim[n - 1].1;
                cv.line(last.0, last.1, last.0 - bd.vx * 9.0, last.1 - bd.vy * 9.0, (hu * 0.012).max(1.0), 0xFFFFFF, 0.55 * k);
                cv.line(tip.0, tip.1, tip.0 - bd.vx * 6.0, tip.1 - bd.vy * 6.0, (hu * 0.01).max(0.8), 0xFFFFFF, 0.4 * k);
            }
            // Đầu lông rực màu khăn, sáng dần ra đầu cánh.
            cv.vivid = VIV;
            for (k, &(p0, p1)) in prim.iter().enumerate() {
                let q = (p0.0 + (p1.0 - p0.0) * 0.68, p0.1 + (p1.1 - p0.1) * 0.68);
                let kk = k as f32 / (n - 1) as f32;
                cv.line(q.0, q.1, p1.0, p1.1, fw * 0.55, mix(col, 0xFFFFFF, 0.15 * kk), 0.95);
                if wing == 1 && k % 3 == 2 {
                    cv.glow_disc(p1.0, p1.1, hu * 0.1, col, 0.3 * w);
                }
            }
            cv.vivid = (1.0, 1.0);
        }
    }

    fn apply_plats(&mut self, new: Vec<Plat>) {
        let hu = self.hu;
        for f in self.f.iter_mut() {
            if let Some(k) = f.plat {
                match (self.plats.iter().find(|p| p.key == k), new.iter().find(|p| p.key == k)) {
                    (Some(op), Some(np)) => {
                        let (dx, dy) = (np.l - op.l, np.top - op.top);
                        f.b.x += dx;
                        f.b.y += dy;
                    }
                    _ => {
                        f.plat = None;
                        f.b.ground = false;
                    }
                }
            }
            if let Some(w) = f.wall.as_mut() {
                if let Some(k) = w.key {
                    match (self.plats.iter().find(|p| p.key == k), new.iter().find(|p| p.key == k)) {
                        (Some(op), Some(np)) => {
                            let (dx, dy) = (np.l - op.l, np.top - op.top);
                            w.x += dx;
                            w.top += dy;
                            f.b.x += dx;
                            f.b.y += dy;
                            if f.st == St::Climb {
                                f.aux.0 += dy;
                            }
                        }
                        _ => {
                            f.wall = None;
                            if f.st == St::Climb {
                                f.set(St::Jump);
                                f.b.vy = 0.0;
                            }
                        }
                    }
                }
            }
            if let Some(n) = f.nav {
                if let Some(Wall { key: Some(k), .. }) = n.wall {
                    if !new.iter().any(|p| p.key == k) {
                        f.nav = None;
                    }
                }
            }
            let _ = hu;
        }
        self.plats = new;
    }

    /// Mặt đất dưới chân võ sĩ (kể cả khi đang bay).
    fn gnd(&self, i: usize) -> f32 {
        let b = &self.f[i].b;
        if b.ground {
            b.y
        } else {
            ground_below(&self.plats, self.floor, b.x, b.y)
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
        if self.slow > 0 {
            self.slow -= 1;
            self.slow_acc += self.slow_rate;
            if self.slow_acc < 1.0 {
                return;
            }
            self.slow_acc -= 1.0;
        } else {
            self.slow_acc = 0.0;
        }
        self.prevb = [self.f[0].b.clone(), self.f[1].b.clone()];
        if self.cine_cd > 0 {
            self.cine_cd -= 1;
        }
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
        self.update_sky();
        // Luân phiên thứ tự xử lý để không bên nào luôn ra đòn trước.
        let first = (self.tick & 1) as usize;
        for k in 0..2 {
            self.step(first ^ k);
        }
        self.update_shadows();
        self.update_proj();
        self.separate();
        self.update_domain();
        self.update_ko();
        // Bụi đất giữa trời vô lý: bỏ bụi mới sinh trên tầng bay.
        if let Some(top) = self.plats.iter().find(|p| p.key == SKY_KEY).map(|p| p.top) {
            let hu = self.hu;
            self.fx.retain(|e| !(e.t == 0 && matches!(e.k, FxK::Dust { .. }) && (e.y - top).abs() < hu * 0.35));
        }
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
                f.link = None;
                f.sealed = 0;
                f.hurt_melee = 0.0;
                f.hurt_proj = 0.0;
                f.recent = [None; 3];
                f.rally = false;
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
        if a.st == St::Held || b.st == St::Held || !a.b.ground || !b.b.ground || (a.b.y - b.b.y).abs() > hu * 0.3 {
            return;
        }
        if matches!(a.st, St::Down) || matches!(b.st, St::Down) {
            return;
        }
        let dx = b.b.x - a.b.x;
        let min = hu * 0.48;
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
        let (ox, oy, ost, oko, o_plat) = {
            let g = &self.f[o];
            (g.b.x, g.b.y, g.st, g.ko, g.plat)
        };
        let o_g = self.gnd(o);
        let o_air = ost == St::Air;
        let o_down = matches!(ost, St::Down | St::GetUp);
        let bound = self.dom.as_ref().is_some_and(|d| d.owner == o && d.t > 0);
        let quiet = self.paused || self.ko_t > 0 || ost == St::Held;
        let view = self.view(i);
        let behind = ((self.f[o].hp - self.f[i].hp) / HP).max(0.0);
        let winged = self.wing[i] > 0.5;
        let sky_main = self.plats.iter().find(|p| p.key == SKY_KEY).copied().filter(|_| self.sky.first().is_some_and(|s| s.life - s.t > 180));
        let mut act = Act::None;
        {
            let f = &mut self.f[i];
            f.t += 1;
            f.flash *= 0.6;
            if let Some((s, t)) = f.link {
                f.link = if t > 1 { Some((s, t - 1)) } else { None };
            }
            if f.sealed > 0 {
                f.sealed -= 1;
            }
            f.hp_lag = if f.hp_lag <= f.hp { f.hp } else { (f.hp_lag - ((f.hp_lag - f.hp) * 0.04).max(0.25)).max(f.hp) };
            if f.subst_cd > 0 {
                f.subst_cd -= 1;
            }
            if !quiet {
                f.en = (f.en + if f.buff > 0 { 0.34 } else { 0.23 } + behind * 0.14).min(100.0);
            }
            if f.shield > 0 {
                f.shield -= 1;
            }
            f.shield_fl *= 0.8;
            if f.armor > 0 {
                f.armor -= 1;
                if f.t % 6 == 0 {
                    let (x, y) = (f.b.x + (rs[2] - 0.5) * hu * 0.4, f.b.y - hu * rs[3] * 0.9);
                    self.fx.push(fx(FxK::Ember { vx: 0.0, vy: -hu * 0.01, col: 0xFFD23F }, x, y, 16));
                }
            }
            if f.buff > 0 {
                f.buff -= 1;
                if f.t % 4 == 0 {
                    let (x, y) = (f.b.x + (rs[0] - 0.5) * hu * 0.5, f.b.y - hu * rs[1] * 0.9);
                    self.fx.push(fx(FxK::Ember { vx: 0.0, vy: -hu * 0.012, col: mix(SCARF[i], 0xFFFFFF, 0.3) }, x, y, 18));
                }
            }
            let dx = ox - f.b.x;
            let dist = dx.abs() / hu;
            let toward = sgn(dx);
            f.k = 0.24;
            match f.st {
                St::Idle => {
                    f.b.target = if self.paused || self.ko_t > 0 { sk::STAND } else { sk::IDLE };
                    if !self.paused && self.ko_t == 0 {
                        // Nhún nhẹ kiểu võ sĩ.
                        let b = (f.t as f32 * 0.16).sin();
                        f.b.target[sk::TH_F] -= 5.0 * b;
                        f.b.target[sk::SH_F] += 9.0 * b;
                        f.b.target[sk::TH_B] += 5.0 * b;
                        f.b.target[sk::SH_B] -= 9.0 * b;
                        f.b.target[TORSO] += 2.0 * b;
                        // Máu thấp: thở dốc, gù lưng, tay buông.
                        let tired = (1.0 - f.hp / (HP * 0.3)).clamp(0.0, 1.0);
                        if tired > 0.0 {
                            let br = (f.t as f32 * 0.09).sin();
                            f.b.target[TORSO] += tired * (14.0 + 4.0 * br);
                            f.b.target[sk::TILT] += tired * 10.0;
                            f.b.target[sk::UA_F] += tired * 25.0;
                            f.b.target[sk::UA_B] += tired * 20.0;
                        }
                    }
                    if !f.ko {
                        f.b.face = toward;
                    }
                    f.b.vx *= 0.7;
                    let rf = if !quiet && !oko && !f.ko && !bound { reflex(f, &view, rs, true) } else { None };
                    if let Some(a) = rf {
                        act = a;
                    } else if !quiet && !oko && !f.ko {
                        if f.link.is_some() && f.think > 2 {
                            f.think = 2;
                        }
                        f.think -= if bound { 0 } else { 1 };
                        if f.think <= 0 {
                            let same = !f.b.ground || (o_g - f.b.y).abs() < 0.6 * hu;
                            let up = sky_main.filter(|_| f.b.ground && !is_sky(f.plat) && f.forced.is_none() && f.link.is_none() && rs[3] < 0.7);
                            act = if let Some(p) = up {
                                // Bay lên đài khí giữa màn hình.
                                f.think = 10;
                                let tx = if is_sky(o_plat) { ox - sgn(ox - f.b.x) * 0.8 * hu } else { f.b.x };
                                Act::SuperJump(tx.clamp(p.l + 0.3 * hu, p.r - 0.3 * hu), p.top, false)
                            } else if !same && rs[0] < 0.6 {
                                f.think = 10;
                                nav_act(&self.plats, floor, self.w, hu, f, ox, o_g, o_plat, rs)
                            } else if same && f.b.ground && rs[0] < 0.09 && !is_sky(f.plat) && f.forced.is_none() && f.link.is_none() && !self.plats.is_empty() {
                                f.think = 10;
                                roam(&self.plats, self.w, hu, f, rs)
                            } else {
                                decide(f, &view, rs)
                            };
                        }
                    }
                }
                St::Run => {
                    let tx = f.nav.map(|n| n.x).unwrap_or(ox);
                    let d = tx - f.b.x;
                    f.b.face = sgn(d);
                    f.k = 0.35;
                    let sp = if bound {
                        0.03
                    } else if f.buff > 0 {
                        0.11
                    } else {
                        0.085
                    };
                    if f.b.ground {
                        f.b.target = run_pose(f.t);
                        f.b.vx = f.b.face * sp * hu;
                        if f.t % 10 == 0 {
                            self.fx.push(fx(FxK::Dust { r: hu * 0.04, vx: -f.b.face * hu * 0.004 }, f.b.x - f.b.face * hu * 0.1, f.b.y, 16));
                        }
                    } else {
                        f.b.target = sk::FALL;
                    }
                    let same = (o_g - f.b.y).abs() < 0.6 * hu;
                    if f.b.ground && !quiet && !oko && f.nav.is_none_or(|n| n.wall.is_none()) {
                        if let Some(a) = reflex(f, &view, rs, false) {
                            if !matches!(a, Act::Nav(_)) || f.nav.is_none() {
                                act = a;
                            }
                        }
                    }
                    if let Some(n) = f.nav {
                        if d.abs() < 0.1 * hu && f.b.ground && n.wall.is_some() {
                            act = Act::Climb;
                        } else if d.abs() < 0.15 * hu && f.b.ground && n.wall.is_none() {
                            f.nav = None;
                            f.set(St::Idle);
                            f.think = 4;
                        }
                        if f.t > 160 || quiet {
                            f.nav = None;
                            f.set(St::Idle);
                            f.think = 10;
                        }
                    } else if (dist < 0.85 && same) || f.t > 120 || quiet || (o_down && same) {
                        f.set(St::Idle);
                        f.think = if dist < 0.85 { 0 } else { 10 };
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
                    let ddy = oy - f.b.y;
                    if f.st == St::Jump && f.jump_atk && f.b.vy > 0.0 && dist < 1.1 && ddy < 1.6 * hu && ddy > -0.4 * hu {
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
                        f.k = 0.9;
                        if f.t == w + 1 && m.lunge > 0.0 {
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
                    if f.t >= chain_at && f.landed && m.launch && o_air && !oko && !quiet && f.b.ground && dist < 2.6 && dist > 0.5 && rs[0] < 0.55 {
                        // Hất tung rồi bay theo đá tiếp.
                        act = Act::Move(M_FLYKICK);
                    } else if f.t >= chain_at && f.landed && f.combo < f.combo_max && f.b.ground && !oko && !quiet {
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
                St::Hurt if f.frozen > 0 => {
                    f.frozen -= 1;
                    f.b.target = f.b.pose;
                    f.b.vel = [0.0; 12];
                    f.k = 0.0;
                    f.b.vx = 0.0;
                    f.stun = f.t + 2;
                    if f.frozen == 0 {
                        f.stun = 0;
                        for n in 0..8 {
                            let a = n as f32 * 0.785;
                            self.fx.push(fx(FxK::Ember { vx: a.cos() * hu * 0.03, vy: a.sin() * hu * 0.03 - hu * 0.01, col: 0xCFF4FF }, f.b.x, f.b.y - hu * 0.5, 18));
                        }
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
                    if winged && !f.ko {
                        // Cánh hãm đà văng.
                        f.b.vy *= 0.95;
                        f.b.vx *= 0.97;
                    }
                    if !f.ko && f.t > if winged { 10 } else { 18 } && f.b.vy > 0.0 && rs[0] < if winged { 0.22 } else { 0.07 } {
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
                St::Climb => {
                    if let Some(w) = f.wall {
                        // Không bám tường nữa: tường thấp thì chạy hai bước rồi đạp tường lộn lên,
                        // tường cao (hoặc lên cao để đánh) thì đạp khí từng bước.
                        f.b.face = w.side;
                        f.b.ground = false;
                        f.plat = None;
                        f.b.vx = 0.0;
                        f.b.vy = 0.0;
                        if f.t == 1 {
                            let vault = !w.kick && f.b.y - w.top < 3.2 * hu && rs[0] < 0.7;
                            f.aux = (f.b.y, if vault { 1.0 } else { 0.0 });
                        }
                        let (base, vault) = (f.aux.0, f.aux.1 > 0.5);
                        let finish = |f: &mut Fighter, fxs: &mut Vec<Fx>| {
                            let need = (f.b.y - w.top).max(0.0) + 0.55 * hu;
                            f.wall = None;
                            f.set(St::Jump);
                            f.b.vy = -(2.0 * GRAV * hu * need).sqrt();
                            f.b.vx = w.side * 0.055 * hu;
                            f.flip = 18;
                            f.spin_v = -w.side * 20.0;
                            fxs.push(fx(FxK::Dust { r: hu * 0.07, vx: -w.side * hu * 0.01 }, f.b.x, f.b.y - hu * 0.3, 18));
                        };
                        if vault {
                            if f.t <= 10 {
                                f.b.x = w.x - w.side * hu * 0.12;
                                f.b.y = base - hu * 1.3 * (f.t as f32 / 10.0);
                                f.b.target = if f.t < 5 { STEP_A } else { STEP_B };
                                f.k = 0.55;
                            } else {
                                f.b.target = WALL_PLANT;
                                f.k = 0.6;
                                if f.t >= 13 {
                                    let mut v = Vec::new();
                                    finish(f, &mut v);
                                    self.fx.append(&mut v);
                                    self.fx.push(fx(FxK::Ring { r: hu * 0.35, col: 0xE8F0FF }, w.x, base - hu * 1.4, 12));
                                }
                            }
                        } else {
                            let n = 13;
                            let k = (f.t - 1) % n;
                            let step = (f.t - 1) / n;
                            if k == 0 {
                                f.aux.0 = f.b.y;
                                // Vòng khí bung dưới chân mỗi bước.
                                let (x, y) = (f.b.x, f.b.y);
                                self.fx.push(fx(FxK::Ring { r: hu * 0.28, col: mix(SCARF[i], 0xFFFFFF, 0.6) }, x, y, 12));
                                for sd in [-1.0, 1.0] {
                                    self.fx.push(fx(FxK::Dust { r: hu * 0.04, vx: sd * hu * 0.012 }, x, y, 14));
                                }
                            }
                            let rise = hu * if f.buff > 0 { 1.15 } else { 0.95 };
                            let e = ((k as f32 + 1.0) / 8.0).min(1.0);
                            f.b.y = f.aux.0 - rise * (e * std::f32::consts::FRAC_PI_2).sin();
                            f.b.x = w.x - w.side * hu * 0.25;
                            f.b.target = if step % 2 == 0 { STEP_A } else { STEP_B };
                            f.k = 0.5;
                            if w.kick && (f.t > 30 || f.b.y < w.top + hu * 1.2) {
                                act = Act::WallKick;
                            } else if !w.kick && k == n - 1 && f.b.y <= w.top + hu * 1.0 {
                                let mut v = Vec::new();
                                finish(f, &mut v);
                                self.fx.append(&mut v);
                            } else if f.t > 400 || quiet {
                                f.wall = None;
                                f.set(St::Jump);
                            }
                        }
                    } else {
                        f.set(St::Jump);
                    }
                }
                St::Victory => {
                    f.b.target = if (f.t / 20) % 2 == 0 { sk::VICTORY } else { sk::STAND };
                    f.k = 0.2;
                    f.b.vx *= 0.7;
                }
            }

            // Đang bay bằng cánh: chân buông lơ lửng, lao đi thì người rạp về trước.
            if is_sky(f.plat) && f.b.ground {
                match f.st {
                    St::Idle => {
                        let b = (f.t as f32 * 0.1).sin();
                        f.b.target[sk::TH_B] = 112.0 + 6.0 * b;
                        f.b.target[sk::SH_B] = 128.0 + 8.0 * b;
                        f.b.target[sk::TH_F] = 80.0 - 5.0 * b;
                        f.b.target[sk::SH_F] = 112.0 + 6.0 * b;
                    }
                    St::Run => {
                        f.b.target = FLY_DASH;
                        f.k = 0.25;
                    }
                    _ => {}
                }
            }
            // Vật lý.
            if f.st != St::Held && f.st != St::Climb {
                if !f.b.ground {
                    f.b.vy += GRAV * hu;
                }
                let y0 = f.b.y;
                f.b.x += f.b.vx;
                f.b.y += f.b.vy;
                let mut landed = None;
                // Có cánh: bay qua nóc cửa sổ, chỉ dừng ở tầng bay giữa trời.
                if winged && f.b.ground && f.plat.is_some() && !is_sky(f.plat) {
                    f.b.ground = false;
                    f.plat = None;
                }
                if f.b.ground {
                    let sup = match f.plat {
                        None => Some(floor),
                        Some(k) => self.plats.iter().find(|p| p.key == k && f.b.x >= p.l - hu * 0.05 && f.b.x <= p.r + hu * 0.05).map(|p| p.top),
                    };
                    match sup {
                        Some(gy) => {
                            f.b.y = gy;
                            f.b.vy = 0.0;
                        }
                        None => {
                            f.b.ground = false;
                            f.plat = None;
                        }
                    }
                } else if f.b.vy >= 0.0 {
                    landed = if winged {
                        let sky: Vec<Plat> = self.plats.iter().filter(|p| p.key <= SKY_KEY).copied().collect();
                        support(&sky, floor, f.b.x, y0, f.b.y)
                    } else {
                        support(&self.plats, floor, f.b.x, y0, f.b.y)
                    };
                }
                if let Some((gy, key)) = landed {
                    let was_air = true;
                    let floor = gy;
                    f.b.y = gy;
                    f.plat = key;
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
                                } else if is_sky(key) && !f.ko {
                                    // Đang bay: lộn người lấy lại thăng bằng, không nằm giữa trời.
                                    f.set(St::Idle);
                                    f.think = 6;
                                    self.fx.push(fx(FxK::Ring { r: hu * 0.45, col: mix(SCARF[i], 0xFFFFFF, 0.5) }, f.b.x, f.b.y - hu * 0.5, 14));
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
                            St::Run => {
                                f.nav = None;
                                f.set(St::Idle);
                                f.think = 0;
                            }
                            _ => {}
                        }
                    }
                }
                let lo = hu * 0.3;
                let hi = (self.w - lo).max(lo);
                if f.b.x < lo || f.b.x > hi {
                    f.b.x = f.b.x.clamp(lo, hi);
                    if f.st == St::Air {
                        f.b.vx = -f.b.vx * 0.5;
                        self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: 0.0 }, f.b.x, f.b.y - hu * 0.5, 18));
                        if !f.ko && rs[2] < 0.55 {
                            // Đạp tường bật ra.
                            let dir = if f.b.x < self.w / 2.0 { 1.0 } else { -1.0 };
                            f.b.pose[SPIN] = (f.b.pose[SPIN] + 180.0).rem_euclid(360.0) - 180.0;
                            f.set(St::Jump);
                            f.flip = 16;
                            f.spin_v = -f.b.pose[SPIN] / 16.0 + 360.0 / 16.0 * dir;
                            f.b.vx = dir * 0.09 * hu;
                            f.b.vy = -0.13 * hu;
                            f.b.face = dir;
                        }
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
            Act::Skill(s) => {
                let s = if self.wing[i] > 0.5 { air_alt(s).unwrap_or(s) } else { s };
                if self.f[i].sealed > 0 && self.f[i].forced.is_none() {
                    self.f[i].think = 6;
                } else {
                    self.start_skill(i, s);
                }
            }
            Act::Run => {
                self.f[i].nav = None;
                self.f[i].set(St::Run);
            }
            Act::Nav(n) => {
                let f = &mut self.f[i];
                f.nav = Some(n);
                f.set(St::Run);
            }
            Act::SuperJump(tx, ty, atk) => self.super_jump(i, tx, ty, atk),
            Act::Climb => {
                let f = &mut self.f[i];
                if let Some(n) = f.nav.take() {
                    f.wall = n.wall;
                    f.b.x = n.x;
                    f.set(St::Climb);
                }
            }
            Act::WallKick => self.wall_kick(i),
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
            Act::Guard(n) => {
                let f = &mut self.f[i];
                f.nav = None;
                f.b.face = sgn(ox - f.b.x);
                f.set(St::Guard);
                f.stun = n;
            }
            Act::Dodge => {
                // Nhảy lộn qua đạn.
                let f = &mut self.f[i];
                f.nav = None;
                f.set(St::Jump);
                f.b.vy = -0.18 * hu;
                f.b.vx = f.b.face * 0.03 * hu;
                f.b.ground = false;
                f.plat = None;
                f.flip = 16;
                f.spin_v = -f.b.face * 360.0 / 16.0;
            }
        }
        if self.f[i].st == St::Skill {
            let n0 = self.proj.len();
            self.skill_step(i);
            let s = self.f[i].sk;
            for p in self.proj[n0..].iter_mut().filter(|p| p.owner == i) {
                p.sk = Some(s);
            }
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
            if (f.st == St::Skill && f.sk == Sk::Domain && f.sub > 0 && f.t - f.sub < 6) || (f.st == St::Skill && f.sk == Sk::Heli && f.t > 6 && f.t < 36) {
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

    /// Nhảy vọt theo đường parabol tới (tx, ty) — lên nóc cửa sổ hoặc bổ xuống.
    fn super_jump(&mut self, i: usize, tx: f32, ty: f32, atk: bool) {
        let hu = self.hu;
        let g = GRAV * hu;
        let tx = self.clamp_x(tx);
        let (x, y) = (self.f[i].b.x, self.f[i].b.y);
        let ty = if ty == f32::MAX { ground_below(&self.plats, self.floor, tx, y + 3.0) } else { ty };
        let apex = y.min(ty) - hu * 0.9;
        let vy0 = -(2.0 * g * (y - apex)).sqrt();
        let tup = -vy0 / g;
        let tdn = (2.0 * (ty - apex).max(0.0) / g).sqrt();
        let vx = ((tx - x) / (tup + tdn).max(1.0)).clamp(-0.35 * hu, 0.35 * hu);
        let winged = self.wing[i] > 0.3;
        if winged {
            // Đập cánh cất mình: vòng gió dưới chân.
            self.fx.push(fx(FxK::Ring { r: hu * 0.4, col: 0xEAF6FF }, x, y, 14));
            self.wph[i] += 1.5;
        }
        for s in [-1.0, 1.0] {
            self.fx.push(fx(FxK::Dust { r: hu * 0.08, vx: s * hu * 0.015 }, x, y, 20));
        }
        self.ghost(i, 8);
        let f = &mut self.f[i];
        f.set(St::Jump);
        f.b.vx = vx;
        f.b.vy = vy0;
        f.b.ground = false;
        f.plat = None;
        f.jump_atk = atk;
        f.b.face = sgn(vx);
        if winged {
            f.flip = 0;
        } else if y - apex > 2.5 * hu {
            f.flip = 20;
            f.spin_v = -f.b.face * 18.0;
        }
    }

    /// Đạp tường lao xuống đối thủ.
    fn wall_kick(&mut self, i: usize) {
        let hu = self.hu;
        let o = 1 - i;
        let (ox, oy) = (self.f[o].b.x, self.f[o].b.y - hu * 0.5);
        let (x, y) = (self.f[i].b.x, self.f[i].b.y - hu * 0.5);
        let (dx, dy) = (ox - x, oy - y);
        let l = (dx * dx + dy * dy).sqrt().max(1.0);
        self.f[i].wall = None;
        self.ghost(i, 8);
        self.fx.push(fx(FxK::Dust { r: hu * 0.07, vx: 0.0 }, x, y, 18));
        self.start_move(i, M_DIVE, false);
        let f = &mut self.f[i];
        f.b.vx = dx / l * 0.24 * hu;
        f.b.vy = dy / l * 0.24 * hu - 0.03 * hu;
        f.b.ground = false;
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
        self.react(o, m);
    }

    /// Đối thủ phản ứng với đòn sắp tới: đỡ, nhảy lùi.
    /// Đối thủ phản ứng với đòn sắp tới: đỡ (có thể đỡ gạt), nhảy lùi, lướt né, phản kích.
    fn react(&mut self, d: usize, m: usize) {
        let r = self.rnd();
        let r2 = self.rnd();
        let hu = self.hu;
        let mv = &MOVES[m];
        let f = &mut self.f[d];
        if !matches!(f.st, St::Idle | St::Run) || f.ko || !f.b.ground || f.shield > 0 || f.frozen > 0 {
            return;
        }
        // Máu thấp / tính cách thủ: đỡ nhiều hơn. Đòn nặng dễ phá thủ: ưu tiên né.
        let careful = if f.style == 1 { 0.08 } else { 0.0 } + if f.hp < HP * 0.35 { 0.1 } else { 0.0 };
        let (pg, ph, pd) = if mv.heavy { (0.14, 0.08, 0.18) } else { (0.27, 0.05, 0.08) };
        let (pg, ph, pd) = (pg + careful, ph, pd + careful * 0.5);
        if f.en >= 15.0 && r2 < 0.06 + careful * 0.3 {
            f.nav = None;
            self.start_skill(d, Sk::Counter);
            return;
        }
        if r < pg {
            f.nav = None;
            f.set(St::Guard);
            f.stun = 14 + mv.w;
        } else if r < pg + ph {
            f.set(St::Hop);
            f.b.vx = -f.b.face * 0.12 * hu;
            f.b.vy = -0.08 * hu;
            f.b.ground = false;
        } else if r < pg + ph + pd {
            // Lướt né ra sau để lại tàn ảnh.
            f.set(St::Hop);
            f.b.vx = -f.b.face * 0.24 * hu;
            f.b.vy = -0.035 * hu;
            f.b.ground = false;
            let (x, y) = (f.b.x, f.b.y);
            self.ghost(d, 12);
            self.fx.push(fx(FxK::Speed { len: hu * 0.6 }, x, y - hu * 0.5, 8));
            self.fx.push(fx(FxK::Dust { r: hu * 0.05, vx: 0.0 }, x, y, 14));
        }
    }

    /// Đối thủ thấy chiêu tới: chọn cách tránh hợp với loại chiêu.
    fn react_proj(&mut self, d: usize, s: Sk) {
        let r = self.rnd();
        let hu = self.hu;
        let o = 1 - d;
        let ox = self.f[o].b.x;
        let f = &mut self.f[d];
        if !matches!(f.st, St::Idle | St::Run) || f.ko || !f.b.ground || f.frozen > 0 {
            return;
        }
        let jump = |f: &mut Fighter| {
            f.nav = None;
            f.set(St::Jump);
            f.b.vy = -0.18 * hu;
            f.b.vx = f.b.face * 0.04 * hu;
            f.b.ground = false;
            f.plat = None;
            f.flip = 16;
            f.spin_v = -f.b.face * 360.0 / 16.0;
        };
        let guard = |f: &mut Fighter, n: i32| {
            f.nav = None;
            f.b.face = sgn(ox - f.b.x);
            f.set(St::Guard);
            f.stun = n;
        };
        let alert = if f.style == 1 { 0.15 } else { 0.0 };
        match s {
            // Chạy sát đất / không đỡ được: nhảy qua.
            Sk::Tide | Sk::Fissure | Sk::Tornado | Sk::IceSpikes | Sk::Quake => {
                if r < 0.55 + alert {
                    jump(f);
                }
            }
            // Bắn thẳng, gạt được: giơ tay đỡ chờ gạt.
            Sk::Shuriken | Sk::Fireball | Sk::Wave | Sk::Blades | Sk::Blasts => {
                if r < 0.4 + alert {
                    guard(f, 45);
                } else if r < 0.6 + alert {
                    jump(f);
                }
            }
            // Tia sáng: nhảy lên hoặc đỡ chịu.
            Sk::Beam => {
                if r < 0.5 + alert {
                    jump(f);
                } else if r < 0.8 {
                    guard(f, 60);
                }
            }
            Sk::Dragon | Sk::Boomer | Sk::Freeze => {
                if r < 0.45 + alert {
                    guard(f, 40);
                } else if r < 0.65 + alert {
                    jump(f);
                }
            }
            // Nét bút quét sát đất: nhảy qua.
            Sk::Seal => {
                if r < 0.5 + alert {
                    jump(f);
                }
            }
            Sk::Crows => {
                if r < 0.4 + alert {
                    guard(f, 50);
                }
            }
            // Lao tới: đỡ.
            Sk::Sphere | Sk::Lightning | Sk::Chains | Sk::Tiger | Sk::Shoulder | Sk::Drain | Sk::Crane => {
                if r < 0.35 + alert {
                    guard(f, 30);
                } else if r < 0.5 + alert {
                    jump(f);
                }
            }
            _ => {
                if r < 0.3 {
                    jump(f);
                } else if r < 0.5 {
                    guard(f, 40);
                }
            }
        }
    }

    fn start_skill(&mut self, i: usize, s: Sk) {
        let cost = SKILLS.iter().find(|x| x.0 == s).map(|x| x.2).unwrap_or(0.0);
        let (x, y) = {
            let f = &mut self.f[i];
            f.en = (f.en - cost).max(0.0);
            f.set(St::Skill);
            f.sk = s;
            f.recent = [Some(s), f.recent[0], f.recent[1]];
            self.st_use[sk_idx(s)] += 1;
            f.sk_hit = false;
            f.sub = 0;
            f.charge = 0.0;
            (f.b.x, f.b.y)
        };
        let _ = (x, y);
    }

    fn end_skill(&mut self, i: usize) {
        let r = self.rnd();
        let f = &mut self.f[i];
        f.set(St::Idle);
        f.think = if f.link.is_some() { 2 } else { 8 + (r * 14.0) as i32 };
        f.charge = 0.0;
    }

    fn skill_step(&mut self, i: usize) {
        let o = 1 - i;
        let hu = self.hu;
        let floor = self.gnd(i);
        let og = self.gnd(o);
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
                        b.tsm = sk::SIGN;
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
                        self.proj.push(Proj { k: PK::Star, x: hand.0, y: hand.1, vx: face * spd, vy: vy0 + k as f32 * 0.01 * hu, owner: i, life: 140, rot: 0.0, size: 0.085 * hu, ..Proj::z() });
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
                    self.proj.push(Proj { k: PK::Fire, x: mouth.0 + face * hu * 0.1, y: mouth.1, vx: face * spd, vy: vy0, owner: i, life: 220, rot: 0.0, size: 0.2 * hu, ..Proj::z() });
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
                    self.proj.push(Proj { k: PK::Wave, x: hp.0 + face * hu * 0.3, y: hp.1 + hu * 0.05, vx: face * 0.15 * hu, vy: 0.0, owner: i, life: 120, rot: 0.0, size: 0.42 * hu, ..Proj::z() });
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
                    f.b.y = og - hu * 1.0;
                    f.b.vy = -0.03 * hu;
                    f.b.vx = 0.0;
                    f.b.ground = false;
                    f.plat = None;
                    f.b.face = sgn(ox - nx);
                    self.smoke(nx, og - hu * 1.3);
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
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.05, vy: -hu * (0.08 + (a * 1.7).sin().abs() * 0.06), gy: floor }, x + face * hu * 0.2, floor - 2.0, 40));
                        }
                        self.fx.push(fx(FxK::Ring { r: hu * 1.5, col: 0xFFD9A0 }, x, floor, 16));
                        if self.f[o].b.ground && (oy - floor).abs() < 0.3 * hu && (ox - x).abs() < 1.7 * hu && !matches!(ost, St::Down | St::GetUp) {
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
                    self.dom = Some(Dom { owner: i, cx, cy: og, t: 0 });
                    self.shake = self.shake.max(hu * 0.12);
                    self.freeze = self.freeze.max(6);
                    self.f[i].charge = 0.0;
                } else if t < 236 && self.dom.is_some() {
                    let k = (t - 56) % 18;
                    if k == 0 {
                        let side = if ((t - 56) / 18) % 2 == 0 { -1.0 } else { 1.0 };
                        self.ghost(i, 10);
                        let nx = self.clamp_x(ox + side * 0.55 * hu);
                        let pose = [sk::KICK, ROUND, PUNCH, sk::UPPER, AXE][(r * 5.0) as usize % 5];
                        let f = &mut self.f[i];
                        f.b.x = nx;
                        f.b.y = og;
                        f.b.ground = false;
                        f.b.vy = 0.0;
                        f.plat = None;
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
                        let (cx, floor) = self.dom.as_ref().map(|d| (d.cx, d.cy)).unwrap_or((0.0, floor));
                        self.dom = None;
                        for k in 0..10 {
                            let a = k as f32 * 0.63;
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.08, vy: -a.sin().abs() * hu * 0.12, gy: floor }, cx + a.cos() * hu * 2.6, floor - a.sin().abs() * hu * 2.6, 40));
                        }
                        self.fx.push(fx(FxK::Ring { r: hu * 3.4, col: 0xFFFFFF }, cx, floor, 18));
                    }
                    self.f[i].b.target = sk::IDLE;
                    if t > 244 || t < 236 {
                        end = true;
                    }
                }
            }
            Sk::Beam => {
                let f = &mut self.f[i];
                f.b.face = if t < 36 { sgn(ox - f.b.x) } else { f.b.face };
                f.b.vx *= 0.7;
                if t < 36 {
                    f.b.target = CUP;
                    f.k = 0.3;
                    f.charge = t as f32 / 36.0;
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    if t % 3 == 0 {
                        let a = r * std::f32::consts::TAU;
                        let d = hu * 0.5;
                        self.fx.push(fx(FxK::Ember { vx: -a.cos() * d / 10.0, vy: -a.sin() * d / 10.0, col: 0x8FE8FF }, hp.0 + a.cos() * d, hp.1 + a.sin() * d, 10));
                    }
                } else if t <= 86 {
                    f.b.target = PALM;
                    f.k = 0.5;
                    f.charge = 1.0;
                    if t == 36 {
                        f.b.vx = -f.b.face * 0.05 * hu;
                        react = true;
                        self.freeze = self.freeze.max(3);
                    }
                    self.shake = self.shake.max(hu * 0.035);
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    let face = f.b.face;
                    let end_x = if face > 0.0 { self.w + hu } else { -hu };
                    f.aux = (end_x, hp.1);
                    let segs = self.f[o].b.segs(hu);
                    let inside = (ox - hp.0) * face > 0.0 && near(&segs, (ox, hp.1)) < hu * 0.2;
                    if inside && (t - 36) % 5 == 0 {
                        let at = (ox - face * hu * 0.08, hp.1);
                        if t >= 84 {
                            self.apply_hit(i, o, face, 9.0, (0.2, -0.1), true, true, at, true, 8);
                        } else {
                            self.apply_hit(i, o, face, 1.8, (0.03, 0.0), false, false, at, false, 0);
                        }
                    }
                } else {
                    f.b.target = PALM;
                    f.charge = 0.0;
                    if t >= 100 {
                        end = true;
                    }
                }
            }
            Sk::Dragon => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                if t < 24 {
                    f.b.target = sk::SIGN;
                    f.k = 0.35;
                    f.charge = t as f32 / 24.0;
                    if t % 2 == 0 {
                        let (x, y) = (f.b.x + (r - 0.5) * hu * 0.6, f.b.y - hu * r2 * 0.9);
                        self.fx.push(fx(FxK::Ember { vx: 0.0, vy: -hu * 0.015, col: if r < 0.5 { 0xFF6A00 } else { 0xFFC23A } }, x, y, 20));
                    }
                } else {
                    f.b.target = PALM;
                    f.k = 0.5;
                    f.charge = 0.0;
                    if t == 24 {
                        let (pl, j) = f.b.place(hu);
                        let hp = pl.pt(j.hand_f);
                        let face = f.b.face;
                        self.proj.push(Proj { k: PK::Dragon, x: hp.0 + face * hu * 0.2, y: hp.1, vx: face * 0.1 * hu, vy: -0.03 * hu, owner: i, life: 210, size: 0.16 * hu, ..Proj::z() });
                        self.shake = self.shake.max(hu * 0.05);
                        react = true;
                    }
                    if t >= 40 {
                        end = true;
                    }
                }
            }
            Sk::SwordRain => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.target = if t < 30 { sk::VICTORY } else { PALM };
                f.k = 0.35;
                f.charge = if t < 30 { t as f32 / 30.0 } else { 0.0 };
                if t == 30 {
                    let top = (og - hu * 4.2).max(hu * 0.4);
                    for k in 0..9 {
                        let q = ((k * 5) % 9) as f32 / 8.0 - 0.5;
                        let jit = self.rnd();
                        let x = self.clamp_x(ox + q * 2.0 * hu + (jit - 0.5) * 0.15 * hu);
                        let gy = ground_below(&self.plats, self.floor, x, top);
                        self.proj.push(Proj { k: PK::Sword, x, y: top - (k % 3) as f32 * hu * 0.25, owner: i, life: 400, size: 0.55 * hu, delay: 8 + k * 4, gy, ..Proj::z() });
                    }
                    react = true;
                }
                if t >= 50 {
                    end = true;
                }
            }
            Sk::IceSpikes => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 14 { sk::KNEEL } else { SLAM };
                f.k = 0.45;
                if t == 14 {
                    let (x, face) = (f.b.x, f.b.face);
                    let same = (og - floor).abs() < 0.6 * hu;
                    self.shake = self.shake.max(hu * 0.05);
                    if same {
                        for k in 0..8 {
                            let sx = x + face * (0.45 + k as f32 * 0.42) * hu;
                            if sx < 0.0 || sx > self.w {
                                break;
                            }
                            let gy = ground_below(&self.plats, self.floor, sx, floor - hu * 0.3);
                            if (gy - floor).abs() > 0.3 * hu {
                                break;
                            }
                            let rot = (self.rnd() - 0.5) * 0.4;
                            self.proj.push(Proj { k: PK::Spike, x: sx, y: gy, owner: i, life: 4 * k + 40, size: hu * (0.45 + k as f32 * 0.04), delay: 4 * k, gy, rot, ..Proj::z() });
                        }
                    } else {
                        for k in 0..5 {
                            let off = [0.0, -0.4, 0.4, -0.8, 0.8][k];
                            let sx = self.clamp_x(ox + off * hu);
                            let gy = ground_below(&self.plats, self.floor, sx, og - hu * 0.3);
                            let rot = (self.rnd() - 0.5) * 0.4;
                            self.proj.push(Proj { k: PK::Spike, x: sx, y: gy, owner: i, life: 14 + k as i32 * 3 + 36, size: hu * 0.55, delay: 14 + k as i32 * 3, gy, rot, ..Proj::z() });
                        }
                    }
                }
                if t >= 36 {
                    end = true;
                }
            }
            Sk::Tornado => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 14 { ROUND_WIND } else { ROUND };
                f.k = 0.5;
                if t == 14 {
                    let face = f.b.face;
                    self.proj.push(Proj { k: PK::Tornado, x: f.b.x + face * hu * 0.5, y: floor, vx: face * 0.055 * hu, owner: i, life: 130, size: 0.32 * hu, gy: floor, ..Proj::z() });
                    react = true;
                }
                if t >= 30 {
                    end = true;
                }
            }
            Sk::Meteor => {
                let f = &mut self.f[i];
                if t < 10 {
                    f.b.target = sk::KNEEL;
                    f.k = 0.45;
                    f.b.vx *= 0.6;
                    f.charge = t as f32 / 10.0;
                } else if t == 10 {
                    f.b.vy = -0.27 * hu;
                    f.b.vx = ((ox - f.b.x) / 50.0).clamp(-0.08 * hu, 0.08 * hu);
                    f.b.ground = false;
                    f.plat = None;
                    f.b.target = TUCK;
                    f.flip = 0;
                    let (x, y) = (f.b.x, f.b.y);
                    for s in [-1.0, 1.0] {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.09, vx: s * hu * 0.015 }, x, y, 22));
                    }
                } else if !f.sk_hit {
                    if f.sub == 0 && f.b.vy >= -0.02 * hu {
                        f.sub = t;
                        self.freeze = self.freeze.max(3);
                    }
                    if f.sub == 0 {
                        f.b.target = TUCK;
                        f.k = 0.4;
                    } else {
                        let (tx, ty) = (ox, og - hu * 0.2);
                        let (dx, dy) = (tx - f.b.x, ty - (f.b.y - hu * 0.5));
                        let l = (dx * dx + dy * dy).sqrt().max(1.0);
                        let sp = 0.34 * hu;
                        f.b.vx = dx / l * sp;
                        f.b.vy = (dy / l * sp).max(0.12 * hu);
                        f.b.face = sgn(dx);
                        f.b.target = FLYKICK;
                        f.k = 0.6;
                        f.charge = 1.0;
                    }
                    let (x, y, sub) = (f.b.x, f.b.y, f.sub);
                    let landed = f.b.ground && t > 12;
                    if sub > 0 {
                        if t % 2 == 0 {
                            self.ghost(i, 8);
                        }
                        for _ in 0..2 {
                            let rr = self.rnd();
                            self.fx.push(fx(FxK::Ember { vx: (rr - 0.5) * hu * 0.02, vy: -hu * 0.01, col: if rr < 0.5 { 0xFF6A00 } else { 0xFFC23A } }, x + (rr - 0.5) * hu * 0.2, y - hu * 0.3, 18));
                        }
                    }
                    let (tip, _) = self.f[i].b.tip(hu, Limb::FootF, None);
                    let touch = sub > 0 && near(&self.f[o].b.segs(hu), tip) < hu * 0.15;
                    if landed || touch || t > 160 {
                        let gy = if landed { y } else { ground_below(&self.plats, self.floor, x, y) };
                        let f = &mut self.f[i];
                        f.sk_hit = true;
                        f.sub = t;
                        f.charge = 0.0;
                        f.b.vx = 0.0;
                        self.shake = self.shake.max(hu * 0.14);
                        self.freeze = self.freeze.max(6);
                        self.fx.push(fx(FxK::Ring { r: hu * 1.6, col: 0xFF8A1E }, x, gy - hu * 0.1, 18));
                        self.fx.push(fx(FxK::Ring { r: hu * 1.0, col: 0xFFF0B0 }, x, gy - hu * 0.1, 12));
                        for k in 0..10 {
                            let a = k as f32 * 0.628 + r;
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.06, vy: -hu * (0.08 + a.sin().abs() * 0.08), gy }, x, gy - 2.0, 40));
                            self.fx.push(fx(FxK::Ember { vx: a.cos() * hu * 0.04, vy: -a.sin().abs() * hu * 0.04, col: 0xFF7A1A }, x, gy - hu * 0.2, 22));
                        }
                        if (ox - x).abs() < 1.4 * hu && (oy - y).abs() < 1.3 * hu || touch {
                            self.apply_hit(i, o, sgn(ox - x), 15.0, (0.13, -0.18), true, true, (ox, oy - hu * 0.3), true, 8);
                        }
                    }
                } else {
                    f.b.target = SLAM;
                    f.k = 0.3;
                    if t >= f.sub + 20 && f.b.ground {
                        end = true;
                    }
                    if t > 220 {
                        end = true;
                    }
                }
            }
            Sk::Chains => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                if t < 12 {
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = THROW_WIND;
                    f.k = 0.45;
                    let (pl, j) = f.b.place(hu);
                    f.aux = pl.pt(j.hand_f);
                } else if !f.sk_hit {
                    f.b.target = THROW;
                    f.k = 0.5;
                    if t == 12 {
                        react = true;
                    }
                    let (tx, ty) = (ox, oy - hu * 0.55);
                    let (dx, dy) = (tx - f.aux.0, ty - f.aux.1);
                    let l = (dx * dx + dy * dy).sqrt().max(1.0);
                    let sp = (0.28 * hu).min(l);
                    f.aux.0 += dx / l * sp;
                    f.aux.1 += dy / l * sp;
                    let tip = f.aux;
                    let segs = self.f[o].b.segs(hu);
                    if near(&segs, tip) < hu * 0.12 {
                        if self.apply_hit(i, o, sgn(ox - self.f[i].b.x), 2.0, (0.0, 0.0), false, false, tip, true, 4) {
                            let f = &mut self.f[i];
                            f.sk_hit = true;
                            f.sub = t;
                        } else {
                            end = true;
                        }
                    } else if t > 44 {
                        end = true;
                    }
                } else {
                    let (x, face) = (f.b.x, f.b.face);
                    f.b.target = THROW_WIND;
                    f.k = 0.4;
                    f.aux = (ox, oy - hu * 0.55);
                    let (tx, ty) = (x + face * 0.6 * hu, floor);
                    let sub = f.sub;
                    let g = &mut self.f[o];
                    if !g.ko && matches!(g.st, St::Hurt | St::Air) {
                        g.stun = g.t + 6;
                        g.b.vx = (tx - g.b.x) * 0.22;
                        g.b.vy = ((ty - g.b.y) * 0.22).min(0.0) - 0.01 * hu;
                        g.b.ground = false;
                        g.plat = None;
                    }
                    if t >= sub + 14 || (ox - tx).abs() < 0.2 * hu {
                        let g = &mut self.f[o];
                        if g.st == St::Air {
                            g.set(St::Hurt);
                            g.stun = 14;
                            g.b.vx = 0.0;
                            g.b.vy = 0.0;
                            g.b.pose[SPIN] = 0.0;
                        }
                        self.start_move(i, 3, false);
                    }
                }
            }
            Sk::Flash => {
                if t < 14 {
                    let f = &mut self.f[i];
                    f.b.target = sk::SIGN;
                    f.k = 0.4;
                    f.b.vx *= 0.6;
                    f.charge = t as f32 / 14.0;
                } else if t < 14 + 8 * 6 {
                    let n = (t - 14) / 6;
                    let ph = (t - 14) % 6;
                    if ph == 0 {
                        let (x0, y0) = (self.f[i].b.x, self.f[i].b.y);
                        self.ghost(i, 12);
                        let side = if n % 2 == 0 { -1.0 } else { 1.0 } * if r < 0.5 { 1.0 } else { -1.0 };
                        let lift = [0.0, 0.6, 0.0, 1.0, 0.3, 0.8, 0.0, 0.5][n as usize % 8] * hu;
                        let nx = self.clamp_x(ox + side * 0.55 * hu);
                        let ny = og - lift;
                        self.fx.push(fx(FxK::Speed { len: (nx - x0).abs().max(hu * 0.5) }, (nx + x0) * 0.5, (ny + y0) * 0.5 - hu * 0.5, 6));
                        let pose = [sk::KICK, ROUND, PUNCH, sk::UPPER, AXE, FLYKICK, KNEE, ROUND][n as usize % 8];
                        let f = &mut self.f[i];
                        f.b.x = nx;
                        f.b.y = ny;
                        f.b.vx = 0.0;
                        f.b.vy = -0.02 * hu;
                        f.b.ground = false;
                        f.plat = None;
                        f.b.face = -side;
                        f.b.target = pose;
                        f.charge = 0.0;
                        f.sub = t;
                    }
                    let f = &mut self.f[i];
                    f.k = 0.8;
                    f.b.vy = f.b.vy.min(0.02 * hu);
                    if ph == 2 && !matches!(ost, St::Down | St::GetUp | St::Held) {
                        let face = f.b.face;
                        let at = (ox - face * hu * 0.1, oy - hu * (0.35 + r2 * 0.45));
                        if n == 7 {
                            self.apply_hit(i, o, face, 8.0, (0.16, -0.16), true, true, at, true, 9);
                        } else {
                            self.apply_hit(i, o, face, 2.4, (0.0, 0.0), false, false, at, true, 2);
                            let g = &mut self.f[o];
                            g.b.vx = 0.0;
                            if g.st == St::Air {
                                g.b.vy = g.b.vy.min(-0.03 * hu);
                            }
                        }
                    }
                } else {
                    let f = &mut self.f[i];
                    f.b.target = sk::IDLE;
                    f.k = 0.3;
                    if f.b.ground || t > 14 + 8 * 6 + 40 {
                        end = true;
                    }
                }
            }
            Sk::Hand => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 20 { sk::SIGN } else { SLAM };
                f.k = 0.4;
                f.charge = if t < 20 { t as f32 / 20.0 } else { 0.0 };
                if t == 20 {
                    let top = (og - hu * 4.5).max(-hu * 0.2);
                    self.proj.push(Proj { k: PK::Hand, x: ox, y: top, owner: i, life: 200, size: 0.75 * hu, delay: 22, gy: og, ..Proj::z() });
                    react = true;
                }
                if t >= 34 {
                    end = true;
                }
            }
            Sk::PowerUp => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                if t < 45 {
                    f.b.target = CHARGE;
                    f.k = 0.35;
                    f.charge = t as f32 / 45.0;
                    let (x, y) = (f.b.x, f.b.y);
                    self.shake = self.shake.max(hu * 0.02 * f.charge);
                    if t % 3 == 0 {
                        self.fx.push(fx(FxK::Ember { vx: (r - 0.5) * hu * 0.01, vy: -hu * (0.02 + r2 * 0.02), col: mix(SCARF[i], 0xFFFFFF, 0.4) }, x + (r - 0.5) * hu * 0.6, y - hu * r2 * 0.3, 24));
                    }
                    if t % 10 == 0 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.05, vx: (r - 0.5) * hu * 0.02 }, x, y, 18));
                    }
                } else if t == 45 {
                    f.buff = 720;
                    f.charge = 0.0;
                    f.b.target = sk::VICTORY;
                    f.k = 0.6;
                    let (x, y) = (f.b.x, f.b.y - hu * 0.5);
                    self.shake = self.shake.max(hu * 0.12);
                    self.freeze = self.freeze.max(5);
                    self.fx.push(fx(FxK::Ring { r: hu * 1.6, col: mix(SCARF[i], 0xFFFFFF, 0.3) }, x, y, 18));
                    self.fx.push(fx(FxK::Ring { r: hu * 0.9, col: 0xFFFFFF }, x, y, 12));
                    for s in [-1.0, 1.0] {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.09, vx: s * hu * 0.02 }, x, y + hu * 0.5, 22));
                    }
                } else if t >= 58 {
                    end = true;
                }
            }
            Sk::Hole => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 24 { CUP } else { PALM };
                f.k = 0.4;
                f.charge = if t < 24 { t as f32 / 24.0 } else { 0.0 };
                if t == 24 {
                    let x = self.clamp_x(ox + oface * 0.2 * hu);
                    self.proj.push(Proj { k: PK::Hole, x, y: og - hu * 0.85, owner: i, life: 140, size: 0.34 * hu, delay: 12, gy: og, ..Proj::z() });
                    self.shake = self.shake.max(hu * 0.05);
                }
                if t >= 40 {
                    end = true;
                }
            }
            Sk::WallRun => {
                let (x, y) = (self.f[i].b.x, self.f[i].b.y);
                let lo = hu * 0.3;
                let hi = (self.w - lo).max(lo);
                let mut walls = vec![Wall { x: lo, top: y - 3.0 * hu, side: -1.0, key: None, kick: true }, Wall { x: hi, top: y - 3.0 * hu, side: 1.0, key: None, kick: true }];
                for p in &self.plats {
                    if p.bottom >= y - 0.3 * hu && p.top < y - 1.2 * hu {
                        for (wx, side) in [(p.l - 0.12 * hu, 1.0), (p.r + 0.12 * hu, -1.0)] {
                            if wx > lo && wx < hi && ground_below(&self.plats, self.floor, wx, y - 0.3 * hu) >= y - 0.2 * hu {
                                walls.push(Wall { x: wx, top: p.top, side, key: Some(p.key), kick: true });
                            }
                        }
                    }
                }
                let best = walls.into_iter().filter(|w| (w.x - ox).abs() > 1.2 * hu && (w.x - x).abs() < 12.0 * hu).min_by(|a, b| (a.x - x).abs().total_cmp(&(b.x - x).abs()));
                let f = &mut self.f[i];
                match best {
                    Some(w) if f.b.ground => {
                        f.nav = Some(Nav { x: w.x, wall: Some(w) });
                        f.set(St::Run);
                        self.ghost(i, 8);
                    }
                    _ => end = true,
                }
            }
            Sk::Counter => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = sk::GUARD;
                f.b.target[TORSO] -= 8.0;
                f.k = 0.5;
                f.charge = 0.5 + 0.5 * (t as f32 * 0.3).sin().abs();
                if t >= 60 {
                    end = true;
                }
            }
            Sk::SkyBolt => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.target = sk::VICTORY;
                f.k = 0.4;
                f.charge = if t < 18 { t as f32 / 18.0 } else { 0.0 };
                if t == 18 {
                    for k in 0..3 {
                        let x = self.clamp_x(ox + [0.0, -0.6, 0.6][k] * hu * if r < 0.5 { 1.0 } else { -1.0 });
                        let gy = ground_below(&self.plats, self.floor, x, og - hu * 0.3);
                        self.proj.push(Proj { k: PK::Strike, x, y: gy, owner: i, life: 26 + k as i32 * 16 + 16, size: 0.4 * hu, delay: 26 + k as i32 * 16, gy, ..Proj::z() });
                    }
                    let (pl, j) = self.f[i].b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    self.fx.push(fx(FxK::Bolt { len: hu * 0.8, seed: self.tick as u32 }, hp.0, hp.1, 8));
                }
                if t >= 34 {
                    end = true;
                }
            }
            Sk::Blades => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                let ph = t % 8;
                f.b.target = if ph < 3 { sk::SLASH_WIND } else { sk::SLASH };
                f.b.target[sk::WPN] = 0.0;
                f.k = 0.7;
                if t == 6 || t == 14 || t == 22 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.neck);
                    let face = f.b.face;
                    let spd = 0.17 * hu;
                    let frames = ((ox - hp.0).abs() / spd).max(4.0);
                    let vy = ((oy - 0.55 * hu - hp.1) / frames).clamp(-0.06 * hu, 0.06 * hu) + (t as f32 - 14.0) * 0.002 * hu;
                    self.proj.push(Proj { k: PK::Wave, x: hp.0 + face * hu * 0.3, y: hp.1 + hu * 0.05, vx: face * spd, vy, owner: i, life: 120, size: 0.28 * hu, ..Proj::z() });
                    if t == 6 {
                        react = true;
                    }
                }
                if t >= 34 {
                    end = true;
                }
            }
            Sk::Tide => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 20 { CUP } else { PALM };
                f.k = 0.4;
                f.charge = if t < 20 { t as f32 / 20.0 } else { 0.0 };
                if t == 20 {
                    let face = f.b.face;
                    self.proj.push(Proj { k: PK::Tide, x: f.b.x + face * hu * 0.6, y: floor, vx: face * 0.075 * hu, owner: i, life: 120, size: 0.95 * hu, gy: floor, ..Proj::z() });
                    self.shake = self.shake.max(hu * 0.05);
                    react = true;
                }
                if t >= 36 {
                    end = true;
                }
            }
            Sk::Pillar => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 12 { sk::KNEEL } else { SLAM };
                f.k = 0.5;
                if t == 12 {
                    let (x, face) = (f.b.x, f.b.face);
                    let same = (og - floor).abs() < 0.6 * hu;
                    let px = if !same || (ox - x).abs() < 2.4 * hu { ox } else { x + face * 1.2 * hu };
                    let px = self.clamp_x(px);
                    let gy = ground_below(&self.plats, self.floor, px, if same { floor } else { og } - hu * 0.3);
                    self.proj.push(Proj { k: PK::Pillar, x: px, y: gy, owner: i, life: 150, size: 1.25 * hu, gy, ..Proj::z() });
                    self.shake = self.shake.max(hu * 0.07);
                }
                if t >= 28 {
                    end = true;
                }
            }
            Sk::Iai => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                if t < 16 {
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = THRUST_WIND;
                    f.k = 0.4;
                    f.charge = t as f32 / 16.0;
                } else if t == 16 {
                    let (x0, face) = (f.b.x, f.b.face);
                    let nx = self.clamp_x(ox + face * 0.9 * hu);
                    let crossed = (oy - self.f[i].b.y).abs() < 0.7 * hu && (ox - x0) * face > 0.0 && (nx - ox) * face > 0.0;
                    self.ghost(i, 14);
                    let f = &mut self.f[i];
                    f.aux = (x0, nx);
                    f.b.x = nx;
                    f.sk_hit = crossed;
                    f.charge = 0.0;
                    f.b.target = sk::SLASH;
                    f.b.target[sk::WPN] = 0.0;
                    f.k = 0.9;
                    let y = f.b.y;
                    self.fx.push(fx(FxK::Speed { len: (nx - x0).abs() }, (nx + x0) * 0.5, y - hu * 0.5, 8));
                    self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: face * hu * 0.02 }, nx, y, 18));
                } else {
                    f.b.target = sk::SLASH;
                    f.b.target[sk::WPN] = 0.0;
                    f.k = 0.25;
                    if t == 32 && f.sk_hit {
                        let face = f.b.face;
                        let at = (ox, oy - hu * 0.5);
                        self.apply_hit(i, o, face, 12.0, (0.05, -0.13), true, true, at, true, 10);
                        self.fx.push(fx(FxK::Ring { r: hu * 0.9, col: 0xFFFFFF }, at.0, at.1, 12));
                    }
                    if t >= 46 {
                        end = true;
                    }
                }
            }
            Sk::Dome => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                if t < 44 {
                    let dir = sgn(ox - f.b.x);
                    f.b.face = if (t / 3) % 2 == 0 { dir } else { -dir };
                    f.b.target = if (t / 3) % 2 == 0 { ROUND_WIND } else { CUP };
                    f.k = 0.6;
                    let (x, y) = (f.b.x, f.b.y - hu * 0.45);
                    if t % 6 == 0 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.05, vx: (r - 0.5) * hu * 0.03 }, x, f.b.y, 14));
                        let d = ((ox - x).powi(2) + (oy - hu * 0.45 - y).powi(2)).sqrt();
                        if d < 1.05 * hu && !matches!(ost, St::Down | St::GetUp) {
                            self.apply_hit(i, o, sgn(ox - x), 2.5, (0.14, -0.07), false, true, (ox - sgn(ox - x) * hu * 0.1, oy - hu * 0.5), true, 2);
                        }
                    }
                } else {
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = sk::GUARD;
                    f.k = 0.3;
                    if t >= 52 {
                        end = true;
                    }
                }
            }
            Sk::Vanish => {
                if t < 10 {
                    let f = &mut self.f[i];
                    f.b.target = sk::SIGN;
                    f.k = 0.5;
                    f.b.vx *= 0.6;
                } else if t == 10 {
                    let (x, y) = (self.f[i].b.x, self.f[i].b.y);
                    self.smoke(x, y - hu * 0.45);
                } else if t < 40 {
                    let tx = self.clamp_x(ox - oface * 0.6 * hu);
                    let f = &mut self.f[i];
                    f.b.target = run_pose(t);
                    f.k = 0.4;
                    f.b.vx = ((tx - f.b.x) * 0.15).clamp(-0.12 * hu, 0.12 * hu);
                    if t == 39 {
                        if (og - f.b.y).abs() > 0.3 * hu || (tx - f.b.x).abs() > 0.4 * hu {
                            f.b.x = tx;
                            f.b.y = og;
                            f.b.ground = false;
                            f.plat = None;
                        }
                        f.b.face = sgn(ox - f.b.x);
                    }
                } else {
                    let (x, y) = (self.f[i].b.x, self.f[i].b.y);
                    self.smoke(x, y - hu * 0.45);
                    self.start_move(i, [4, 3, 2][(r * 3.0) as usize % 3], false);
                }
            }
            Sk::Heli => {
                let f = &mut self.f[i];
                if t < 6 {
                    f.b.target = sk::KNEEL;
                    f.k = 0.5;
                    f.b.vx *= 0.6;
                    f.aux.0 = sgn(ox - f.b.x);
                } else if t == 6 {
                    f.b.vy = -0.15 * hu;
                    f.b.vx = f.aux.0 * 0.05 * hu;
                    f.b.ground = false;
                    f.plat = None;
                } else {
                    let dir = f.aux.0;
                    let spin = t < 36;
                    if spin {
                        f.b.face = if (t / 4) % 2 == 0 { dir } else { -dir };
                        f.b.target = if (t / 4) % 2 == 0 { sk::KICK } else { ROUND };
                        f.k = 0.7;
                        f.b.vy = f.b.vy.clamp(-0.15 * hu, 0.02 * hu);
                        if t % 4 == 1 {
                            let (tip, _) = f.b.tip(hu, Limb::FootF, None);
                            let segs = self.f[o].b.segs(hu);
                            if near(&segs, tip) < hu * 0.22 {
                                self.apply_hit(i, o, dir, 3.0, (0.03, -0.11), false, true, tip, false, 2);
                            }
                        }
                    } else {
                        f.b.face = dir;
                        f.b.target = sk::FALL;
                        f.k = 0.3;
                    }
                    let f = &self.f[i];
                    if (f.b.ground && t > 12) || t > 90 {
                        end = true;
                    }
                }
            }
            Sk::Freeze => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 14 { CLAW } else { PALM };
                f.k = 0.45;
                f.charge = if t < 14 { t as f32 / 14.0 } else { 0.0 };
                if t == 14 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    let face = f.b.face;
                    let spd = 0.13 * hu;
                    let frames = ((ox - hp.0).abs() / spd).max(4.0);
                    let vy = ((oy - 0.55 * hu - hp.1) / frames).clamp(-0.05 * hu, 0.05 * hu);
                    self.proj.push(Proj { k: PK::Ice, x: hp.0 + face * hu * 0.1, y: hp.1, vx: face * spd, vy, owner: i, life: 160, size: 0.13 * hu, ..Proj::z() });
                    react = true;
                }
                if t >= 28 {
                    end = true;
                }
            }
            Sk::Boomer => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 10 { THROW_WIND } else { THROW };
                f.k = 0.5;
                if t == 10 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    let face = f.b.face;
                    let vy = ((oy - 0.55 * hu - hp.1) / 30.0).clamp(-0.04 * hu, 0.04 * hu);
                    self.proj.push(Proj { k: PK::Boomer, x: hp.0, y: hp.1, vx: face * 0.19 * hu, vy, owner: i, life: 200, size: 0.3 * hu, gy: face, ..Proj::z() });
                    react = true;
                }
                if t >= 26 {
                    end = true;
                }
            }
            Sk::Blasts => {
                let f = &mut self.f[i];
                f.b.vx *= 0.7;
                f.b.face = sgn(ox - f.b.x);
                let n = (t - 6) / 6;
                f.b.target = if t < 6 { CUP } else if n % 2 == 0 { sk::JAB } else { sk::CROSS };
                f.k = 0.75;
                if t >= 6 && t < 48 && (t - 6) % 6 == 0 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(if n % 2 == 0 { j.hand_f } else { j.hand_b });
                    let face = f.b.face;
                    let spd = 0.16 * hu;
                    let frames = ((ox - hp.0).abs() / spd).max(4.0);
                    let vy = ((oy - 0.55 * hu - hp.1) / frames).clamp(-0.06 * hu, 0.06 * hu) + (r - 0.5) * 0.01 * hu;
                    self.proj.push(Proj { k: PK::Orb, x: hp.0 + face * hu * 0.1, y: hp.1, vx: face * spd, vy, owner: i, life: 120, size: 0.08 * hu, ..Proj::z() });
                    if n == 0 {
                        react = true;
                    }
                }
                if t >= 54 {
                    end = true;
                }
            }
            Sk::Fissure => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 12 { AXE_UP } else { SLAM };
                f.k = 0.55;
                if t == 12 {
                    let (x, face) = (f.b.x, f.b.face);
                    self.shake = self.shake.max(hu * 0.06);
                    self.fx.push(fx(FxK::Dust { r: hu * 0.07, vx: 0.0 }, x + face * hu * 0.3, floor, 18));
                    self.proj.push(Proj { k: PK::Crack, x: x + face * hu * 0.35, y: floor, vx: face * 0.14 * hu, owner: i, life: 80, size: 0.3 * hu, gy: floor, ..Proj::z() });
                }
                if t >= 30 {
                    end = true;
                }
            }
            Sk::Grab => {
                if !self.f[i].sk_hit {
                    let f = &mut self.f[i];
                    f.b.face = sgn(ox - f.b.x);
                    let mut p = run_pose(t);
                    p[TORSO] = -45.0;
                    p[UA_F] = 0.0;
                    p[FA_F] = -10.0;
                    p[sk::UA_B] = 10.0;
                    p[sk::FA_B] = -5.0;
                    f.b.target = p;
                    f.k = 0.45;
                    f.b.vx = f.b.face * 0.17 * hu;
                    if t % 3 == 0 {
                        self.ghost(i, 8);
                    }
                    let f = &self.f[i];
                    let close = (ox - f.b.x).abs() < 0.55 * hu && (oy - f.b.y).abs() < 0.4 * hu && f.b.ground;
                    if close && !matches!(ost, St::Down | St::GetUp | St::Held) && !self.f[o].ko && self.f[o].frozen == 0 {
                        let g = &mut self.f[o];
                        g.set(St::Hurt);
                        g.stun = 200;
                        g.hurt_pose = sk::HURT;
                        g.combo = 0;
                        let f = &mut self.f[i];
                        f.sk_hit = true;
                        f.sub = t;
                        f.b.vx = f.b.face * 0.03 * hu;
                        f.b.vy = -0.21 * hu;
                        f.b.ground = false;
                        f.plat = None;
                        self.freeze = self.freeze.max(4);
                    } else if t > 40 {
                        end = true;
                    }
                } else {
                    let f = &mut self.f[i];
                    f.b.target = if f.b.vy < 0.0 { sk::VICTORY } else { SLAM };
                    f.k = 0.4;
                    let (x, y, face, gr, sub) = (f.b.x, f.b.y, f.b.face, f.b.ground, f.sub);
                    let g = &mut self.f[o];
                    g.stun = g.t + 30;
                    g.b.x = x + face * 0.05 * hu;
                    g.b.y = y - 1.05 * hu;
                    g.b.vx = 0.0;
                    g.b.vy = -GRAV * hu;
                    g.b.ground = false;
                    g.plat = None;
                    g.hurt_pose[SPIN] = 180.0;
                    if gr && t > sub + 6 {
                        let g = &mut self.f[o];
                        g.b.x = x + face * 0.45 * hu;
                        g.b.y = y;
                        g.hurt_pose[SPIN] = 0.0;
                        g.b.pose[SPIN] = 180.0;
                        self.shake = self.shake.max(hu * 0.13);
                        for s in [-1.0, 1.0] {
                            self.fx.push(fx(FxK::Dust { r: hu * 0.09, vx: s * hu * 0.02 }, x + face * 0.45 * hu, y, 22));
                        }
                        for k in 0..6 {
                            let a = k as f32 * 0.5 + 0.3;
                            self.fx.push(fx(FxK::Rock { vx: a.cos() * hu * 0.05, vy: -hu * (0.07 + a.sin() * 0.04), gy: y }, x + face * 0.45 * hu, y - 2.0, 36));
                        }
                        let g = &mut self.f[o];
                        g.set(St::Idle);
                        self.apply_hit(i, o, face, 14.0, (0.07, -0.11), true, true, (x + face * 0.45 * hu, y - hu * 0.2), true, 10);
                        end = true;
                    } else if t > sub + 120 {
                        self.f[o].set(St::Idle);
                        end = true;
                    }
                }
            }
            Sk::InkDive => {
                // Độn thổ thành vũng mực, trườn qua đối thủ rồi trồi lên hất tung từ phía sau.
                if t < 10 {
                    let f = &mut self.f[i];
                    f.b.vx *= 0.5;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = sk::KNEEL;
                    f.k = 0.5;
                    if t == 9 {
                        let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                        self.ink_burst((x, y - hu * 0.1), face, 6, 0.6, SCARF[i]);
                        react = true;
                    }
                } else if self.f[i].sub == 0 {
                    let w = self.w;
                    let f = &mut self.f[i];
                    if t == 10 {
                        f.aux.0 = sgn(ox - f.b.x);
                    }
                    let d0 = f.aux.0;
                    f.b.face = d0;
                    f.b.vx = d0 * 0.2 * hu;
                    f.b.target = sk::KNEEL;
                    let past = (f.b.x - ox) * d0 > 0.6 * hu;
                    let edge = f.b.x <= hu * 0.45 || f.b.x >= w - hu * 0.45;
                    if past || edge || t > 70 || !f.b.ground {
                        f.sub = t;
                        f.b.vx = 0.0;
                        f.b.face = sgn(ox - f.b.x);
                        let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                        self.ink_burst((x, y - hu * 0.05), -face, 10, 0.9, SCARF[i]);
                        self.fx.push(fx(FxK::Ring { r: hu * 0.5, col: 0x30343C }, x, y - hu * 0.1, 12));
                    } else if t % 5 == 0 {
                        let (x, y) = (f.b.x, f.b.y);
                        self.fx.push(fx(FxK::Ink { vx: -d0 * hu * 0.01, vy: -hu * 0.04, r: hu * 0.025, col: INK, land: false }, x, y - hu * 0.02, 200));
                    }
                } else {
                    let f = &mut self.f[i];
                    let k = t - f.sub;
                    f.b.target = if k < 4 { sk::UPPER_WIND } else { sk::UPPER };
                    f.k = 0.7;
                    let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                    if k == 4 && (ox - x).abs() < 1.0 * hu && (oy - y).abs() < 0.9 * hu {
                        self.apply_hit(i, o, face, 9.0, (0.04, -0.2), true, true, (ox, oy - hu * 0.6), true, 8);
                    }
                    if k > 22 {
                        end = true;
                    }
                }
            }
            Sk::Crane => {
                // Hạc bay lên, lượn rồi bổ nhào đá tối đa ba lần, mỗi lần trúng lại bật lên.
                let f = &mut self.f[i];
                if t == 1 {
                    f.b.vy = -0.2 * hu;
                    f.b.ground = false;
                    f.plat = None;
                    f.aux = (0.0, 0.0);
                    f.sub = 0;
                }
                if f.aux.1 < 0.5 {
                    f.b.target = CRANE;
                    f.k = 0.4;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.vx *= 0.9;
                    if t > 8 {
                        f.b.vy = f.b.vy * 0.88 - GRAV * hu * 0.85;
                        // Vỗ cánh.
                        f.b.target[sk::UA_B] = -160.0 + 40.0 * (t as f32 * 0.5).sin();
                        f.b.target[sk::UA_F] = -20.0 - 40.0 * (t as f32 * 0.5).sin();
                    }
                    if t as f32 - f.aux.0 >= 16.0 {
                        let (x, y) = (f.b.x, f.b.y - hu * 0.4);
                        let (dx, dy) = (ox - x, oy - hu * 0.5 - y);
                        let l = (dx * dx + dy * dy).sqrt().max(1.0);
                        f.b.vx = dx / l * 0.27 * hu;
                        f.b.vy = dy / l * 0.27 * hu;
                        f.aux.1 = 1.0;
                        self.ghost(i, 10);
                        react = true;
                    }
                } else {
                    f.b.target = FLYKICK;
                    f.k = 0.7;
                    let (x, y, face, gr, n) = (f.b.x, f.b.y, f.b.face, f.b.ground, f.sub);
                    let close = dist2((x + face * hu * 0.25, y - hu * 0.2), (ox, oy - hu * 0.5)) < (0.75 * hu) * (0.75 * hu);
                    let diving = f.aux.1 < 1.5;
                    if diving && close && !matches!(ost, St::Down | St::GetUp) {
                        let last = n >= 2;
                        self.apply_hit(i, o, face, if last { 7.0 } else { 4.5 }, if last { (0.12, -0.12) } else { (0.03, -0.04) }, last, last, (ox, oy - hu * 0.5), false, if last { 7 } else { 3 });
                        let f = &mut self.f[i];
                        f.sub += 1;
                        f.b.vy = -0.17 * hu;
                        f.b.vx = -face * 0.05 * hu;
                        f.aux = (t as f32, 0.0);
                        if f.sub >= 3 {
                            f.aux.1 = 2.0;
                        }
                    } else if gr || t > 150 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: face * hu * 0.01 }, x, y, 16));
                        end = true;
                    }
                    if self.f[i].aux.1 > 1.5 {
                        let f = &mut self.f[i];
                        f.b.target = sk::FALL;
                        if f.b.ground {
                            end = true;
                        }
                    }
                }
            }
            Sk::Tiger => {
                // Bò bốn chân lao tới, vồ cào hai phát.
                let f = &mut self.f[i];
                if t < 8 {
                    f.b.vx *= 0.5;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = TIGER;
                    f.k = 0.5;
                } else if f.sub == 0 && f.b.ground && !f.sk_hit && f.aux.1 < 0.5 {
                    f.b.face = sgn(ox - f.b.x);
                    let mut p = TIGER;
                    let ph = (t as f32 * 0.7).sin();
                    p[sk::UA_F] += 25.0 * ph;
                    p[sk::UA_B] -= 25.0 * ph;
                    p[sk::TH_F] -= 20.0 * ph;
                    p[sk::TH_B] += 20.0 * ph;
                    f.b.target = p;
                    f.k = 0.6;
                    f.b.vx = f.b.face * 0.21 * hu;
                    let (x, y) = (f.b.x, f.b.y);
                    if t % 4 == 0 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.04, vx: -sgn(ox - x) * hu * 0.01 }, x, y, 12));
                    }
                    let f = &mut self.f[i];
                    if (ox - x).abs() < 1.9 * hu {
                        f.b.vy = -0.11 * hu;
                        f.b.vx = f.b.face * 0.24 * hu;
                        f.b.ground = false;
                        f.plat = None;
                        f.aux.1 = 1.0;
                        self.ghost(i, 10);
                        react = true;
                    } else if t > 70 {
                        end = true;
                    }
                } else {
                    f.b.target = POUNCE;
                    f.k = 0.7;
                    let (x, y, face, gr) = (f.b.x, f.b.y, f.b.face, f.b.ground);
                    let near_o = dist2((x + face * hu * 0.35, y - hu * 0.35), (ox, oy - hu * 0.5)) < (0.65 * hu) * (0.65 * hu);
                    if !self.f[i].sk_hit && near_o && !matches!(ost, St::Down | St::GetUp) {
                        self.apply_hit(i, o, face, 4.0, (0.03, 0.0), false, false, (ox, oy - hu * 0.55), false, 3);
                        let f = &mut self.f[i];
                        f.sk_hit = true;
                        f.sub = t;
                        self.fx.push(fx(FxK::Burst { r: hu * 0.5, rot: r }, ox, oy - hu * 0.55, 8));
                    }
                    let f = &self.f[i];
                    if f.sk_hit && t == f.sub + 6 && (ox - x).abs() < 1.1 * hu {
                        self.apply_hit(i, o, face, 7.0, (0.1, -0.16), true, true, (ox, oy - hu * 0.5), false, 7);
                        self.fx.push(fx(FxK::Burst { r: hu * 0.7, rot: r2 }, ox, oy - hu * 0.5, 10));
                    }
                    let f = &self.f[i];
                    if (gr && t > 14 && (!f.sk_hit || t > f.sub + 10)) || t > 90 {
                        end = true;
                    }
                }
            }
            Sk::Crows => {
                // Bầy quạ mực bay vòng lên rồi lao theo đối thủ.
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 10 { sk::SIGN } else { PALM };
                f.k = 0.5;
                if t == 12 || t == 18 || t == 24 {
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    let face = f.b.face;
                    let n = (t - 12) / 6;
                    let vx = face * (0.05 + 0.03 * n as f32) * hu;
                    let vy = -(0.1 + 0.03 * r) * hu;
                    self.proj.push(Proj { k: PK::Crow, x: hp.0, y: hp.1, vx, vy, owner: i, life: 170, size: 0.26 * hu, rot: r * 6.0, ..Proj::z() });
                    for _ in 0..2 {
                        self.fx.push(fx(FxK::Ink { vx: (r - 0.5) * hu * 0.04, vy: -hu * 0.03, r: hu * 0.02, col: INK, land: false }, hp.0, hp.1, 200));
                    }
                    if t == 12 {
                        react = true;
                    }
                }
                if t >= 34 {
                    end = true;
                }
            }
            Sk::Seal => {
                // Tụ mực ở đầu bút rồi quét một nét dài sát đất: trúng thì bị phong ấn chiêu thức.
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                if t < 22 {
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = sk::SLASH_WIND;
                    f.k = 0.4;
                    f.charge = t as f32 / 22.0;
                    if t == 10 {
                        react = true;
                    }
                } else if t == 22 {
                    f.charge = 0.0;
                    f.b.target = sk::SLASH;
                    f.k = 0.9;
                    let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                    let len = 6.0 * hu;
                    let x0 = x + face * hu * 0.3;
                    let ang = if face > 0.0 { 0.0 } else { std::f32::consts::PI };
                    self.fx.push(fx(FxK::Brush { len, ang, w: hu * 0.13, seed: (r * 1e6) as u32 }, x0, y - hu * 0.45, 60));
                    let inside = (ox - x0) * face >= -0.2 * hu && (ox - x0) * face <= len && (oy - y).abs() < 0.9 * hu;
                    if inside && self.apply_hit(i, o, face, 8.0, (0.06, -0.04), true, false, (ox, oy - hu * 0.5), true, 6) {
                        self.f[o].sealed = 300;
                        let (gx, gy) = (self.f[o].b.x, self.f[o].b.y - hu * 0.9);
                        self.fx.push(fx(FxK::Ring { r: hu * 0.5, col: 0xC0392B }, gx, gy, 16));
                    }
                } else {
                    f.b.target = sk::SLASH;
                    f.k = 0.3;
                    if t >= 44 {
                        end = true;
                    }
                }
            }
            Sk::Shoulder => {
                // Thân cứng như sắt, lao tới húc vai bay người.
                let f = &mut self.f[i];
                if t < 8 {
                    f.b.vx *= 0.5;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = sk::GUARD;
                    f.k = 0.5;
                } else if !f.sk_hit && t <= 32 {
                    f.b.target = SHOULDER;
                    f.k = 0.6;
                    f.b.vx = f.b.face * 0.27 * hu;
                    f.armor = f.armor.max(2);
                    let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                    if t == 8 {
                        react = true;
                    }
                    if t % 3 == 0 {
                        self.ghost(i, 8);
                    }
                    if t % 4 == 0 {
                        self.fx.push(fx(FxK::Dust { r: hu * 0.05, vx: -face * hu * 0.012 }, x, y, 14));
                    }
                    if (ox - x).abs() < 0.6 * hu && (oy - y).abs() < 0.7 * hu && !matches!(ost, St::Down | St::GetUp) {
                        self.apply_hit(i, o, face, 10.0, (0.26, -0.08), true, true, (x + face * hu * 0.3, y - hu * 0.6), false, 9);
                        let f = &mut self.f[i];
                        f.sk_hit = true;
                        f.sub = t;
                        f.b.vx = -face * 0.05 * hu;
                        self.shake = self.shake.max(hu * 0.1);
                    }
                } else {
                    f.b.vx *= 0.8;
                    f.b.target = sk::STAND;
                    f.k = 0.3;
                    if t > 32 + 6 || (f.sk_hit && t > f.sub + 14) {
                        end = true;
                    }
                }
            }
            Sk::Drain => {
                // Chưởng hút sinh lực: trúng thì hồi máu và nội lực.
                let f = &mut self.f[i];
                let col = 0x7CFFB2;
                if t < 14 {
                    f.b.vx *= 0.5;
                    f.b.face = sgn(ox - f.b.x);
                    f.b.target = BREATH_WIND;
                    f.k = 0.4;
                    f.charge = t as f32 / 14.0;
                    let (pl, j) = f.b.place(hu);
                    let hp = pl.pt(j.hand_f);
                    if t % 2 == 0 {
                        let a = t as f32 * 0.9;
                        self.fx.push(fx(FxK::Ember { vx: -a.cos() * hu * 0.01, vy: -a.sin() * hu * 0.01, col }, hp.0 + a.cos() * hu * 0.25, hp.1 + a.sin() * hu * 0.25, 12));
                    }
                } else if !f.sk_hit && t < 28 {
                    f.charge = 0.0;
                    f.b.target = PALM;
                    f.k = 0.7;
                    f.b.vx = f.b.face * 0.16 * hu;
                    let (x, y, face) = (f.b.x, f.b.y, f.b.face);
                    if t == 14 {
                        react = true;
                    }
                    if (ox - x).abs() < 0.75 * hu && (oy - y).abs() < 0.7 * hu {
                        let hp0 = self.f[o].hp;
                        let ok = self.apply_hit(i, o, face, 6.0, (0.12, -0.05), true, false, (ox, oy - hu * 0.55), false, 6);
                        let f = &mut self.f[i];
                        f.sk_hit = true;
                        f.sub = t;
                        if ok {
                            let gain = (hp0 - self.f[o].hp).max(0.0) * 0.7;
                            let f = &mut self.f[i];
                            f.hp = (f.hp + gain).min(HP);
                            f.en = (f.en + 15.0).min(100.0);
                            let (dx, dy) = (x - ox, (y - hu * 0.5) - (oy - hu * 0.5));
                            for n in 0..10 {
                                let k2 = 0.7 + 0.06 * n as f32;
                                self.fx.push(fx(FxK::Ember { vx: dx / 12.5 * k2, vy: dy / 12.5 * k2 - hu * 0.01 * (n % 3) as f32, col }, ox, oy - hu * 0.5 - hu * 0.05 * (n % 4) as f32, 26));
                            }
                            self.fx.push(fx(FxK::Ring { r: hu * 0.7, col }, x, y - hu * 0.5, 16));
                        }
                    }
                } else {
                    f.b.vx *= 0.7;
                    f.b.target = PALM;
                    f.k = 0.3;
                    if t > 40 {
                        end = true;
                    }
                }
            }
            Sk::Shield => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.face = sgn(ox - f.b.x);
                f.b.target = if t < 6 { sk::SIGN } else { PALM };
                f.k = 0.5;
                if t == 6 {
                    f.shield = 300;
                    f.shield_hp = 5;
                    f.shield_fl = 1.0;
                    let (x, y) = (f.b.x + f.b.face * hu * 0.35, f.b.y - hu * 0.5);
                    self.fx.push(fx(FxK::Ring { r: hu * 0.8, col: 0x7FE8FF }, x, y, 14));
                }
                if t >= 16 {
                    end = true;
                }
            }
            Sk::Armor => {
                let f = &mut self.f[i];
                f.b.vx *= 0.6;
                f.b.target = CHARGE;
                f.k = 0.4;
                f.charge = if t < 20 { t as f32 / 20.0 } else { 0.0 };
                if t == 20 {
                    f.armor = 420;
                    let (x, y) = (f.b.x, f.b.y - hu * 0.5);
                    self.shake = self.shake.max(hu * 0.06);
                    self.fx.push(fx(FxK::Ring { r: hu * 1.1, col: 0xFFD23F }, x, y, 16));
                    self.fx.push(fx(FxK::Burst { r: hu * 0.9, rot: r }, x, y, 12));
                }
                if t >= 28 {
                    end = true;
                }
            }
        }
        if react {
            self.react_proj(o, s);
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
        // Hai đòn va nhau giữa không trung: cả hai bật ra.
        {
            let g = &self.f[o];
            if g.st == St::Attack && !g.hit_done {
                let gm = &MOVES[g.mv];
                if g.t > gm.w && g.t <= gm.w + gm.a {
                    let (gt, _) = g.b.tip(hu, gm.limb, g.wpn);
                    if dist2(gt, tip) < (hu * 0.16) * (hu * 0.16) {
                        let at = ((gt.0 + tip.0) * 0.5, (gt.1 + tip.1) * 0.5);
                        let r = self.rnd();
                        for k in [i, o] {
                            let f = &mut self.f[k];
                            f.hit_done = true;
                            f.set(St::Guard);
                            f.stun = 12;
                            f.b.vx = -f.b.face * 0.1 * hu;
                            f.combo = f.combo_max;
                        }
                        self.fx.push(fx(FxK::Star { r: hu * 0.6, col: 0xFFE9A0, rot: r }, at.0, at.1, 14));
                        self.fx.push(fx(FxK::Burst { r: hu * 0.8, rot: r }, at.0, at.1, 12));
                        self.fx.push(fx(FxK::Ring { r: hu * 0.8, col: 0xFFFFFF }, at.0, at.1, 12));
                        for n in 0..10 {
                            let a = n as f32 * 0.628 + r;
                            self.fx.push(fx(FxK::Shard { vx: a.cos() * hu * 0.06, vy: a.sin() * hu * 0.06 - hu * 0.02, col: if n % 2 == 0 { 0xFFB347 } else { 0xFFFFFF } }, at.0, at.1, 18));
                        }
                        self.freeze = self.freeze.max(10);
                        self.shake = self.shake.max(hu * 0.07);
                        return;
                    }
                }
            }
        }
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
    #[allow(clippy::too_many_arguments)]
    fn apply_hit(&mut self, a: usize, d: usize, dir: f32, dmg: f32, kb: (f32, f32), heavy: bool, launch: bool, at: P2, unblock: bool, freeze: i32) -> bool {
        let src = self.src.take().or(if self.f[a].st == St::Skill { Some(self.f[a].sk) } else { None });
        let hp0 = self.f[d].hp;
        let dmg = dmg * src.map_or(0.85, sk_mult);
        // Hỏa Phong cận chiến chịu thiệt khi đối thủ thả diều (nhất là trên không): bù nhẹ.
        let dmg = if self.f[a].style == 0 { dmg * if self.wing[a] > 0.5 { 1.09 } else { 1.03 } } else { dmg };
        let ok = self.hit_inner(a, d, dir, dmg, kb, heavy, launch, at, unblock, freeze);
        if ok && !self.f[d].ko {
            self.chain(a, d, src, heavy, launch);
        }
        let lost = hp0 - self.f[d].hp;
        if lost > 0.0 {
            self.fdmg[a][usize::from(self.wing[a] > 0.5)] += lost;
            self.st_dmg[src.map_or(NSK - 1, sk_idx)] += lost;
        }
        // Trúng đòn khi đang bay: lông vũ tung ra.
        if ok && self.wing[d] > 0.5 && (heavy || self.rnd() < 0.3) {
            for q in 0..if heavy { 3 } else { 1 } {
                let r = self.rnd();
                let col = if q % 2 == 0 { SCARF[d] } else { 0xFFFFFF };
                self.fx.push(fx(FxK::Feather { vx: dir * self.hu * (0.02 + 0.03 * r), vy: -self.hu * (0.02 + 0.02 * r), col, rot: r * 6.0 }, at.0, at.1, 100));
            }
        }
        // Tia nổ mang màu hệ của chiêu khi trúng.
        if ok {
            if let Some(sk) = src {
                let hu = self.hu;
                let col = sk_col(sk);
                let (r1, r2) = (self.rnd(), self.rnd());
                let big = if heavy { 0.8 } else { 0.5 };
                self.fx.push(fx(FxK::Ring { r: hu * big, col }, at.0, at.1, 12));
                let n = if heavy { 8 } else { 4 };
                for q in 0..n {
                    let a = q as f32 / n as f32 * std::f32::consts::TAU + r1;
                    let sp = hu * (0.04 + 0.03 * r2);
                    self.fx.push(fx(FxK::Shard { vx: a.cos() * sp, vy: a.sin() * sp - hu * 0.02, col }, at.0, at.1, 16));
                }
                match sk {
                    Sk::Fireball | Sk::Dragon | Sk::Meteor => {
                        for q in 0..5 {
                            self.fx.push(fx(FxK::Ember { vx: (q as f32 - 2.0) * hu * 0.008, vy: -hu * (0.03 + 0.01 * q as f32), col: 0xFFB347 }, at.0, at.1, 22));
                        }
                    }
                    Sk::Lightning | Sk::SkyBolt => {
                        self.fx.push(fx(FxK::Bolt { len: hu * 0.7, seed: (r2 * 1e6) as u32 }, at.0, at.1, 8));
                    }
                    Sk::InkDive | Sk::Crows | Sk::Seal => self.ink_burst(at, dir, 5, 0.7, SCARF[a]),
                    _ => {}
                }
            }
        }
        // Rung cửa sổ mà võ sĩ đang đứng khi trúng đòn nặng.
        if ok && (heavy || self.f[d].ko) {
            let k = if self.f[d].ko { 1.6 } else if lost >= HP * 0.05 { 1.0 } else { 0.6 };
            for key in [self.f[d].plat, self.f[a].plat].into_iter().flatten().filter(|&k| k > SKY_KEY) {
                if !self.jolts.iter().any(|j| j.0 == key) {
                    self.jolts.push((key, k));
                }
            }
        }
        if self.f[d].ko && hp0 > 0.0 {
            self.cine_ko(a, d, at, dir);
        } else if ok && heavy && lost >= HP * 0.06 && self.cine_cd == 0 {
            // Đòn lớn: quay chậm ngắn + mực văng.
            self.slowmo(34, 0.35);
            self.cine_cd = 420;
            self.ink_burst(at, dir, 10, 0.9, SCARF[a]);
        } else if ok && heavy {
            self.ink_burst(at, dir, 3, 0.7, SCARF[a]);
        }
        ok
    }

    /// Bật quay chậm (giữ cảnh dài nhất / chậm nhất đang có).
    fn slowmo(&mut self, frames: i32, rate: f32) {
        if self.slow > 0 {
            self.slow_rate = self.slow_rate.min(rate);
        } else {
            self.slow_rate = rate;
        }
        self.slow = self.slow.max(frames);
    }

    /// Mực văng theo hướng đòn: phần lớn mực đen, lẫn vài giọt màu khăn.
    fn ink_burst(&mut self, at: P2, dir: f32, n: usize, power: f32, col: Rgb) {
        let hu = self.hu;
        for q in 0..n {
            let (r1, r2, r3) = (self.rnd(), self.rnd(), self.rnd());
            let a = if dir > 0.0 { 0.0 } else { std::f32::consts::PI } + (r1 - 0.5) * 2.2 * if dir > 0.0 { 1.0 } else { -1.0 } - 0.5 * if dir > 0.0 { 1.0 } else { -1.0 } * 0.0;
            let sp = hu * (0.04 + 0.09 * r2) * power;
            let (vx, vy) = (a.cos() * sp, a.sin() * sp - hu * 0.05 * power);
            let c = if q % 4 == 3 { col } else { INK };
            self.fx.push(fx(FxK::Ink { vx, vy, r: hu * (0.018 + 0.04 * r3), col: c, land: false }, at.0, at.1, 400));
        }
    }

    /// Kết liễu kiểu điện ảnh: quay chậm, vòng thiền, nét bút lông chém ngang, mực tung toé.
    fn cine_ko(&mut self, a: usize, d: usize, at: P2, dir: f32) {
        let hu = self.hu;
        let (r, r2) = (self.rnd(), self.rnd());
        self.slowmo(110, 0.22);
        let ang = if dir > 0.0 { -0.4 } else { std::f32::consts::PI + 0.4 } + (r - 0.5) * 0.4;
        let len = hu * 5.0;
        let (sx, sy) = (at.0 - ang.cos() * len * 0.5, at.1 - ang.sin() * len * 0.5);
        self.fx.push(fx(FxK::Brush { len, ang, w: hu * 0.15, seed: (r2 * 1e6) as u32 }, sx, sy, 100));
        let (cx, cy) = (self.f[d].b.x, self.f[d].b.y - hu * 0.6);
        self.fx.push(fx(FxK::Enso { r: hu * 1.5, a0: r2 * std::f32::consts::TAU, col: mix(INK, SCARF[a], 0.3) }, cx, cy, 140));
        self.ink_burst(at, dir, 26, 1.4, SCARF[a]);
        self.fx.push(fx(FxK::Glass { r: hu * 2.6, seed: (r * 1e6) as u32 | 1 }, at.0, at.1, 160));
    }

    /// Chọn chiêu nối tiếp theo thế của đối thủ sau khi trúng đòn.
    fn chain(&mut self, a: usize, d: usize, src: Option<Sk>, heavy: bool, launch: bool) {
        let (r, r2) = (self.rnd(), self.rnd());
        let f = &self.f[a];
        if f.dumb || f.link.is_some() || f.ko {
            return;
        }
        let p = match src {
            None if heavy || launch => if f.style == 0 { 0.5 } else { 0.32 },
            None => 0.05,
            Some(Sk::Freeze | Sk::Chains) => 0.9,
            Some(_) => if f.style == 0 { 0.42 } else { 0.45 },
        };
        if r >= p {
            return;
        }
        let g = &self.f[d];
        let opts: &[Sk] = if g.frozen > 0 || matches!(src, Some(Sk::Freeze | Sk::Chains)) {
            &[Sk::Iai, Sk::Meteor, Sk::Lightning, Sk::Sphere, Sk::Beam, Sk::Flash]
        } else if g.st == St::Air || launch {
            &[Sk::Dragon, Sk::SkyBolt, Sk::Blasts, Sk::Heli, Sk::Meteor, Sk::Shuriken, Sk::Crane, Sk::Crows]
        } else if matches!(g.st, St::Down | St::GetUp) {
            &[Sk::Meteor, Sk::Fissure, Sk::SwordRain, Sk::Hand, Sk::IceSpikes]
        } else if heavy {
            &[Sk::Beam, Sk::Iai, Sk::Fireball, Sk::Wave, Sk::Lightning, Sk::Sphere, Sk::Tide, Sk::Freeze, Sk::Chains, Sk::Seal, Sk::Tiger, Sk::InkDive]
        } else {
            &[Sk::Barrage, Sk::Grab, Sk::Quake, Sk::Flash, Sk::Heli, Sk::Blades, Sk::Shoulder, Sk::Drain]
        };
        let ok: Vec<Sk> = opts.iter().copied().filter(|&s| Some(s) != src && f.en >= cost(s) && f.recent[0] != Some(s)).collect();
        if ok.is_empty() {
            return;
        }
        let s = ok[(r2 * ok.len() as f32) as usize % ok.len()];
        self.f[a].link = Some((s, 70));
        let (pl, j) = self.f[a].b.place(self.hu);
        let p = pl.pt(j.hand_f);
        self.fx.push(fx(FxK::Star { r: self.hu * 0.35, col: mix(SCARF[a], 0xFFFFFF, 0.5), rot: r }, p.0, p.1, 10));
    }

    #[allow(clippy::too_many_arguments)]
    fn hit_inner(&mut self, a: usize, d: usize, dir: f32, dmg: f32, kb: (f32, f32), heavy: bool, launch: bool, at: P2, unblock: bool, freeze: i32) -> bool {
        let hu = self.hu;
        let floor = self.gnd(a);
        let (r1, r2, r3) = (self.rnd(), self.rnd(), self.rnd());
        {
            let df = &self.f[d];
            if matches!(df.st, St::Down | St::GetUp | St::Held) || df.ko || self.ko_t > 0 {
                return false;
            }
            if df.under() {
                return false;
            }
        }
        // Khiên chặn mọi đòn từ phía trước.
        let front = (self.f[a].b.x - self.f[d].b.x) * self.f[d].b.face >= 0.0 || (at.0 - self.f[d].b.x) * self.f[d].b.face >= 0.0;
        if self.f[d].shield > 0 && front {
            let f = &mut self.f[d];
            f.shield_hp -= if heavy { 2 } else { 1 };
            f.shield_fl = 1.0;
            f.b.vx = dir * 0.04 * hu;
            let (sx, sy) = (f.b.x + f.b.face * hu * 0.42, f.b.y - hu * 0.5);
            let broken = f.shield_hp <= 0;
            if broken {
                f.shield = 0;
            }
            self.fx.push(fx(FxK::Star { r: hu * 0.35, col: 0x9FF0FF, rot: r2 }, at.0.min(sx.max(at.0)), at.1, 10));
            for n in 0..5 {
                let a2 = (n as f32 - 2.0) * 0.4 + if dir > 0.0 { std::f32::consts::PI } else { 0.0 };
                self.fx.push(fx(FxK::Shard { vx: a2.cos() * hu * 0.05, vy: a2.sin() * hu * 0.05 - hu * 0.02, col: 0xBFF4FF }, sx, sy, 16));
            }
            if broken {
                self.fx.push(fx(FxK::Ring { r: hu * 0.9, col: 0x7FE8FF }, sx, sy, 16));
                for n in 0..10 {
                    let a2 = n as f32 * 0.628;
                    self.fx.push(fx(FxK::Shard { vx: a2.cos() * hu * 0.06, vy: a2.sin() * hu * 0.06, col: 0x9FF0FF }, sx, sy, 22));
                }
                self.shake = self.shake.max(hu * 0.06);
            }
            self.freeze = self.freeze.max(3);
            let af = &mut self.f[a];
            af.combo = af.combo_max;
            return false;
        }
        // Phản kích: thuấn thân ra sau lưng kẻ tấn công rồi đá xoay.
        if self.f[d].st == St::Skill && self.f[d].sk == Sk::Counter && !self.f[d].sk_hit {
            let (x, y) = (self.f[d].b.x, self.f[d].b.y);
            let (ax, aface) = (self.f[a].b.x, self.f[a].b.face);
            let ag = self.gnd(a);
            self.ghost(d, 12);
            self.smoke(x, y - hu * 0.5);
            self.fx.push(fx(FxK::Ring { r: hu * 0.8, col: 0xFFFFFF }, at.0, at.1, 12));
            let nx = self.clamp_x(ax - aface * 0.6 * hu);
            {
                let f = &mut self.f[d];
                f.sk_hit = true;
                f.charge = 0.0;
                f.b.x = nx;
                f.b.y = ag;
                f.b.vx = 0.0;
                f.b.vy = 0.0;
                f.b.ground = false;
                f.plat = None;
                f.b.face = sgn(ax - nx);
            }
            {
                let f = &mut self.f[a];
                f.combo = f.combo_max;
                if f.st == St::Skill && matches!(f.sk, Sk::Sphere | Sk::Lightning | Sk::Barrage | Sk::Flash | Sk::Chains | Sk::Meteor) {
                    f.set(St::Idle);
                    f.think = 12;
                    f.charge = 0.0;
                }
            }
            self.freeze = self.freeze.max(6);
            self.start_move(d, 4, false);
            return false;
        }
        // Thế thân: để lại khúc gỗ, hiện ra sau lưng đối thủ.
        let in_dom = self.dom.is_some();
        if self.f[d].frozen > 0 {
            let (x, y) = (self.f[d].b.x, self.f[d].b.y);
            self.f[d].frozen = 0;
            for n in 0..10 {
                let a = n as f32 * 0.628;
                self.fx.push(fx(FxK::Ember { vx: a.cos() * hu * 0.04, vy: a.sin() * hu * 0.04 - hu * 0.01, col: 0xCFF4FF }, x, y - hu * 0.5, 20));
            }
            return self.hit_inner(a, d, dir, dmg * 1.4, (kb.0 + 0.05, kb.1 - 0.08), true, true, at, true, freeze.max(6));
        }
        if !in_dom && self.f[d].subst_cd == 0 && !matches!(self.f[d].st, St::Air) && r1 < 0.14 && self.f[d].hp < HP * 0.85 {
            let (x, y) = (self.f[d].b.x, self.f[d].b.y);
            self.smoke(x, y - hu * 0.5);
            self.fx.push(fx(FxK::Log { vy: -hu * 0.03, rot: 0.0, gy: y }, x, y - hu * 0.5, 50));
            let ax = self.f[a].b.x;
            let aface = self.f[a].b.face;
            let nx = self.clamp_x(ax - aface * 0.6 * hu);
            {
                let f = &mut self.f[d];
                f.b.x = nx;
                f.b.y = floor;
                f.b.vx = 0.0;
                f.b.vy = 0.0;
                f.b.ground = false;
                f.plat = None;
                f.b.face = sgn(ax - nx);
                f.subst_cd = 700;
                f.set(St::Idle);
            }
            self.smoke(nx, floor - hu * 0.5);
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
            let melee = self.f[a].st == St::Attack;
            if melee && self.f[d].t <= 9 && r1 < 0.75 {
                // Đỡ gạt đúng lúc: kẻ tấn công bị bật, người đỡ phản đòn ngay.
                {
                    let af = &mut self.f[a];
                    af.set(St::Hurt);
                    af.stun = 24;
                    af.hurt_pose = HURT2;
                    af.b.vx = -dir * 0.09 * hu;
                    af.combo = af.combo_max;
                    af.trail.clear();
                }
                self.f[d].en = (self.f[d].en + 8.0).min(100.0);
                self.fx.push(fx(FxK::Star { r: hu * 0.6, col: 0xFFF0B0, rot: r2 }, at.0, at.1, 14));
                self.fx.push(fx(FxK::Ring { r: hu * 0.7, col: 0xFFE27A }, at.0, at.1, 12));
                self.fx.push(fx(FxK::Burst { r: hu * 0.7, rot: r3 }, at.0, at.1, 10));
                for n in 0..8 {
                    let a2 = n as f32 * 0.785 + r3;
                    self.fx.push(fx(FxK::Shard { vx: a2.cos() * hu * 0.06, vy: a2.sin() * hu * 0.06 - hu * 0.02, col: 0xFFE9A0 }, at.0, at.1, 18));
                }
                self.freeze = self.freeze.max(9);
                self.shake = self.shake.max(hu * 0.05);
                self.slowmo(24, 0.4);
                let mv = if r2 < 0.5 { 1 } else { 4 };
                self.start_move(d, mv, false);
                return false;
            }
            if heavy && r1 < 0.5 {
                // Phá thủ: đòn nặng đánh bật thế đỡ.
                let f = &mut self.f[d];
                f.hp = (f.hp - dmg * 0.3).max(1.0);
                f.set(St::Hurt);
                f.stun = 26;
                f.hurt_pose = HURT2;
                f.b.vx = dir * 0.12 * hu;
                self.fx.push(fx(FxK::Ring { r: hu * 0.6, col: 0xBFD8FF }, at.0, at.1, 12));
                for n in 0..6 {
                    let a2 = n as f32 * 1.05 + r2;
                    self.fx.push(fx(FxK::Shard { vx: a2.cos() * hu * 0.05, vy: a2.sin() * hu * 0.05, col: 0xDDE8FF }, at.0, at.1, 16));
                }
                self.freeze = self.freeze.max(6);
                return false;
            }
            let f = &mut self.f[d];
            f.hp = (f.hp - dmg * 0.1).max(1.0);
            f.b.vx = dir * 0.06 * hu;
            f.en = (f.en + 3.0).min(100.0);
            f.stun = f.t + 8;
            self.fx.push(fx(FxK::Star { r: hu * 0.28, col: 0xCFE4FF, rot: r2 }, at.0, at.1, 8));
            for n in 0..3 {
                let a2 = (n as f32 - 1.0) * 0.5 + if dir > 0.0 { std::f32::consts::PI } else { 0.0 } - 0.4;
                self.fx.push(fx(FxK::Shard { vx: a2.cos() * hu * 0.045, vy: a2.sin() * hu * 0.045, col: 0xE8F0FF }, at.0, at.1, 12));
            }
            self.freeze = self.freeze.max(2);
            let af = &mut self.f[a];
            af.combo = af.combo_max;
            return false;
        }
        let dmg = if self.f[a].buff > 0 { dmg * 1.3 } else { dmg };
        // Cân bằng: bên dẫn máu đánh nhẹ tay hơn, bên bị dẫn đánh đau hơn.
        let lead = (self.f[a].hp - self.f[d].hp) / HP;
        let dmg = if lead > 0.1 { dmg * (1.0 - ((lead - 0.1) * 0.7).min(0.3)) } else if lead < -0.1 { dmg * (1.0 + ((-lead - 0.1) * 0.5).min(0.2)) } else { dmg };
        if self.f[d].armor > 0 && self.f[d].hp - dmg * 0.4 > 0.0 {
            // Giáp cứng: chịu đòn không khựng.
            let f = &mut self.f[d];
            f.hp -= dmg * 0.4;
            f.flash = 0.4;
            f.b.vx += dir * 0.02 * hu;
            self.fx.push(fx(FxK::Star { r: hu * 0.3, col: 0xFFD23F, rot: r2 }, at.0, at.1, 9));
            self.fx.push(fx(FxK::Ring { r: hu * 0.4, col: 0xFFD23F }, at.0, at.1, 9));
            self.freeze = self.freeze.max(2);
            let af = &mut self.f[a];
            af.en = (af.en + 2.0).min(100.0);
            return true;
        }
        let crit = r3 < 0.08 && dmg >= 3.0;
        let dmg = if crit { dmg * 1.8 } else { dmg };
        let heavy = heavy || crit;
        {
            let af = &mut self.f[a];
            af.en = (af.en + 8.0).min(100.0);
        }
        if self.dom.as_ref().is_some_and(|x| x.owner == d) {
            self.dom = None;
        }
        let melee = self.f[a].st == St::Attack;
        let f = &mut self.f[d];
        if melee {
            f.hurt_melee += dmg;
        } else {
            f.hurt_proj += dmg;
        }
        f.hp -= dmg;
        let rally = !f.rally && f.hp > 0.0 && f.hp < HP * 0.25;
        f.flash = if heavy { 1.0 } else if freeze == 0 { 0.5 } else { 0.7 };
        f.en = (f.en + 6.0).min(100.0);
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
            self.fx.push(fx(FxK::Ring { r: hu * 1.2, col: 0xFF3B30 }, at.0, at.1, 20));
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
        self.fx.push(fx(FxK::Star { r: hu * big * 1.5, col: if heavy { 0xFFF1C0 } else { 0xFFE4D8 }, rot: r1 }, at.0, at.1, if heavy { 11 } else { 7 }));
        let ns = if heavy { 7 } else if dmg >= 2.0 { 4 } else { 2 };
        for n in 0..ns {
            let a2 = (n as f32 / ns as f32 - 0.5) * 1.6 + r3 * 0.4 - 0.4 + if dir > 0.0 { 0.0 } else { std::f32::consts::PI };
            let sp = hu * (0.04 + 0.03 * ((n * 7 % 5) as f32 / 4.0));
            let col = if n % 2 == 0 { 0xFFB347 } else { 0xFFF4E0 };
            self.fx.push(fx(FxK::Shard { vx: a2.cos() * sp, vy: a2.sin() * sp - hu * 0.02, col }, at.0, at.1, 14 + n * 2));
        }
        if heavy {
            self.fx.push(fx(FxK::Burst { r: hu * 0.75, rot: r2 }, at.0, at.1, 10));
        }
        if crit {
            self.fx.push(fx(FxK::Ring { r: hu * 0.6, col: 0xFFD23F }, at.0, at.1, 12));
        }
        if heavy && self.f[d].b.ground {
            let (x, y) = (self.f[d].b.x, self.f[d].b.y);
            self.fx.push(fx(FxK::Dust { r: hu * 0.06, vx: dir * hu * 0.01 }, x, y, 18));
        }
        if rally {
            self.rally(d);
        }
        true
    }

    /// Hồi quang: lần đầu tụt dưới 1/4 máu, bùng nổ đầy nội lực và cường hóa.
    fn rally(&mut self, i: usize) {
        let hu = self.hu;
        let r = self.rnd();
        self.slowmo(45, 0.3);
        let f = &mut self.f[i];
        f.rally = true;
        f.en = 100.0;
        f.buff = f.buff.max(RALLY_BUFF);
        f.hp = (f.hp + HP * RALLY_HEAL).min(HP);
        let (x, y) = (f.b.x, f.b.y - hu * 0.5);
        let col = mix(SCARF[i], 0xFFFFFF, 0.35);
        self.shake = self.shake.max(hu * 0.1);
        self.fx.push(fx(FxK::Ring { r: hu * 1.8, col }, x, y, 24));
        self.fx.push(fx(FxK::Ring { r: hu * 1.1, col: 0xFFFFFF }, x, y, 16));
        self.fx.push(fx(FxK::Burst { r: hu * 1.0, rot: r }, x, y, 14));
        for n in 0..12 {
            let a = n as f32 * std::f32::consts::FRAC_PI_6 + r;
            self.fx.push(fx(FxK::Shard { vx: a.cos() * hu * 0.05, vy: a.sin() * hu * 0.05 - hu * 0.03, col }, x, y, 22));
        }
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
            let y0 = s.b.y;
            s.b.x += s.b.vx;
            s.b.y += s.b.vy;
            let g = ground_below(&self.plats, floor, s.b.x, y0);
            if s.b.y >= g {
                s.b.y = g;
                s.b.vy = 0.0;
                s.b.ground = true;
            } else {
                s.b.ground = false;
            }
            s.b.animate(hu, k, false, tick);
        }
        for (owner, dir, at) in hits {
            self.src = Some(Sk::Clone);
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
        let floor = self.floor;
        let segs = [self.f[0].b.segs(hu), self.f[1].b.segs(hu)];
        let foes = [(self.f[0].b.x, self.f[0].b.y), (self.f[1].b.x, self.f[1].b.y)];
        // (người đánh, hướng, sát thương, đẩy, nặng, hất, điểm trúng, phá đỡ, đứng hình)
        let mut hits: Vec<Hit> = Vec::new();
        let mut fxs: Vec<Fx> = Vec::new();
        let mut pulls: Vec<(usize, f32, Option<f32>, f32)> = Vec::new();
        let mut ices: Vec<(usize, f32, P2)> = Vec::new();
        // Vật cản chặn chiêu bay: cột đá (chủ, x0, y0, x1, y1) và lốc hộ thể (chủ, tâm, bán kính).
        let walls: Vec<(usize, f32, f32, f32, f32)> = self.proj.iter().filter(|p| p.k == PK::Pillar && p.gy - p.y > hu * 0.3).map(|p| (p.owner, p.x - hu * 0.22, p.y, p.x + hu * 0.22, p.gy)).collect();
        let guards: [(bool, f32); 2] = [0, 1].map(|k| (self.f[k].st == St::Guard, self.f[k].b.face));
        let shields: Vec<(usize, P2, f32)> = (0..2).filter(|&k| self.f[k].shield > 0).map(|k| (k, (self.f[k].b.x + self.f[k].b.face * hu * 0.42, self.f[k].b.y - hu * 0.5), self.f[k].b.face)).collect();
        let mut shield_hits: Vec<(usize, P2)> = Vec::new();
        let domes: Vec<(usize, P2, f32)> = (0..2).filter(|&k| self.f[k].st == St::Skill && self.f[k].sk == Sk::Dome && self.f[k].t < 44).map(|k| (k, (self.f[k].b.x, self.f[k].b.y - hu * 0.45), hu * 1.0)).collect();
        let mut shake = 0.0f32;
        let (w, h) = (self.w, self.h);
        let tick = self.tick as u32;
        for p in self.proj.iter_mut() {
            p.t += 1;
            p.life -= 1;
            if p.hitcd > 0 {
                p.hitcd -= 1;
            }
            let o = 1 - p.owner;
            let (fx_, fy) = foes[o];
            let active = p.t > p.delay;
            let wob = ((p.t as f32 * 1.7 + p.x * 0.13).sin() * 0.5 + 0.5) * 0.999;
            if matches!(p.k, PK::Star | PK::Fire | PK::Wave | PK::Orb | PK::Ice | PK::Dragon | PK::Boomer) {
                let blocked = walls.iter().any(|&(ow, x0, y0, x1, y1)| ow != p.owner && p.x >= x0 && p.x <= x1 && p.y >= y0 && p.y <= y1)
                    || domes.iter().any(|&(ow, c, r)| ow != p.owner && dist2(c, (p.x, p.y)) < r * r);
                if blocked {
                    p.life = 0;
                    fxs.push(fx(FxK::Smoke { r: hu * 0.1 }, p.x, p.y, 16));
                    continue;
                }
                if let Some(&(sk_o, c, _)) = shields.iter().find(|&&(ow, c, face)| ow != p.owner && dist2(c, (p.x, p.y)) < (hu * 0.5) * (hu * 0.5) && (p.x - c.0) * face > -hu * 0.15) {
                    p.life = 0;
                    shield_hits.push((sk_o, (p.x, p.y)));
                    let _ = c;
                    continue;
                }
            }
            match p.k {
                PK::Star | PK::Fire | PK::Wave | PK::Orb | PK::Ice => {
                    p.x += p.vx;
                    p.y += p.vy;
                    p.rot += 0.45;
                    if p.k == PK::Fire && p.life % 2 == 0 {
                        fxs.push(fx(FxK::Ember { vx: (wob - 0.5) * hu * 0.015, vy: -hu * 0.008, col: if wob < 0.5 { 0xFF6A00 } else { 0xFFC23A } }, p.x - p.vx * 1.5, p.y + p.rot.sin() * p.size * 0.3, 16));
                    }
                    let reach = match p.k {
                        PK::Star => hu * 0.06,
                        PK::Fire => p.size * 0.6,
                        PK::Orb | PK::Ice => p.size * 0.9,
                        _ => p.size * 0.45,
                    };
                    let (gd, gface) = guards[o];
                    if gd && p.k != PK::Ice && sgn(p.vx) == -gface && wob < 0.55 && near(&segs[o], (p.x, p.y)) < reach + hu * 0.15 {
                        // Gạt chiêu bay ngược về phía người bắn.
                        p.owner = o;
                        p.vx = -p.vx * 1.15;
                        p.vy = -p.vy * 0.5 - 0.012 * hu;
                        p.life = p.life.max(60);
                        fxs.push(fx(FxK::Star { r: hu * 0.35, col: 0xCFE4FF, rot: wob }, p.x, p.y, 10));
                        fxs.push(fx(FxK::Ring { r: hu * 0.45, col: 0xFFFFFF }, p.x, p.y, 10));
                        continue;
                    }
                    if near(&segs[o], (p.x, p.y)) < reach {
                        let at = (p.x, p.y);
                        let dir = sgn(p.vx);
                        match p.k {
                            PK::Star => hits.push((p.owner, dir, 3.0, (0.03, 0.0), false, false, at, false, 1, p.sk)),
                            PK::Fire => {
                                hits.push((p.owner, dir, 11.0, (0.12, -0.12), true, true, at, false, 8, p.sk));
                                fxs.push(fx(FxK::Ring { r: hu * 0.8, col: 0xFF7A1A }, at.0, at.1, 14));
                                for n in 0..10 {
                                    let a = n as f32 * 0.628;
                                    fxs.push(fx(FxK::Ember { vx: a.cos() * hu * 0.03, vy: a.sin() * hu * 0.03, col: 0xFF8A1E }, at.0, at.1, 20));
                                }
                            }
                            PK::Orb => hits.push((p.owner, dir, 2.5, (0.03, 0.0), false, false, at, false, 1, p.sk)),
                            PK::Ice => ices.push((p.owner, dir, at)),
                            _ if p.size < 0.35 * hu => hits.push((p.owner, dir, 4.0, (0.05, -0.02), false, false, at, false, 3, p.sk)),
                            _ => hits.push((p.owner, dir, 8.0, (0.1, -0.06), true, true, at, false, 6, p.sk)),
                        }
                        p.life = 0;
                    }
                }
                PK::Dragon => {
                    let (tx, ty) = (fx_, fy - hu * 0.5);
                    let (dx, dy) = (tx - p.x, ty - p.y);
                    let l = (dx * dx + dy * dy).sqrt().max(1.0);
                    let sp = 0.11 * hu;
                    let turn = if p.t < 12 { 0.04 } else { 0.1 };
                    p.vx += (dx / l * sp - p.vx) * turn;
                    p.vy += (dy / l * sp - p.vy) * turn;
                    let v = (p.vx * p.vx + p.vy * p.vy).sqrt().max(0.01);
                    p.vx *= sp / v;
                    p.vy *= sp / v;
                    let wig = (p.t as f32 * 0.3).cos() * 0.035 * hu;
                    p.x += p.vx - p.vy / sp * wig;
                    p.y += p.vy + p.vx / sp * wig;
                    p.trail.insert(0, (p.x, p.y));
                    p.trail.truncate(20);
                    if p.t % 2 == 0 {
                        let q = p.trail[p.trail.len() - 1];
                        fxs.push(fx(FxK::Ember { vx: (wob - 0.5) * hu * 0.02, vy: -hu * 0.01, col: if wob < 0.5 { 0xFF5A00 } else { 0xFFC23A } }, q.0, q.1, 18));
                    }
                    if near(&segs[o], (p.x, p.y)) < p.size * 0.9 {
                        let at = (p.x, p.y);
                        hits.push((p.owner, sgn(p.vx), 13.0, (0.14, -0.15), true, true, at, false, 9, p.sk));
                        fxs.push(fx(FxK::Ring { r: hu * 1.1, col: 0xFF6A00 }, at.0, at.1, 16));
                        for n in 0..12 {
                            let a = n as f32 * 0.524;
                            fxs.push(fx(FxK::Ember { vx: a.cos() * hu * 0.04, vy: a.sin() * hu * 0.04, col: 0xFF8A1E }, at.0, at.1, 22));
                        }
                        shake = shake.max(hu * 0.08);
                        p.life = 0;
                    }
                }
                PK::Tornado => {
                    p.x += p.vx;
                    p.rot += 0.5;
                    if p.x < 0.0 || p.x > w {
                        p.life = 0;
                    }
                    if p.t % 4 == 0 {
                        fxs.push(fx(FxK::Dust { r: hu * 0.05, vx: -p.vx * 0.3 }, p.x, p.gy, 16));
                    }
                    let inside = (fx_ - p.x).abs() < p.size * 0.9 && fy > p.gy - hu * 1.6 && fy < p.gy + hu * 0.2;
                    if inside && p.hitcd == 0 {
                        hits.push((p.owner, sgn(p.vx), 1.8, (0.0, -0.1), false, true, (fx_, fy - hu * 0.5), true, 0, p.sk));
                        p.hitcd = 7;
                    }
                    if inside {
                        pulls.push((o, p.x, None, 0.25));
                    }
                }
                PK::Hole => {
                    if active {
                        pulls.push((o, p.x, Some(p.y + hu * 0.45), 0.05));
                        let d = near(&segs[o], (p.x, p.y));
                        if p.hitcd == 0 && d < p.size * 1.4 {
                            hits.push((p.owner, sgn(fx_ - p.x), 1.3, (0.0, 0.0), false, false, (p.x, p.y), true, 0, p.sk));
                            p.hitcd = 8;
                        }
                        if p.life == 1 {
                            if d < p.size * 2.6 {
                                hits.push((p.owner, sgn(fx_ - p.x), 10.0, (0.1, -0.2), true, true, (p.x, p.y), true, 10, p.sk));
                            }
                            fxs.push(fx(FxK::Ring { r: hu * 1.8, col: 0xB07CFF }, p.x, p.y, 18));
                            fxs.push(fx(FxK::Ring { r: hu * 1.0, col: 0xFFFFFF }, p.x, p.y, 12));
                            shake = shake.max(hu * 0.1);
                        }
                    }
                    if p.t % 2 == 0 {
                        let a = p.t as f32 * 2.4;
                        let rr = p.size * 3.0;
                        fxs.push(fx(FxK::Ember { vx: -a.cos() * rr / 12.0, vy: -a.sin() * rr / 12.0, col: 0xB07CFF }, p.x + a.cos() * rr, p.y + a.sin() * rr, 11));
                    }
                }
                PK::Sword => {
                    if active && p.vy >= 0.0 {
                        p.vy = 0.34 * hu;
                        p.y += p.vy;
                        if p.hitcd == 0 && near(&segs[o], (p.x, p.y)) < hu * 0.09 {
                            hits.push((p.owner, sgn(fx_ - p.x), 4.0, (0.0, -0.03), false, false, (p.x, p.y), false, 2, p.sk));
                            p.hitcd = 9999;
                        }
                        if p.y >= p.gy + p.size * 0.12 {
                            p.y = p.gy + p.size * 0.12;
                            p.vy = -1.0;
                            p.life = p.life.min(26);
                            fxs.push(fx(FxK::Dust { r: hu * 0.04, vx: 0.0 }, p.x, p.gy, 14));
                            shake = shake.max(hu * 0.02);
                        }
                    }
                }
                PK::Spike => {
                    if p.t == p.delay + 1 {
                        fxs.push(fx(FxK::Dust { r: hu * 0.05, vx: 0.0 }, p.x, p.gy, 16));
                        shake = shake.max(hu * 0.03);
                    }
                    if p.t > p.delay && p.t <= p.delay + 8 && p.hitcd == 0 && (fx_ - p.x).abs() < hu * 0.3 && fy > p.gy - p.size * 1.3 && fy < p.gy + hu * 0.2 {
                        hits.push((p.owner, sgn(fx_ - p.x + 0.01), 5.0, (0.03, -0.17), false, true, (fx_, p.gy - p.size * 0.6), true, 3, p.sk));
                        p.hitcd = 9999;
                    }
                }
                PK::Strike => {
                    if p.t < p.delay - 8 {
                        p.x += (fx_ - p.x).clamp(-0.03 * hu, 0.03 * hu);
                        p.gy = ground_below(&self.plats, floor, p.x, fy - hu * 0.3);
                    }
                    if p.t == p.delay {
                        shake = shake.max(hu * 0.08);
                        fxs.push(fx(FxK::Ring { r: hu * 0.9, col: 0x9FD8FF }, p.x, p.gy, 14));
                        for n in 0..4u32 {
                            fxs.push(fx(FxK::Bolt { len: hu * 0.5, seed: tick.wrapping_mul(97) + n * 131 }, p.x, p.gy - hu * 0.1, 10));
                        }
                        if (fx_ - p.x).abs() < p.size && fy > p.gy - hu * 3.0 && fy <= p.gy + hu * 0.3 {
                            hits.push((p.owner, sgn(fx_ - p.x + 0.01), 9.0, (0.04, -0.15), true, true, (fx_, fy - hu * 0.5), true, 7, p.sk));
                        }
                    }
                }
                PK::Tide => {
                    p.x += p.vx;
                    p.rot += 0.3;
                    if p.x < -hu || p.x > w + hu {
                        p.life = 0;
                    }
                    let dir = sgn(p.vx);
                    if p.t % 3 == 0 {
                        fxs.push(fx(FxK::Ember { vx: dir * hu * 0.02 * wob, vy: -hu * (0.02 + 0.02 * wob), col: 0xCFEFFF }, p.x + dir * p.size * 0.1, p.gy - p.size * (0.7 + 0.2 * wob), 18));
                    }
                    let inside = (fx_ - (p.x - dir * p.size * 0.4)).abs() < p.size * 0.6 && fy > p.gy - p.size * 1.3 && fy < p.gy + hu * 0.2;
                    if inside {
                        if p.hitcd == 0 {
                            hits.push((p.owner, dir, 3.0, (0.08, -0.04), false, false, (fx_, fy - hu * 0.5), true, 1, p.sk));
                            p.hitcd = 10;
                        }
                        pulls.push((o, p.x + dir * p.size * 0.1, None, 0.25));
                    }
                }
                PK::Pillar => {
                    let ht = p.size * (p.t as f32 / 5.0).min(1.0) * (p.life as f32 / 14.0).min(1.0);
                    p.y = p.gy - ht;
                    if p.t <= 7 && p.hitcd == 0 && (fx_ - p.x).abs() < hu * 0.32 && fy > p.gy - ht - hu * 0.3 && fy < p.gy + hu * 0.2 {
                        hits.push((p.owner, sgn(fx_ - p.x + 0.01), 8.0, (0.05, -0.2), true, true, (fx_, p.gy - ht), true, 5, p.sk));
                        p.hitcd = 9999;
                    }
                    if p.t == 1 {
                        for s in [-1.0, 1.0] {
                            fxs.push(fx(FxK::Dust { r: hu * 0.07, vx: s * hu * 0.015 }, p.x, p.gy, 20));
                        }
                    }
                    if p.life == 14 {
                        for n in 0..6 {
                            let a = n as f32 * 0.5 + 0.4;
                            fxs.push(fx(FxK::Rock { vx: a.cos() * hu * 0.03, vy: -hu * 0.04 * a.sin(), gy: p.gy }, p.x, p.gy - p.size * (n as f32 / 6.0), 30));
                        }
                    }
                }
                PK::Crow => {
                    p.rot += 0.45;
                    if p.t > 14 {
                        let (tx, ty) = (foes[o].0, foes[o].1 - hu * 0.5);
                        let (dx, dy) = (tx - p.x, ty - p.y);
                        let l = (dx * dx + dy * dy).sqrt().max(1.0);
                        let sp = 0.15 * hu;
                        p.vx += (dx / l * sp - p.vx) * 0.07;
                        p.vy += (dy / l * sp - p.vy) * 0.07;
                    } else {
                        p.vy += 0.006 * hu;
                        p.vx *= 0.97;
                    }
                    p.x += p.vx;
                    p.y += p.vy;
                    if near(&segs[o], (p.x, p.y)) < p.size * 0.45 {
                        hits.push((p.owner, sgn(p.vx), 4.0, (0.04, -0.03), false, false, (p.x, p.y), false, 2, p.sk));
                        p.life = 0;
                        for n in 0..4 {
                            let a = n as f32 * 1.57 + p.rot;
                            fxs.push(fx(FxK::Ink { vx: a.cos() * hu * 0.04, vy: a.sin() * hu * 0.04 - hu * 0.03, r: hu * 0.02, col: INK, land: false }, p.x, p.y, 200));
                        }
                    } else if p.life == 1 {
                        fxs.push(fx(FxK::Smoke { r: hu * 0.12 }, p.x, p.y, 16));
                    }
                }
                PK::Boomer => {
                    p.rot += 0.7;
                    let dir = p.gy;
                    if p.delay == 0 {
                        p.vx -= dir * 0.006 * hu;
                        p.vy *= 0.97;
                        if p.vx * dir <= 0.0 {
                            p.delay = 1;
                            p.hitcd = 0;
                        }
                    } else {
                        let (tx, ty) = (foes[p.owner].0, foes[p.owner].1 - hu * 0.55);
                        let (dx, dy) = (tx - p.x, ty - p.y);
                        let l = (dx * dx + dy * dy).sqrt().max(1.0);
                        let sp = (p.vx * p.vx + p.vy * p.vy).sqrt().max(0.02 * hu).min(0.18 * hu) + 0.006 * hu;
                        p.vx += (dx / l * sp - p.vx) * 0.25;
                        p.vy += (dy / l * sp - p.vy) * 0.25;
                        if l < hu * 0.3 {
                            p.life = 0;
                        }
                    }
                    p.x += p.vx;
                    p.y += p.vy;
                    if p.hitcd == 0 && near(&segs[o], (p.x, p.y)) < p.size * 0.6 {
                        hits.push((p.owner, sgn(p.vx), 4.0, (0.05, -0.03), false, false, (p.x, p.y), false, 2, p.sk));
                        p.hitcd = 30;
                    }
                }
                PK::Crack if p.delay == 0 => {
                    p.x += p.vx;
                    if p.t % 2 == 0 {
                        let j = (wob - 0.5) * hu * 0.05;
                        p.trail.push((p.x, p.gy - hu * 0.01 + j * 0.3));
                    }
                    if p.t % 4 == 0 {
                        fxs.push(fx(FxK::Dust { r: hu * 0.035, vx: 0.0 }, p.x, p.gy, 12));
                    }
                    let g2 = ground_below(&self.plats, floor, p.x, p.gy - 2.0);
                    let hit_now = (fx_ - p.x).abs() < hu * 0.3 && fy > p.gy - hu * 0.6 && fy < p.gy + hu * 0.2;
                    if hit_now || (g2 - p.gy).abs() > 2.0 || p.x < 0.0 || p.x > w || p.life == 1 {
                        if hit_now {
                            hits.push((p.owner, sgn(p.vx), 9.0, (0.04, -0.2), true, true, (fx_, fy - hu * 0.3), true, 7, p.sk));
                        }
                        fxs.push(fx(FxK::Ring { r: hu * 0.8, col: 0xFF9A3A }, p.x, p.gy, 14));
                        for n in 0..8 {
                            let a = n as f32 * 0.39 + 0.2;
                            fxs.push(fx(FxK::Rock { vx: a.cos() * hu * 0.04, vy: -hu * (0.08 + a.sin() * 0.06), gy: p.gy }, p.x, p.gy - 2.0, 36));
                        }
                        shake = shake.max(hu * 0.08);
                        p.life = p.life.min(14);
                        p.vx = 0.0;
                        p.delay = 9999;
                    }
                }
                PK::Crack => {}
                PK::Hand => {
                    if active && p.vy >= 0.0 {
                        p.vy = (p.vy + 0.03 * hu).min(0.5 * hu);
                        p.y += p.vy;
                        let bottom = p.y + p.size * 0.35;
                        if p.hitcd == 0 && (fx_ - p.x).abs() < p.size * 0.85 && bottom >= fy - hu * 1.0 && p.y < fy {
                            hits.push((p.owner, sgn(fx_ - p.x + 0.01), 16.0, (0.04, -0.04), true, true, (fx_, fy - hu * 0.6), true, 10, p.sk));
                            p.hitcd = 9999;
                        }
                        if bottom >= p.gy {
                            p.y = p.gy - p.size * 0.35;
                            p.vy = -1.0;
                            p.life = p.life.min(30);
                            shake = shake.max(hu * 0.15);
                            for s in [-1.0, 1.0] {
                                for k in 0..3 {
                                    fxs.push(fx(FxK::Dust { r: hu * (0.09 - k as f32 * 0.02), vx: s * hu * 0.02 }, p.x + s * (0.3 + k as f32 * 0.35) * p.size, p.gy, 22));
                                }
                            }
                            for n in 0..8 {
                                let a = n as f32 * 0.4 + 0.3;
                                fxs.push(fx(FxK::Rock { vx: (a.cos() * 1.5) * hu * 0.04, vy: -hu * (0.06 + a.sin().abs() * 0.06), gy: p.gy }, p.x, p.gy - 2.0, 40));
                            }
                        }
                    }
                }
            }
            if p.x < -2.0 * hu || p.x > w + 2.0 * hu || p.y < -6.0 * hu || p.y > h + hu {
                p.life = 0;
            }
        }
        self.proj.retain(|p| p.life > 0);
        self.fx.extend(fxs);
        for (k, at) in shield_hits {
            let f = &mut self.f[k];
            f.shield_hp -= 1;
            f.shield_fl = 1.0;
            if f.shield_hp <= 0 {
                f.shield = 0;
                for n in 0..10 {
                    let a = n as f32 * 0.628;
                    self.fx.push(fx(FxK::Shard { vx: a.cos() * hu * 0.06, vy: a.sin() * hu * 0.06, col: 0x9FF0FF }, at.0, at.1, 22));
                }
            }
            self.fx.push(fx(FxK::Star { r: hu * 0.3, col: 0x9FF0FF, rot: at.0 * 0.01 }, at.0, at.1, 9));
        }
        self.shake = self.shake.max(shake);
        for (d, x, y, k) in pulls {
            let f = &mut self.f[d];
            if f.ko || matches!(f.st, St::Held | St::Down | St::GetUp) {
                continue;
            }
            f.b.x += (x - f.b.x) * k;
            if let Some(y) = y {
                if matches!(f.st, St::Hurt | St::Air) {
                    f.b.vy = (y - f.b.y) * 0.08;
                    f.b.ground = false;
                    f.plat = None;
                }
            }
        }
        for (owner, dir, dmg, kb, heavy, launch, at, unblock, freeze, src) in hits {
            self.src = src;
            self.apply_hit(owner, 1 - owner, dir, dmg, kb, heavy, launch, at, unblock, freeze);
        }
        for (owner, dir, at) in ices {
            let d = 1 - owner;
            self.fx.push(fx(FxK::Ring { r: hu * 0.7, col: 0xBFEFFF }, at.0, at.1, 14));
            self.src = Some(Sk::Freeze);
            if self.apply_hit(owner, d, dir, 5.0, (0.0, 0.0), false, false, at, false, 4) && !self.f[d].ko {
                let f = &mut self.f[d];
                f.set(St::Hurt);
                f.frozen = 100;
                f.stun = 100;
                f.b.vx = 0.0;
                f.b.pose[SPIN] = 0.0;
            }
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
        let (plats, floor) = (&self.plats, self.floor);
        for e in self.fx.iter_mut() {
            e.t += 1;
            match &mut e.k {
                FxK::Ink { vx, vy, land, .. } => {
                    if !*land {
                        let y0 = e.y;
                        *vy += GRAV * hu * 0.8;
                        e.x += *vx;
                        e.y += *vy;
                        let g = ground_below_solid(plats, floor, e.x, y0);
                        if e.y >= g {
                            e.y = g;
                            *land = true;
                            e.life = e.t + 150;
                        }
                    }
                }
                FxK::Shard { vx, vy, .. } => {
                    *vy += GRAV * hu * 0.7;
                    *vx *= 0.96;
                    e.x += *vx;
                    e.y += *vy;
                }
                FxK::Feather { vx, vy, rot, .. } => {
                    *vy = (*vy + GRAV * hu * 0.15).min(hu * 0.012);
                    *vx *= 0.95;
                    let sway = (e.t as f32 * 0.09 + *rot * 3.0).sin();
                    e.x += *vx + sway * hu * 0.008;
                    e.y += *vy;
                    *rot += sway * 0.03;
                }
                FxK::Dust { vx, .. } => {
                    e.x += *vx;
                    *vx *= 0.9;
                    e.y -= hu * 0.002;
                }
                FxK::Log { vy, rot, gy } => {
                    *vy += GRAV * hu;
                    e.y = (e.y + *vy).min(*gy - hu * 0.05);
                    *rot += 0.12;
                }
                FxK::Ember { vx, vy, .. } => {
                    e.x += *vx;
                    e.y += *vy;
                    *vx *= 0.92;
                    *vy *= 0.92;
                }
                FxK::Rock { vx, vy, gy } => {
                    *vy += GRAV * hu;
                    e.x += *vx;
                    e.y += *vy;
                    if e.y > *gy {
                        e.y = *gy;
                        *vy = -*vy * 0.3;
                        *vx *= 0.6;
                    }
                }
                _ => {}
            }
        }
        self.fx.retain(|e| e.t < e.life);
    }

    // ------------------------------------------------------------------ chuột

    /// Trúng đòn giả để xem hiệu ứng (chạy thử).
    #[allow(dead_code)]
    pub fn demo_hit(&mut self, heavy: bool) {
        let (a, d) = (0, 1);
        let hu = self.hu;
        self.f[d].hp = HP;
        self.f[d].subst_cd = 999;
        let at = (self.f[d].b.x - hu * 0.1, self.f[d].b.y - hu * 0.6);
        self.apply_hit(a, d, 1.0, if heavy { 10.0 } else { 3.0 }, (0.05, -0.05), heavy, false, at, true, 0);
    }

    #[allow(dead_code)]
    pub fn set_dumb(&mut self, i: usize) {
        self.f[i].dumb = true;
    }

    #[allow(dead_code)]
    pub fn dbg(&self, i: usize) -> String {
        let f = &self.f[i];
        format!("{:?} t{} x{:.0} y{:.0} g{} sk{:?} nav{:?} wall{}", f.st, f.t, f.b.x, f.b.y, f.b.ground, f.sk as u8, f.nav.map(|n| n.x as i32), f.wall.is_some())
    }

    /// Điểm giữa hai võ sĩ (để chạy thử / quay phim).
    #[allow(dead_code)]
    pub fn center(&self) -> f32 {
        (self.f[0].b.x + self.f[1].b.x) / 2.0
    }

    /// Đo thời gian vẽ từng phần (để tìm khung vẽ chậm).
    #[allow(dead_code)]
    pub fn prof_parts(&self, cv: &mut Canvas) -> String {
        let mut out = Vec::new();
        for (k, e) in self.fx.iter().enumerate() {
            let t = std::time::Instant::now();
            draw_fx(cv, e, self.hu);
            out.push((t.elapsed().as_secs_f64() * 1000.0, format!("fx{} {}", k, match &e.k { FxK::Ink { .. } => "Ink", FxK::Log { .. } => "Log", FxK::Smoke { .. } => "Smoke", FxK::Dust { .. } => "Dust", FxK::Shard { .. } => "Shard", _ => "?" })));
        }
        for i in 0..2 {
            let t = std::time::Instant::now();
            self.draw_fighter(cv, i);
            out.push((t.elapsed().as_secs_f64() * 1000.0, format!("fighter{}", i)));
            let t = std::time::Instant::now();
            self.draw_bars(cv, i);
            out.push((t.elapsed().as_secs_f64() * 1000.0, format!("bars{}", i)));
        }
        for p in &self.proj {
            let t = std::time::Instant::now();
            draw_proj(cv, p, self.hu);
            out.push((t.elapsed().as_secs_f64() * 1000.0, format!("proj{}", p.k as u8)));
        }
        out.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
        out.iter().take(4).map(|(t, n)| format!("{n}:{t:.1}")).collect::<Vec<_>>().join(" ")
    }

    /// Liệt kê hiệu ứng / đạn đang có (để tìm khung vẽ chậm).
    #[allow(dead_code)]
    pub fn census(&self) -> String {
        let mut m: std::collections::BTreeMap<String, usize> = Default::default();
        for e in &self.fx {
            let n = format!("{:?}", std::mem::discriminant(&e.k));
            let name = match &e.k {
                FxK::Spark { .. } => "Spark", FxK::Dust { .. } => "Dust", FxK::Smoke { .. } => "Smoke", FxK::Ring { .. } => "Ring",
                FxK::Log { .. } => "Log", FxK::Bolt { .. } => "Bolt", FxK::Ember { .. } => "Ember", FxK::Rock { .. } => "Rock",
                FxK::Speed { .. } => "Speed", FxK::Fist { .. } => "Fist", FxK::Star { .. } => "Star", FxK::Shard { .. } => "Shard",
                FxK::Burst { .. } => "Burst", FxK::Ink { .. } => "Ink", FxK::Brush { .. } => "Brush", FxK::Glass { .. } => "Glass", FxK::Enso { .. } => "Enso", FxK::Feather { .. } => "Feather",
            };
            let _ = n;
            *m.entry(name.to_string()).or_default() += 1;
        }
        for p in &self.proj {
            *m.entry(format!("P{}", p.k as u8)).or_default() += 1;
        }
        let bb: Vec<String> = (0..2).map(|i| { let f = &self.f[i]; let (x0, y0, x1, y1) = f.b.bbox(self.hu); format!("bb({:.0},{:.0},{:.0},{:.0}) fr{} fl{:.2} sh{} ar{} t{} trail{:?} wt{} buff{} link{}", x0, y0, x1, y1, f.frozen, f.flash, f.shield, f.armor, f.t, f.trail.iter().map(|p| (p.0 as i32, p.1 as i32)).collect::<Vec<_>>(), f.wtrail.len(), f.buff, f.link.is_some()) }).collect();
        let ink: Vec<String> = self.fx.iter().filter_map(|e| if let FxK::Ink { vx, vy, r, land, .. } = &e.k { Some(format!("({:.0},{:.0} v{:.0},{:.0} r{:.1} {})", e.x, e.y, vx, vy, r, land)) } else { None }).take(4).collect();
        format!("{:?} dom={} sk=[{:?} {:?}] st=[{:?} {:?}] {:?} {:?}", m, self.dom.is_some(), self.f[0].sk, self.f[1].sk, self.f[0].st, self.f[1].st, bb, ink)
    }

    #[allow(dead_code)]
    pub fn center_y(&self) -> f32 {
        (self.f[0].b.y + self.f[1].b.y) / 2.0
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
        f.sealed = 0;
        f.forced = Some(s);
        f.en = f.en.max(SKILLS.iter().find(|x| x.0 == s).map(|x| x.2).unwrap_or(0.0));
        f.think = 0;
    }

    // ------------------------------------------------------------------ vẽ

    pub fn render(&self, cv: &mut Canvas) {
        let hu = self.hu;
        let sh = self.shake;
        cv.shake = if sh > 0.4 { ((self.tick as f32 * 2.7).sin() * sh, (self.tick as f32 * 3.9).cos() * sh * 0.5) } else { (0.0, 0.0) };
        cv.vivid = VIV;
        if let Some(d) = &self.dom {
            self.draw_domain(cv, d);
        }
        cv.vivid = (1.0, 1.0);
        for e in &self.fx {
            if matches!(e.k, FxK::Dust { .. } | FxK::Speed { .. } | FxK::Enso { .. } | FxK::Ink { land: true, .. }) {
                draw_fx(cv, &self.lag_fx(e), hu);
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
        cv.vivid = VIV;
        for p in self.proj.iter().filter(|p| p.k == PK::Hole) {
            draw_proj(cv, &self.lag_proj(p), hu);
        }
        cv.vivid = (1.0, 1.0);
        // Bóng đổ dưới chân: nhỏ và nhạt dần khi bay cao.
        for i in 0..2 {
            let f = &self.f[i];
            if f.under() || self.wing[i] > 0.3 {
                continue;
            }
            let g = self.gnd(i);
            let k = (1.0 - (g - f.b.y).max(0.0) / (hu * 3.0)).clamp(0.25, 1.0);
            cv.ellipse(f.b.x, g, hu * 0.34 * k, hu * 0.055 * k, 0x000000, 0.28 * k);
        }
        for i in 0..2 {
            cv.vivid = VIV;
            self.draw_fighter(cv, i);
        }
        cv.vivid = VIV;
        for p in self.proj.iter().filter(|p| p.k != PK::Hole) {
            draw_proj(cv, &self.lag_proj(p), hu);
        }
        for e in &self.fx {
            if !matches!(e.k, FxK::Dust { .. } | FxK::Speed { .. } | FxK::Enso { .. } | FxK::Ink { land: true, .. }) {
                draw_fx(cv, &self.lag_fx(e), hu);
            }
        }
        cv.shake = (0.0, 0.0);
        cv.vivid = (1.0, 1.0);
        if self.show_hp {
            for i in 0..2 {
                self.draw_bars(cv, i);
            }
        }
        for f in &self.f {
            let (x0, y0, x1, y1) = f.b.bbox(hu);
            cv.hit_area(x0, y0, x1, y1);
        }
    }

    /// Phần còn thiếu tới bước mô phỏng kế khi quay chậm (0 = không quay chậm).
    fn lag(&self) -> f32 {
        if self.slow > 0 {
            (1.0 - self.slow_acc).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Đạn lùi lại theo vận tốc cho khớp khung đang nội suy, để quay chậm không bị giật.
    fn lag_proj<'a>(&self, p: &'a Proj) -> std::borrow::Cow<'a, Proj> {
        let l = self.lag();
        if l <= 0.0 || p.delay > 0 || matches!(p.k, PK::Hole | PK::Pillar | PK::Spike | PK::Strike | PK::Hand) {
            return std::borrow::Cow::Borrowed(p);
        }
        let mut q = p.clone();
        q.x -= p.vx * l;
        q.y -= p.vy * l;
        std::borrow::Cow::Owned(q)
    }

    fn lag_fx<'a>(&self, e: &'a Fx) -> std::borrow::Cow<'a, Fx> {
        let l = self.lag();
        let v = match &e.k {
            FxK::Shard { vx, vy, .. } | FxK::Ember { vx, vy, .. } | FxK::Rock { vx, vy, .. } | FxK::Feather { vx, vy, .. } => (*vx, *vy),
            FxK::Ink { vx, vy, land: false, .. } => (*vx, *vy),
            FxK::Dust { vx, .. } => (*vx, 0.0),
            _ => return std::borrow::Cow::Borrowed(e),
        };
        if l <= 0.0 {
            return std::borrow::Cow::Borrowed(e);
        }
        let mut q = e.clone();
        q.x -= v.0 * l;
        q.y -= v.1 * l;
        std::borrow::Cow::Owned(q)
    }

    /// Dáng để vẽ: khi quay chậm thì nội suy giữa hai bước mô phỏng cho mượt.
    fn disp(&self, i: usize) -> Body {
        let cur = &self.f[i].b;
        let t = self.slow_acc;
        if self.slow == 0 || t <= 0.0 {
            return cur.clone();
        }
        let p = &self.prevb[i];
        let mut b = cur.clone();
        let l = |a: f32, c: f32| a + (c - a) * t;
        if (cur.x - p.x).abs() < self.hu * 2.0 && (cur.y - p.y).abs() < self.hu * 2.0 {
            b.x = l(p.x, cur.x);
            b.y = l(p.y, cur.y);
            for k in 0..b.pose.len() {
                let dd = (cur.pose[k] - p.pose[k] + 180.0).rem_euclid(360.0) - 180.0;
                b.pose[k] = cur.pose[k] - dd * (1.0 - t);
            }
            for k in 0..b.scarf.len() {
                b.scarf[k] = (l(p.scarf[k].0, cur.scarf[k].0), l(p.scarf[k].1, cur.scarf[k].1));
            }
        }
        b
    }

    fn draw_fighter(&self, cv: &mut Canvas, i: usize) {
        let hu = self.hu;
        let f = &self.f[i];
        let mut bd = self.disp(i);
        let hover = is_sky(f.plat) && f.b.ground;
        if hover {
            // Thân nhấc lên khi cánh đập xuống, chùng xuống khi cánh nâng.
            let q = self.wph[i];
            let flap = (q - 0.45 * q.cos()).sin();
            bd.y -= hu * (0.12 - 0.06 * flap);
            // Nghiêng người theo hướng lướt.
            bd.pose[SPIN] += (bd.vx / hu * 120.0 * bd.face).clamp(-18.0, 18.0);
        }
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
            cv.glow_line(p.0, p.1, q.0, q.1, r * (1.2 + 2.0 * t), mix(SCARF[i], 0xFFFFFF, 0.35), 0.35 * t);
            cv.line(p.0, p.1, q.0, q.1, r * (0.6 + 1.4 * t), 0xF2F4F8, 0.7 * t);
        }
        if f.buff > 0 {
            // Hào quang bộc phát.
            let (pl, j) = bd.place(hu);
            let col = mix(SCARF[i], 0xFFFFFF, 0.2);
            let fade = (f.buff as f32 / 60.0).min(1.0);
            let tk = self.tick as f32;
            for (k, q) in [j.head, j.neck, j.hip, j.knee_f, j.knee_b].iter().enumerate() {
                let p = pl.pt(*q);
                let fl = 0.75 + 0.25 * (tk * 0.7 + k as f32 * 1.9).sin();
                cv.glow_disc(p.0, p.1 - hu * 0.05, hu * 0.3 * fl, col, 0.3 * fade);
            }
        }
        let skill = |k: Sk| f.st == St::Skill && f.sk == k;
        let hidden = f.under();
        let diving = skill(Sk::InkDive) && hidden;
        if skill(Sk::Dome) && f.t < 44 {
            let (cx, cy) = (bd.x, bd.y - hu * 0.45);
            let g = (f.t as f32 / 5.0).min(1.0);
            let r = hu * 0.95 * g;
            cv.glow_disc(cx, cy, r * 1.1, 0xBFE6FF, 0.25);
            cv.ring(cx, cy, r, (hu * 0.02).max(1.2), 0xE8F6FF, 0.8, true);
            for k in 0..5 {
                let a0 = self.tick as f32 * 0.5 + k as f32 * 1.257;
                cv.arc(cx, cy, r * (0.75 + 0.05 * k as f32), (hu * 0.015).max(1.0), a0, a0 + 0.9, 0xFFFFFF, 0.7, false);
            }
        }
        // Báo hiệu tung chiêu: vòng sáng màu khăn co lại, đốm sáng hội tụ.
        if f.st == St::Skill && f.t < 14 && !hidden {
            let k = f.t as f32 / 14.0;
            let (cx, cy) = (bd.x, bd.y - hu * 0.5);
            let col = mix(sk_col(f.sk), SCARF[i], 0.3);
            cv.glow_disc(cx, cy, hu * 0.75, col, 0.3 * (1.0 - k));
            cv.ring(cx, cy, hu * (1.1 - 0.7 * k), (hu * 0.014).max(1.0), col, 0.15 + 0.7 * (1.0 - k), true);
            for n in 0..6 {
                let a = n as f32 * std::f32::consts::FRAC_PI_3 + self.tick as f32 * 0.06;
                let rr = hu * (1.0 - 0.8 * k);
                cv.glow_disc(cx + a.cos() * rr, cy + a.sin() * rr, hu * 0.06, col, 0.8 * (1.0 - k));
            }
        }
        // Khung hình va chạm: trúng đòn nặng thì toàn thân rực sáng trong lúc khựng hình.
        if f.flash > 0.6 && !hidden {
            let (pl, j) = bd.place(hu);
            let col = mix(0xFF5A2A, 0xFFF4D0, ((f.flash - 0.6) * 2.5).min(1.0));
            let segs = [(j.hip, j.neck), (j.neck, j.head), (j.shoulder, j.elbow_f), (j.elbow_f, j.hand_f), (j.shoulder, j.elbow_b), (j.elbow_b, j.hand_b), (j.hip, j.knee_f), (j.knee_f, j.foot_f), (j.hip, j.knee_b), (j.knee_b, j.foot_b)];
            for (a, b) in segs {
                let (p, q) = (pl.pt(a), pl.pt(b));
                cv.glow_line(p.0, p.1, q.0, q.1, hu * 0.1, col, 0.55 * f.flash);
            }
        }
        let viv = cv.vivid;
        cv.vivid = (1.0, 1.0);
        if !diving && !hidden {
            self.draw_wings(cv, i, &bd);
        }
        if diving {
            // Độn thổ thành vũng mực trườn trên mặt đất.
            let w = hu * (0.32 + 0.05 * (self.tick as f32 * 0.4).sin());
            cv.ellipse(bd.x, bd.y, w + hu * 0.03, hu * 0.08, RIM, 0.7);
            cv.ellipse(bd.x, bd.y, w, hu * 0.06, INK, 0.95);
            cv.ellipse(bd.x - bd.face * hu * 0.12, bd.y - hu * 0.01, hu * 0.08, hu * 0.03, SCARF[i], 0.9);
        } else if hidden {
            draw_body(cv, &bd, hu, SCARF[i], 0.0, 0.07, None, false, 0x9AA4B0);
        } else {
            draw_body(cv, &bd, hu, SCARF[i], f.flash, 1.0, f.wpn, true, INK);
        }
        cv.vivid = viv;
        // Bị phong ấn: ấn mực khoanh quanh đầu.
        if f.sealed > 0 && !hidden {
            let (pl, j) = bd.place(hu);
            let p = pl.pt(j.head);
            let al = (f.sealed as f32 / 20.0).min(1.0);
            let a0 = self.tick as f32 * 0.08;
            cv.arc(p.0, p.1, hu * 0.2, (hu * 0.02).max(1.2), a0, a0 + 5.2, INK, 0.85 * al, false);
            cv.line(p.0 - hu * 0.1, p.1 - hu * 0.1, p.0 + hu * 0.1, p.1 + hu * 0.1, (hu * 0.012).max(1.0), 0xC0392B, 0.9 * al);
            cv.line(p.0 + hu * 0.1, p.1 - hu * 0.1, p.0 - hu * 0.1, p.1 + hu * 0.1, (hu * 0.012).max(1.0), 0xC0392B, 0.9 * al);
        }
        // Đang nối combo: nắm tay rực màu khăn.
        if f.link.is_some() && !hidden {
            let (pl, j) = bd.place(hu);
            let p = pl.pt(j.hand_f);
            let pulse = 0.8 + 0.2 * (self.tick as f32 * 0.6).sin();
            cv.glow_disc(p.0, p.1, hu * 0.16 * pulse, mix(SCARF[i], 0xFFFFFF, 0.4), 0.7);
        }
        if f.armor > 0 && !hidden {
            let (pl, j) = bd.place(hu);
            let fade = (f.armor as f32 / 40.0).min(1.0);
            let pulse = 0.7 + 0.3 * (self.tick as f32 * 0.25).sin();
            for q in [j.head, j.neck, j.hip, j.hand_f, j.hand_b, j.foot_f, j.foot_b, j.knee_f, j.knee_b, j.elbow_f, j.elbow_b] {
                let p = pl.pt(q);
                cv.glow_disc(p.0, p.1, hu * 0.09 * pulse, 0xFFC830, 0.55 * fade);
            }
        }
        if f.shield > 0 {
            let (cx, cy) = (bd.x - bd.face * hu * 0.05, bd.y - hu * 0.5);
            let fade = (f.shield as f32 / 20.0).min(1.0) * (0.75 + 0.25 * f.shield_fl);
            let (a0, a1) = if bd.face > 0.0 { (-0.95f32, 0.95f32) } else { (std::f32::consts::PI - 0.95, std::f32::consts::PI + 0.95) };
            let rr = hu * 0.5;
            let col = mix(0x5FD8FF, 0xFFFFFF, f.shield_fl * 0.6);
            cv.arc(cx, cy, rr, hu * 0.09, a0, a1, col, 0.3 * fade, true);
            cv.arc(cx, cy, rr, (hu * 0.018).max(1.2), a0, a1, 0xE8FBFF, 0.95 * fade, false);
            // Vân lục giác trên khiên.
            for q in 0..5 {
                let a = a0 + (a1 - a0) * (q as f32 + 0.5) / 5.0;
                let (c, s) = (a.cos(), a.sin());
                let (x, y) = (cx + c * rr, cy + s * rr);
                let hs = hu * 0.07;
                for m in 0..6 {
                    let b0 = m as f32 * 1.047;
                    let b1 = b0 + 1.047;
                    cv.line(x + b0.cos() * hs, y + b0.sin() * hs, x + b1.cos() * hs, y + b1.sin() * hs, (hu * 0.008).max(0.8), 0xBFF4FF, 0.6 * fade);
                }
            }
        }
        if f.frozen > 0 {
            let (x0, y0, x1, y1) = bd.bbox(hu);
            let al = (f.frozen as f32 / 12.0).min(1.0);
            let (x0, y0, x1, y1) = (x0 - hu * 0.03, y0 - hu * 0.03, x1 + hu * 0.03, y1);
            let ow = (hu * 0.015).max(1.0);
            cv.glow_disc((x0 + x1) * 0.5, (y0 + y1) * 0.5, (x1 - x0).max(y1 - y0) * 0.6, 0x9FE4FF, 0.35 * al);
            cv.tri((x0, y0), (x1, y0), (x1, y1), 0xBFEFFF, 0.45 * al);
            cv.tri((x0, y0), (x1, y1), (x0, y1), 0xBFEFFF, 0.45 * al);
            for (a, b) in [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))] {
                cv.line(a.0, a.1, b.0, b.1, ow, 0xE8FAFF, 0.9 * al);
            }
            let w = x1 - x0;
            cv.line(x0 + w * 0.15, y0 + w * 0.5, x0 + w * 0.45, y0 + w * 0.1, ow, 0xFFFFFF, 0.8 * al);
            cv.line(x0 + w * 0.2, y0 + w * 0.8, x0 + w * 0.7, y0 + w * 0.2, ow * 0.7, 0xFFFFFF, 0.6 * al);
        }
        if skill(Sk::Iai) && f.t >= 16 && f.t < 36 {
            let k = (f.t - 16) as f32;
            let al = if k < 14.0 { 0.9 } else { (20.0 - k) / 6.0 };
            let y = bd.y - hu * 0.5;
            let (a, b) = (f.aux.0, f.aux.1);
            cv.glow_line(a, y, b, y, hu * 0.05, 0xBFE6FF, 0.6 * al);
            cv.line(a, y, b, y, (hu * 0.01).max(1.0), 0xFFFFFF, al);
        }
        if f.st == St::Skill && f.sk == Sk::Beam && f.t >= 36 && f.t <= 86 {
            let (pl, j) = bd.place(hu);
            let hp = pl.pt(j.hand_f);
            let g = ((f.t - 36) as f32 / 4.0).min(1.0) * ((87 - f.t) as f32 / 6.0).min(1.0);
            let pulse = 1.0 + 0.15 * (self.tick as f32 * 0.9).sin();
            let hw = hu * 0.15 * g * pulse;
            let ex = f.aux.0;
            cv.glow_line(hp.0, hp.1, ex, hp.1, hw * 2.4, 0x2FA8FF, 0.75);
            cv.line(hp.0, hp.1, ex, hp.1, hw, 0x9FE4FF, 0.95);
            cv.line(hp.0, hp.1, ex, hp.1, hw * 0.5, 0xFFFFFF, 1.0);
            cv.glow_disc(hp.0, hp.1, hw * 3.0, 0x5FD0FF, 0.9);
            cv.disc(hp.0, hp.1, hw * 1.2, 0xFFFFFF, 1.0);
        }
        if f.st == St::Skill && f.sk == Sk::Chains && f.t >= 12 {
            let (pl, j) = bd.place(hu);
            let hp = pl.pt(j.hand_f);
            let (dx, dy) = (f.aux.0 - hp.0, f.aux.1 - hp.1);
            let l = (dx * dx + dy * dy).sqrt();
            let n = (l / (hu * 0.07)).max(1.0) as i32;
            let ow = (hu * 0.012).max(1.0);
            for k in 0..=n {
                let q = k as f32 / n as f32;
                let (x, y) = (hp.0 + dx * q, hp.1 + dy * q);
                cv.ring(x, y, hu * 0.028, hu * 0.012 + ow, INK, 0.9, false);
                cv.ring(x, y, hu * 0.028, hu * 0.012, 0xB8BEC8, 1.0, false);
            }
            if l > 1.0 {
                let (ux, uy) = (dx / l, dy / l);
                let t0 = f.aux;
                let s = hu * 0.09;
                cv.tri((t0.0 + ux * s, t0.1 + uy * s), (t0.0 - uy * s * 0.4, t0.1 + ux * s * 0.4), (t0.0 + uy * s * 0.4, t0.1 - ux * s * 0.4), INK, 1.0);
            }
        }
        // Vệt tốc độ khi lao nhanh.
        if bd.vx.abs() > 0.15 * hu && !hidden && f.st != St::Down {
            let dir = sgn(bd.vx);
            let k = ((bd.vx.abs() - 0.15 * hu) / (0.12 * hu)).min(1.0);
            for (q, hy) in [0.3f32, 0.55, 0.8].iter().enumerate() {
                let len = hu * (0.45 + 0.25 * ((q as u64 * 7 + self.tick / 2) % 3) as f32);
                let x0 = bd.x - dir * hu * 0.25;
                let y = bd.y - hu * hy;
                cv.line(x0, y, x0 - dir * len, y, (hu * 0.012).max(1.0) + 0.8, 0x2A2E36, 0.25 * k);
                cv.line(x0, y, x0 - dir * len, y, (hu * 0.012).max(1.0), 0xF4F7FB, 0.75 * k);
            }
        }
        // Năng lượng tụ trên tay.
        if f.st == St::Skill && f.charge > 0.0 {
            let (pl, j) = bd.place(hu);
            let hand = pl.pt(j.hand_f);
            let c = f.charge;
            match f.sk {
                Sk::Sphere => {
                    let rr = hu * 0.17 * c.max(0.25);
                    let (hx, hy) = (hand.0 + bd.face * rr * 0.8, hand.1);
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
                Sk::Beam => {
                    if f.t < 36 {
                        let hb = pl.pt(j.hand_b);
                        let m = ((hand.0 + hb.0) * 0.5, (hand.1 + hb.1) * 0.5);
                        cv.glow_disc(m.0, m.1, hu * 0.32 * c, 0x3FB8FF, 0.85);
                        cv.disc(m.0, m.1, hu * 0.08 * c, 0xEFFBFF, 1.0);
                    }
                }
                Sk::Dragon | Sk::Meteor => {
                    let nk = pl.pt(j.neck);
                    cv.glow_disc(nk.0, nk.1 + hu * 0.1, hu * (0.4 + 0.3 * c), 0xFF6A00, 0.45 * c);
                }
                Sk::SwordRain | Sk::SkyBolt | Sk::Hand => {
                    let hb = pl.pt(j.hand_b);
                    let top = if hb.1 < hand.1 { hb } else { hand };
                    let col = match f.sk {
                        Sk::SwordRain => 0xDDE8FF,
                        Sk::SkyBolt => 0x7FC8FF,
                        _ => 0xFFD66B,
                    };
                    cv.glow_disc(top.0, top.1, hu * 0.3 * c, col, 0.85);
                    cv.disc(top.0, top.1, hu * 0.04 * c, 0xFFFFFF, 1.0);
                    if f.sk == Sk::SkyBolt && f.t % 2 == 0 {
                        let pts = bolt_pts(top, hu * 0.35 * c, (self.tick as u32).wrapping_mul(747796405));
                        cv.polyline(&pts, (hu * 0.008).max(0.8), 0xF0FAFF, 0x6FB8FF, 0.9);
                    }
                }
                Sk::Hole => {
                    cv.glow_disc(hand.0, hand.1, hu * 0.3 * c, 0x7A3CFF, 0.8);
                    cv.disc(hand.0, hand.1, hu * 0.06 * c, 0x07060C, 1.0);
                }
                Sk::PowerUp => {
                    let nk = pl.pt(j.neck);
                    let hp = pl.pt(j.hip);
                    let col = mix(SCARF[i], 0xFFFFFF, 0.35);
                    let fl = 0.8 + 0.2 * (self.tick as f32 * 0.9).sin();
                    cv.glow_disc(nk.0, nk.1, hu * (0.35 + 0.5 * c) * fl, col, 0.5 * c);
                    cv.glow_disc(hp.0, hp.1, hu * (0.3 + 0.4 * c) * fl, col, 0.4 * c);
                }
                Sk::Tide => {
                    let hb = pl.pt(j.hand_b);
                    let m = ((hand.0 + hb.0) * 0.5, (hand.1 + hb.1) * 0.5);
                    cv.glow_disc(m.0, m.1, hu * 0.3 * c, 0x2F8BFF, 0.8);
                    cv.disc(m.0, m.1, hu * 0.06 * c, 0xCFEFFF, 1.0);
                }
                Sk::Armor => {
                    let nk = pl.pt(j.neck);
                    let hp = pl.pt(j.hip);
                    cv.glow_disc(nk.0, nk.1, hu * (0.3 + 0.4 * c), 0xFFC830, 0.5 * c);
                    cv.glow_disc(hp.0, hp.1, hu * (0.25 + 0.3 * c), 0xFFC830, 0.4 * c);
                }
                Sk::Freeze => {
                    cv.glow_disc(hand.0, hand.1, hu * 0.25 * c, 0x9FE4FF, 0.85);
                    cv.disc(hand.0, hand.1, hu * 0.04 * c, 0xFFFFFF, 1.0);
                }
                Sk::Iai => {
                    let hb = pl.pt(j.hand_b);
                    if (self.tick / 3) % 2 == 0 {
                        cv.glow_disc(hb.0, hb.1, hu * 0.12 * c, 0xFFFFFF, 0.9);
                    }
                }
                Sk::Counter => {
                    let nk = pl.pt(j.neck);
                    cv.ring(nk.0, nk.1 + hu * 0.15, hu * 0.55, (hu * 0.012).max(1.0), 0xFFFFFF, 0.5 * c, true);
                }
                Sk::Flash => {
                    let nk = pl.pt(j.neck);
                    cv.glow_disc(nk.0, nk.1, hu * 0.4 * c, 0xFFFFFF, 0.5 * c);
                }
                Sk::Seal => {
                    // Mực tụ ở đầu bút: giọt mực hội tụ thành viên mực đen bóng.
                    let rr = hu * 0.1 * c.max(0.3);
                    for q in 0..5 {
                        let a = q as f32 * 1.256 + self.tick as f32 * 0.3;
                        let d = hu * 0.45 * (1.0 - c);
                        cv.disc(hand.0 + a.cos() * d, hand.1 + a.sin() * d, (hu * 0.025).max(1.0), INK, 0.9);
                    }
                    cv.disc(hand.0, hand.1, rr + (hu * 0.015).max(1.0), RIM, 0.8);
                    cv.disc(hand.0, hand.1, rr, INK, 1.0);
                    cv.disc(hand.0 - rr * 0.3, hand.1 - rr * 0.3, rr * 0.25, 0xFFFFFF, 0.7);
                }
                _ => {
                    // Mặc định: quả cầu màu hệ chiêu trên tay.
                    let col = sk_col(f.sk);
                    cv.glow_disc(hand.0, hand.1, hu * 0.28 * c, col, 0.8);
                    cv.disc(hand.0, hand.1, hu * 0.04 * c, mix(col, 0xFFFFFF, 0.6), 1.0);
                }
            }
        }
    }

    /// Thanh máu (màu khăn, vệt trắng là máu vừa mất) và thanh nội lực mảnh bên dưới.
    fn draw_bars(&self, cv: &mut Canvas, i: usize) {
        let hu = self.hu;
        let f = &self.f[i];
        if f.under() {
            return;
        }
        let (_, y0, _, _) = f.b.bbox(hu);
        let w = (hu * 0.95).max(40.0);
        let th = (hu * 0.035).max(2.0);
        let (x0, y) = (f.b.x - w * 0.5, y0 - hu * 0.2 - th);
        let x1 = x0 + w;
        // Nền + viền sáng để nổi trên mọi màu desktop.
        cv.line(x0, y, x1, y, th + 1.5, RIM, 0.85);
        cv.line(x0, y, x1, y, th, 0x24242A, 0.9);
        let k = (f.hp / HP).clamp(0.0, 1.0);
        let kl = (f.hp_lag / HP).clamp(0.0, 1.0);
        if kl > k {
            cv.line(x0 + w * k, y, x0 + w * kl, y, th * 0.8, 0xFFF1C0, 0.95);
        }
        if k > 0.0 {
            let col = if k < 0.25 && (self.tick / 8) % 2 == 0 { mix(SCARF[i], 0xFFFFFF, 0.45) } else { SCARF[i] };
            cv.line(x0, y, x0 + w * k, y, th * 0.8, col, 1.0);
        }
        // Nội lực.
        let ye = y + th + (hu * 0.03).max(2.5);
        let te = (th * 0.5).max(1.2);
        cv.line(x0, ye, x1, ye, te + 1.0, RIM, 0.7);
        cv.line(x0, ye, x1, ye, te, 0x24242A, 0.8);
        let e = (f.en / 100.0).clamp(0.0, 1.0);
        if e > 0.0 {
            cv.line(x0, ye, x0 + w * e, ye, te * 0.8, 0xFFC830, 1.0);
        }
    }

    fn draw_domain(&self, cv: &mut Canvas, d: &Dom) {
        let hu = self.hu;
        let g = (d.t as f32 / 12.0).min(1.0);
        let r = hu * 2.8 * (0.2 + 0.8 * g);
        let cy = d.cy;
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

/// Vẽ một tư thế bất kỳ (chạy thử).
#[allow(dead_code)]
pub fn draw_pose(cv: &mut Canvas, p: &Pose, x: f32, y: f32, h: f32) {
    let mut b = Body::new(x, y, 1.0);
    b.pose = *p;
    b.base = joints(p).lowest();
    b.scarf = [(x, y - h); 7];
    draw_body(cv, &b, h, SCARF[0], 0.0, 1.0, None, true, INK);
}

/// Icon: một võ sĩ đứng thủ thế.
pub fn draw_icon(cv: &mut Canvas, x: f32, y: f32, h: f32) {
    let mut b = Body::new(x, y, 1.0);
    b.scarf = [(x - h * 0.15, y - h * 0.8), (x - h * 0.25, y - h * 0.78), (x - h * 0.35, y - h * 0.72), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66), (x - h * 0.42, y - h * 0.66)];
    draw_body(cv, &b, h, SCARF[0], 0.0, 1.0, None, true, INK);
}

/// Đối thủ ở tầng khác: leo lên cửa sổ, nhảy vọt lên, hoặc chạy ra mép rơi xuống / bổ nhào.
fn nav_act(plats: &[Plat], floor: f32, w: f32, hu: f32, f: &Fighter, ox: f32, o_g: f32, o_plat: Option<isize>, r: [f32; 4]) -> Act {
    let toward = sgn(ox - f.b.x);
    let lo = hu * 0.3;
    let hi = (w - lo).max(lo);
    if o_g < f.b.y - 0.6 * hu {
        let Some(p) = o_plat.and_then(|k| plats.iter().find(|p| p.key == k)) else {
            return Act::None;
        };
        if r[1] < 0.5 && p.bottom >= f.b.y - 0.5 * hu {
            let (wx, side) = if (f.b.x - p.l).abs() < (f.b.x - p.r).abs() { (p.l - 0.12 * hu, 1.0) } else { (p.r + 0.12 * hu, -1.0) };
            if wx > lo && wx < hi {
                return Act::Nav(Nav { x: wx, wall: Some(Wall { x: wx, top: p.top, side, key: Some(p.key), kick: false }) });
            }
        }
        let tx = (ox - toward * 0.7 * hu).clamp(p.l + 0.15 * hu, (p.r - 0.15 * hu).max(p.l + 0.15 * hu));
        return Act::SuperJump(tx, p.top, false);
    }
    if r[1] < 0.5 {
        return Act::SuperJump(ox - toward * 0.6 * hu, o_g, true);
    }
    if let Some(p) = f.plat.and_then(|k| plats.iter().find(|p| p.key == k)) {
        let ex = if ox < p.l {
            p.l - 0.4 * hu
        } else if ox > p.r {
            p.r + 0.4 * hu
        } else if f.b.x - p.l < p.r - f.b.x {
            p.l - 0.4 * hu
        } else {
            p.r + 0.4 * hu
        };
        return Act::Nav(Nav { x: ex.clamp(lo, hi), wall: None });
    }
    let _ = floor;
    Act::SuperJump(ox - toward * 0.6 * hu, o_g, true)
}

/// Chủ động dời trận địa: leo lên / nhảy vọt lên nóc một cửa sổ, hoặc nhảy xuống.
fn roam(plats: &[Plat], w: f32, hu: f32, f: &Fighter, r: [f32; 4]) -> Act {
    let lo = hu * 0.3;
    let hi = (w - lo).max(lo);
    let cands: Vec<&Plat> = plats.iter().filter(|p| Some(p.key) != f.plat && p.r - p.l > hu * 1.2 && (p.l + p.r) * 0.5 - f.b.x < 8.0 * hu && f.b.x - (p.l + p.r) * 0.5 < 8.0 * hu).collect();
    if f.plat.is_some() && (cands.is_empty() || r[1] < 0.4) {
        // Nhảy xuống đất.
        let tx = match plats.iter().find(|p| Some(p.key) == f.plat) {
            Some(p) => {
                if r[2] < 0.5 {
                    p.l - 0.7 * hu
                } else {
                    p.r + 0.7 * hu
                }
            }
            None => f.b.x,
        };
        return Act::SuperJump(tx.clamp(lo, hi), f32::MAX, false);
    }
    if cands.is_empty() {
        return Act::None;
    }
    let p = cands[(r[2] * cands.len() as f32) as usize % cands.len()];
    if p.top >= f.b.y - 0.8 * hu {
        return Act::None;
    }
    if r[1] < 0.55 && p.bottom >= f.b.y - 0.3 * hu {
        let (wx, side) = if (f.b.x - p.l).abs() < (f.b.x - p.r).abs() { (p.l - 0.12 * hu, 1.0) } else { (p.r + 0.12 * hu, -1.0) };
        if wx > lo && wx < hi {
            return Act::Nav(Nav { x: wx, wall: Some(Wall { x: wx, top: p.top, side, key: Some(p.key), kick: false }) });
        }
    }
    let tx = p.l + (p.r - p.l) * (0.25 + 0.5 * r[3]);
    Act::SuperJump(tx, p.top, false)
}

// ====================================================================== AI

/// Những gì một võ sĩ "nhìn thấy" trước khi quyết định.
#[derive(Clone, Copy)]
struct View {
    /// Khoảng cách ngang (đơn vị chiều cao người).
    dist: f32,
    same: bool,
    o_st: St,
    o_sk: Sk,
    o_air: bool,
    o_down: bool,
    o_hp: f32,
    o_shield: bool,
    o_armor: bool,
    o_frozen: bool,
    /// Đối thủ đang hở: tụ chiêu, đánh hụt đang thu thế, sắp đứng dậy, bị đóng băng.
    o_vuln: bool,
    /// Đối thủ đang thủ: đỡ, phản kích, lốc hộ thể — đừng lao vào.
    o_turtle: bool,
    /// Đối thủ sát mép màn hình.
    o_corner: bool,
    /// Đạn bay tới: (số khung trước khi chạm, chạy sát đất, gạt được).
    threat: Option<(f32, bool, bool)>,
    /// Đang đứng trong vùng sắp bị đánh trúng: chạy tới x này.
    zone: Option<f32>,
    /// Xác suất phản xạ mỗi khung.
    reflex: f32,
    /// Đối thủ thường bắn từ xa (để tự áp sát).
    zoner: bool,
    /// Đang trong lượt không chiến (có cánh).
    fly: bool,
}

impl Duel {
    fn view(&self, i: usize) -> View {
        let o = 1 - i;
        let hu = self.hu;
        let (f, g) = (&self.f[i], &self.f[o]);
        let dist = (g.b.x - f.b.x).abs() / hu;
        let o_g = self.gnd(o);
        let same = !f.b.ground || (o_g - f.b.y).abs() < 0.6 * hu;
        let o_vuln = match g.st {
            St::Skill => g.charge > 0.0 && g.charge < 1.0 && !matches!(g.sk, Sk::Counter | Sk::Dome),
            St::Attack => {
                let m = &MOVES[g.mv];
                g.t > m.w + m.a && !g.landed
            }
            St::GetUp => g.t > 10,
            St::Hurt => g.frozen > 0,
            St::Climb => true,
            _ => false,
        };
        let o_turtle = g.st == St::Guard || (g.st == St::Skill && (g.sk == Sk::Counter && g.t < 60 || g.sk == Sk::Dome && g.t < 44));
        let mut threat: Option<(f32, bool, bool)> = None;
        let mut zone = None;
        let (mx, my) = (f.b.x, f.b.y);
        for p in &self.proj {
            if p.owner == i {
                continue;
            }
            match p.k {
                PK::Star | PK::Fire | PK::Wave | PK::Orb | PK::Ice | PK::Dragon | PK::Boomer => {
                    let dx = p.x - mx;
                    let dy = p.y - (my - hu * 0.5);
                    if dx * p.vx < 0.0 && dx.abs() < 3.2 * hu && dy.abs() < 0.9 * hu && p.vx.abs() > 0.01 {
                        let tti = dx.abs() / p.vx.abs();
                        let defl = !matches!(p.k, PK::Ice | PK::Dragon | PK::Boomer);
                        if threat.is_none_or(|t| tti < t.0) {
                            threat = Some((tti, false, defl));
                        }
                    }
                }
                PK::Tide | PK::Crack | PK::Tornado => {
                    let dx = p.x - mx;
                    if dx * p.vx < 0.0 && dx.abs() < 3.5 * hu && (p.gy - my).abs() < 0.3 * hu && p.vx.abs() > 0.01 {
                        let tti = (dx.abs() - p.size * 0.5).max(0.0) / p.vx.abs();
                        if threat.is_none_or(|t| tti < t.0) {
                            threat = Some((tti, true, false));
                        }
                    }
                }
                PK::Strike | PK::Hand | PK::Sword | PK::Spike | PK::Hole => {
                    let reach = match p.k {
                        PK::Hand => p.size * 0.95,
                        PK::Hole => p.size * 3.0,
                        PK::Strike => p.size + hu * 0.25,
                        _ => hu * 0.35,
                    };
                    let pending = match p.k {
                        PK::Sword | PK::Hand => p.vy >= 0.0,
                        PK::Hole => true,
                        _ => p.t <= p.delay,
                    };
                    if pending && (p.x - mx).abs() < reach && (p.gy - my).abs() < 0.5 * hu {
                        let away = if mx < p.x { -1.0 } else { 1.0 };
                        let mut tx = mx + away * (reach - (p.x - mx).abs() + 0.5 * hu);
                        let lo = hu * 0.3;
                        let hi = (self.w - lo).max(lo);
                        if tx < lo || tx > hi {
                            tx = mx - away * (reach + (p.x - mx).abs() + 0.5 * hu);
                        }
                        zone = Some(tx.clamp(lo, hi));
                    }
                }
                _ => {}
            }
        }
        let base = if f.style == 0 { 0.16 } else { 0.2 };
        View {
            dist,
            same,
            o_st: g.st,
            o_sk: g.sk,
            o_air: g.st == St::Air || (!g.b.ground && g.st != St::Climb),
            o_down: matches!(g.st, St::Down | St::GetUp),
            o_hp: g.hp,
            o_shield: g.shield > 0,
            o_armor: g.armor > 0,
            o_frozen: g.frozen > 0,
            o_vuln,
            o_turtle,
            o_corner: g.b.x < 1.2 * hu || g.b.x > self.w - 1.2 * hu,
            threat,
            zone,
            reflex: base + if f.hp < HP * 0.35 { 0.06 } else { 0.0 },
            zoner: f.hurt_proj > f.hurt_melee * 1.5 + 10.0,
            fly: self.wing[i] > 0.5,
        }
    }
}

/// Phản xạ tức thì (không chờ suy nghĩ): né đạn, chạy khỏi vùng nguy hiểm, trừng phạt sơ hở.
fn reflex(f: &mut Fighter, v: &View, r: [f32; 4], idle: bool) -> Option<Act> {
    if f.dumb {
        return None;
    }
    if f.shield > 0 && v.threat.is_some_and(|t| !t.1) {
        return None; // khiên lo rồi
    }
    if let Some((tti, ground, defl)) = v.threat {
        if tti < 16.0 && r[0] < v.reflex * 1.6 {
            if ground || !defl || r[1] < 0.4 {
                return Some(Act::Dodge);
            }
            return Some(Act::Guard(26));
        }
    }
    if let Some(x) = v.zone {
        if r[0] < v.reflex * 2.0 {
            return Some(Act::Nav(Nav { x, wall: None }));
        }
    }
    if !idle || !v.o_vuln || r[2] > v.reflex {
        return None;
    }
    // Trừng phạt sơ hở.
    if v.same && v.dist < 1.15 {
        f.combo_max = if v.o_frozen { 5 } else { 3 + (r[3] * 2.0) as i32 };
        return Some(Act::Move(if r[3] < 0.5 { 0 } else { 2 }));
    }
    if v.same && v.dist > 1.4 && v.dist < 2.8 && !v.o_frozen {
        return Some(Act::Move(M_FLYKICK));
    }
    let quick = [Sk::Shuriken, Sk::Blink, Sk::Lightning, Sk::Blasts, Sk::Freeze, Sk::Dragon, Sk::Iai, Sk::Sphere, Sk::Wave, Sk::SkyBolt];
    let opts: Vec<Sk> = quick.iter().copied().filter(|s| f.en >= cost(*s) && (v.same || ranged(*s)) && !f.recent.contains(&Some(*s))).collect();
    if !opts.is_empty() && (r[1] < 0.6 || !v.same) {
        return Some(Act::Skill(opts[(r[3] * opts.len() as f32) as usize % opts.len()]));
    }
    if v.same {
        return Some(Act::Run);
    }
    None
}

fn cost(s: Sk) -> f32 {
    SKILLS.iter().find(|x| x.0 == s).map(|x| x.2).unwrap_or(0.0)
}

/// Điểm hợp lý của một chiêu trong tình huống hiện tại (0 = không dùng).
fn skill_score(s: Sk, f: &Fighter, v: &View) -> f32 {
    let d = v.dist;
    let melee_ok = v.same && !v.o_air;
    let mut sc: f32 = match s {
        Sk::Domain => {
            if v.o_hp > HP * 0.25 {
                2.5
            } else {
                0.8
            }
        }
        Sk::Arms => {
            if f.wpn.is_none() && d > 1.5 {
                0.6
            } else {
                0.0
            }
        }
        Sk::Barrage => {
            if melee_ok && d < 1.1 {
                1.8
            } else {
                0.0
            }
        }
        Sk::Shuriken | Sk::Blasts | Sk::Blades | Sk::Wave | Sk::Fireball => {
            if d > 1.6 {
                1.0 + d * 0.15
            } else {
                0.15
            }
        }
        Sk::Boomer | Sk::Freeze => {
            if d > 1.5 && !v.o_frozen {
                1.3
            } else {
                0.0
            }
        }
        Sk::Beam => {
            if d > 2.2 && !v.o_air {
                1.6
            } else {
                0.1
            }
        }
        Sk::Dragon => 1.0 + if v.o_air || !v.same { 1.0 } else { 0.0 },
        Sk::SwordRain | Sk::SkyBolt | Sk::Hand => 1.0 + if v.o_turtle || v.o_shield { 1.5 } else { 0.0 } + if !v.same { 0.8 } else { 0.0 },
        Sk::IceSpikes | Sk::Fissure | Sk::Tide | Sk::Tornado => {
            if v.o_air {
                0.1
            } else if d > 1.3 {
                1.3
            } else {
                0.3
            }
        }
        Sk::Quake => {
            if melee_ok && d < 1.7 {
                1.6
            } else {
                0.0
            }
        }
        Sk::Sphere | Sk::Lightning => {
            if v.same && d > 1.4 && d < 4.5 {
                1.4
            } else {
                0.2
            }
        }
        Sk::Blink | Sk::Vanish => 0.5 + if v.o_shield || v.o_turtle { 2.0 } else { 0.0 },
        Sk::Grab => {
            if v.same && d < 2.6 && !v.o_air {
                1.0 + if v.o_shield || v.o_armor || v.o_st == St::Guard { 2.5 } else { 0.0 }
            } else {
                0.0
            }
        }
        Sk::Iai => {
            if v.same && d > 0.8 && d < 3.2 {
                1.3
            } else {
                0.0
            }
        }
        Sk::Meteor => {
            if !v.same || d > 2.0 {
                1.3
            } else {
                0.5
            }
        }
        Sk::Chains => {
            if d > 1.5 || !v.same {
                1.3
            } else {
                0.2
            }
        }
        Sk::Flash => 1.0,
        Sk::Clone => 0.8,
        Sk::Hole => 1.0,
        Sk::PowerUp => {
            if f.buff > 0 {
                0.0
            } else if v.o_down || d > 3.0 {
                2.2
            } else {
                0.25
            }
        }
        Sk::Shield => {
            if f.shield > 0 {
                0.0
            } else if v.zoner || v.threat.is_some() {
                1.5
            } else if v.o_down {
                0.8
            } else {
                0.2
            }
        }
        Sk::Armor => {
            if f.armor > 0 {
                0.0
            } else if v.o_down || (d < 2.0 && !v.zoner) {
                1.2
            } else {
                0.3
            }
        }
        Sk::WallRun => {
            if v.same && d > 2.0 {
                0.9
            } else {
                0.0
            }
        }
        Sk::Counter => {
            if v.same && d < 1.8 && matches!(v.o_st, St::Run | St::Attack | St::Jump) {
                1.3
            } else {
                0.1
            }
        }
        Sk::Heli | Sk::Dome => {
            if v.same && d < 1.2 {
                1.3
            } else if s == Sk::Dome && v.threat.is_some() {
                1.5
            } else {
                0.0
            }
        }
        Sk::Pillar => 1.0 + if v.zoner { 1.0 } else { 0.0 } + if !v.same { 0.5 } else { 0.0 },
        Sk::InkDive => {
            if v.same && d > 1.2 && d < 5.0 && !v.o_air {
                1.2 + if v.o_shield || v.o_turtle || v.o_st == St::Guard { 1.5 } else { 0.0 }
            } else {
                0.0
            }
        }
        Sk::Crane => {
            if v.same && d > 1.0 && d < 4.5 {
                1.2
            } else {
                0.0
            }
        }
        Sk::Tiger => {
            if v.same && d > 1.3 && d < 5.0 && !v.o_air {
                1.3
            } else {
                0.0
            }
        }
        Sk::Crows => 1.0 + if !v.same { 0.9 } else { 0.0 } + if d > 2.5 { 0.4 } else { 0.0 },
        Sk::Seal => {
            if v.same && d < 5.5 && !v.o_air {
                1.1 + if v.o_st == St::Skill { 0.8 } else { 0.0 }
            } else {
                0.0
            }
        }
        Sk::Shoulder => {
            if v.same && d > 0.8 && d < 3.5 && !v.o_air {
                1.1 + if v.o_st == St::Guard || v.o_turtle { 1.5 } else { 0.0 }
            } else {
                0.0
            }
        }
        Sk::Drain => {
            if v.same && d < 2.2 && !v.o_air {
                0.9 + if f.hp < v.o_hp { 1.0 } else { 0.0 }
            } else {
                0.0
            }
        }
    };
    // Đối thủ bị đóng băng / đang hở: dồn chiêu mạnh.
    if v.o_frozen || v.o_vuln {
        if matches!(s, Sk::Iai | Sk::Meteor | Sk::Lightning | Sk::Sphere | Sk::Flash | Sk::Beam | Sk::Hand) {
            sc *= 2.5;
        }
        if matches!(s, Sk::Shield | Sk::Armor | Sk::PowerUp | Sk::Counter | Sk::Freeze) {
            sc *= 0.2;
        }
    }
    // Đối thủ có khiên: chiêu bắn thẳng vô ích.
    if v.o_shield && matches!(s, Sk::Shuriken | Sk::Blasts | Sk::Blades | Sk::Wave | Sk::Fireball | Sk::Beam | Sk::Freeze | Sk::Boomer) {
        sc *= 0.1;
    }
    // Đối thủ có giáp: tránh đổi đòn nhỏ.
    if v.o_armor && matches!(s, Sk::Barrage | Sk::Blasts | Sk::Shuriken | Sk::Flash) {
        sc *= 0.3;
    }
    // Đối thủ đang thủ thế phản kích: đừng lao vào.
    if v.o_turtle && matches!(s, Sk::Barrage | Sk::Sphere | Sk::Lightning | Sk::Iai | Sk::Flash | Sk::Grab | Sk::Heli) {
        sc *= 0.15;
    }
    if !v.same && !ranged(s) {
        sc = 0.0;
    }
    // Tính cách: Hỏa Phong thích áp sát, Lam Vũ thích khống chế từ xa.
    let close = matches!(s, Sk::Barrage | Sk::Sphere | Sk::Lightning | Sk::Grab | Sk::Iai | Sk::Heli | Sk::Flash | Sk::Quake | Sk::Meteor | Sk::Blink | Sk::Tiger | Sk::Shoulder | Sk::Drain | Sk::InkDive | Sk::Crane);
    let far = matches!(s, Sk::Shuriken | Sk::Blasts | Sk::Blades | Sk::Wave | Sk::Fireball | Sk::Beam | Sk::Freeze | Sk::Boomer | Sk::Shield | Sk::Pillar | Sk::Counter | Sk::Crows | Sk::Seal);
    if f.style == 0 && close || f.style == 1 && far {
        sc *= 1.4;
    }
    // Không lặp lại chiêu vừa dùng; còn nhiều nội lực thì ưu tiên chiêu lớn cho đẹp mắt.
    if f.recent.contains(&Some(s)) {
        sc *= 0.25;
    }
    let c = cost(s);
    if f.en > c + 20.0 {
        sc *= 0.7 + c / 100.0;
    }
    if s == Sk::Shuriken {
        sc *= 0.35;
    }
    if v.fly {
        if air_alt(s).is_some() {
            sc = 0.0;
        } else if aerial(s) {
            // Hỏa Phong đánh áp sát: trên không càng ham chiêu bay, chiêu cận chiến.
            sc *= if f.style == 0 { 2.4 } else { 1.4 };
        }
    }
    sc.max(0.0)
}

/// Chiêu cần mặt đất -> chiêu thay thế khi đang bay (nội lực không cao hơn).
fn air_alt(s: Sk) -> Option<Sk> {
    match s {
        Sk::Quake => Some(Sk::Heli),
        Sk::IceSpikes => Some(Sk::Blasts),
        Sk::Tide => Some(Sk::Wave),
        Sk::Pillar | Sk::Fissure => Some(Sk::Blades),
        Sk::InkDive => Some(Sk::Vanish),
        Sk::WallRun => Some(Sk::Shuriken),
        _ => None,
    }
}

/// Chiêu hợp đánh trên không.
fn aerial(s: Sk) -> bool {
    matches!(
        s,
        Sk::Heli | Sk::Crane | Sk::Tornado | Sk::SkyBolt | Sk::Crows | Sk::Dragon | Sk::Lightning | Sk::SwordRain | Sk::Flash | Sk::Blink | Sk::Sphere | Sk::Meteor | Sk::Tiger | Sk::Shoulder
    )
}

/// Chọn chiêu có trọng số (điểm bình phương: chiêu hợp lý được chọn nhiều hơn hẳn).
fn pick_skill(f: &Fighter, v: &View, r: f32) -> Option<Sk> {
    let cands: Vec<(Sk, f32)> = SKILLS.iter().filter(|(_, _, c)| f.en >= *c).map(|x| (x.0, if f.dumb { if v.same || ranged(x.0) { 1.0 } else { 0.0 } } else { skill_score(x.0, f, v) })).filter(|x| x.1 > 0.05).map(|(s, sc)| (s, sc * sc)).collect();
    let total: f32 = cands.iter().map(|x| x.1).sum();
    if total <= 0.0 {
        return None;
    }
    let mut acc = r * total;
    for (s, w) in &cands {
        acc -= w;
        if acc <= 0.0 {
            return Some(*s);
        }
    }
    cands.last().map(|x| x.0)
}

fn decide(f: &mut Fighter, v: &View, r: [f32; 4]) -> Act {
    let agg = f.style == 0;
    f.think = if f.buff > 0 { 3 + (r[3] * 8.0) as i32 } else if agg { 4 + (r[3] * 10.0) as i32 } else { 5 + (r[3] * 12.0) as i32 };
    if let Some(s) = f.forced.take() {
        return Act::Skill(s);
    }
    // Nối chiêu: đòn trước vừa trúng, tung ngay chiêu hợp thế.
    if let Some((s, _)) = f.link.take() {
        if f.en >= cost(s) && skill_score(s, f, v) > 0.05 {
            return Act::Skill(s);
        }
    }
    let d = v.dist;
    if !v.same {
        if r[0] < 0.85 {
            if let Some(s) = pick_skill(f, v, r[2]) {
                return Act::Skill(s);
            }
        }
        return Act::None;
    }
    // Đối thủ nằm: tranh thủ cường hoá, đứng chờ ở tầm đánh.
    if v.o_down {
        if r[0] < 0.3 {
            let buffs = [Sk::PowerUp, Sk::Shield, Sk::Armor, Sk::Arms, Sk::Clone];
            let ok: Vec<Sk> = buffs
                .iter()
                .copied()
                .filter(|s| {
                    f.en >= cost(*s)
                        && match s {
                            Sk::PowerUp => f.buff == 0,
                            Sk::Shield => f.shield == 0,
                            Sk::Armor => f.armor == 0,
                            Sk::Arms => f.wpn.is_none(),
                            _ => true,
                        }
                })
                .collect();
            if !ok.is_empty() {
                return Act::Skill(ok[(r[3] * ok.len() as f32) as usize % ok.len()]);
            }
        }
        if d < 0.6 {
            return Act::Hop;
        }
        if d > 1.6 {
            return Act::Run;
        }
        return Act::None;
    }
    // Đối thủ đang thủ thế phản kích / lốc hộ thể: lùi lại chờ.
    if v.o_st == St::Skill && matches!(v.o_sk, Sk::Counter | Sk::Dome) && v.o_turtle {
        f.think = 10;
        return if d < 1.5 && r[1] < 0.6 { Act::Hop } else { Act::None };
    }
    // Đối thủ trên không, đang rơi tới: chống không.
    if v.o_air && d < 2.2 && r[0] < 0.6 {
        return if d < 0.9 { Act::Move(3) } else { Act::Move(M_FLYKICK) };
    }
    // Đối thủ giơ tay đỡ ngay trước mặt: tóm, vòng ra sau hoặc lùi ra chờ.
    if v.o_st == St::Guard && d < 1.3 {
        if f.en >= cost(Sk::Grab) && r[1] < 0.5 {
            return Act::Skill(Sk::Grab);
        }
        if r[1] < 0.75 {
            return Act::Hop;
        }
    }
    let mut chance = 0.45 + f.en / 100.0 * 0.35;
    if !agg && d > 2.0 {
        chance += 0.12;
    }
    if v.o_frozen || v.o_vuln {
        chance += 0.25;
    }
    if r[0] < chance {
        if let Some(s) = pick_skill(f, v, r[2]) {
            return Act::Skill(s);
        }
    }
    // Máu thấp, hết khí: lùi ra hồi khí.
    if f.hp < HP * 0.3 && f.en < 25.0 && v.o_hp > f.hp && d < 2.5 && r[1] < 0.35 {
        return Act::Hop;
    }
    // Lam Vũ giữ khoảng cách để bắn.
    if !agg && !v.fly && d < 1.2 && f.en > 25.0 && r[1] < 0.22 && !v.o_frozen {
        return Act::Hop;
    }
    if d > 1.05 {
        if d > 1.5 && d < 2.8 && r[1] < if agg { 0.28 } else { 0.15 } {
            return Act::Move(M_FLYKICK);
        }
        if r[1] > 0.92 {
            return Act::JumpIn;
        }
        return Act::Run;
    }
    if d < 0.4 && r[1] < 0.3 {
        return Act::Hop;
    }
    f.combo_max = if v.o_frozen { 5 } else { 1 + (r[1] * 4.0) as i32 + if agg { 1 } else { 0 } + if v.o_corner { 1 } else { 0 } };
    // Đối thủ bị dồn góc: kết bằng đòn hất / đá văng vào tường.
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
    let r = (h * 0.041).max(2.2);
    let ow = (h * 0.016).max(1.3);
    let ink = mix(ink, 0xD01818, (flash * 0.45).min(0.45));
    let p = |q: P2| pl.pt(q);
    let hd = p(j.head);
    let hr = HEAD_R * h;
    // Khăn bay sau lưng.
    let sw = (h * 0.022).max(1.3);
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        for k in 1..b.scarf.len() {
            let t = k as f32 / b.scarf.len() as f32;
            let w = sw * (1.0 - t * 0.7);
            let (a, c) = (b.scarf[k - 1], b.scarf[k]);
            if pass == 0 {
                cv.line(a.0, a.1, c.0, c.1, w + ow, RIM, alpha * 0.9);
            } else {
                cv.line(a.0, a.1, c.0, c.1, w, scarf, alpha);
            }
        }
    }
    let back = [(j.shoulder, j.elbow_b, j.hand_b, 0.9), (j.hip, j.knee_b, j.foot_b, 1.0)];
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        let (add, col) = if pass == 0 { (ow, RIM) } else { (0.0, mix(ink, 0x3A3A44, 0.25)) };
        for (a, m, c, s) in back {
            curve(cv, p(a), p(m), p(c), r * s * 1.05 + add, r * s * 0.85 + add, col, alpha);
        }
    }
    let front = [(j.hip, j.knee_f, j.foot_f, 1.0), (j.shoulder, j.elbow_f, j.hand_f, 0.9)];
    let wgeo = wpn.and_then(|w| weapon_tip(&pl, &j, &b.pose, w).map(|g| (w, g)));
    for pass in 0..2 {
        if pass == 0 && !rim {
            continue;
        }
        let (add, col) = if pass == 0 { (ow, RIM) } else { (0.0, ink) };
        let (hp, nk) = (p(j.hip), p(j.neck));
        cv.line(hp.0, hp.1, nk.0, nk.1, r * 1.15 + add, col, alpha);
        cv.line(nk.0, nk.1, hd.0, hd.1, r * 0.9 + add, col, alpha);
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
}

/// Màu hệ của chiêu: dùng cho vòng tụ chiêu, quả cầu năng lượng và tia nổ khi trúng.
fn sk_col(s: Sk) -> Rgb {
    match s {
        Sk::Fireball | Sk::Dragon | Sk::Meteor => 0xFF5200,
        Sk::Quake | Sk::Fissure | Sk::Pillar | Sk::Grab => 0xE08A1E,
        Sk::IceSpikes | Sk::Freeze => 0x22C4FF,
        Sk::Lightning | Sk::SkyBolt => 0x5A8CFF,
        Sk::Flash | Sk::Blink | Sk::Iai | Sk::SwordRain | Sk::Arms => 0x9CC0FF,
        Sk::Tide | Sk::Wave => 0x00C2D8,
        Sk::Tornado | Sk::Blades | Sk::Heli | Sk::Dome | Sk::Boomer => 0x2EE89A,
        Sk::Hole | Sk::Domain | Sk::Vanish | Sk::Clone | Sk::Chains => 0x8A3DFF,
        Sk::InkDive | Sk::Crows | Sk::Seal => 0x7A86A0,
        Sk::Drain => 0x1EF07A,
        Sk::Sphere | Sk::Beam | Sk::Blasts | Sk::Shuriken => 0x2E7BFF,
        Sk::Shield => 0x18D8FF,
        Sk::Armor | Sk::Shoulder | Sk::Hand => 0xFFB000,
        _ => 0xFF7A1A,
    }
}

/// Màu vệt sáng sau đạn bay (None = không vẽ vệt).
fn proj_col(p: &Proj) -> Option<Rgb> {
    match p.k {
        PK::Star | PK::Boomer => Some(0xDDE6F2),
        PK::Fire | PK::Dragon => Some(0xFF7A1A),
        PK::Wave => Some(0xBFE6FF),
        PK::Orb => Some(mix(SCARF[p.owner], 0xFFFFFF, 0.3)),
        PK::Ice => Some(0x9FE4FF),
        PK::Sword => Some(0xEEF3FF),
        PK::Crow => Some(0x8A94A6),
        _ => None,
    }
}

fn draw_proj(cv: &mut Canvas, p: &Proj, hu: f32) {
    // Vệt sáng mềm phía sau đạn đang bay.
    if let Some(col) = proj_col(p) {
        let sp = (p.vx * p.vx + p.vy * p.vy).sqrt();
        if sp > 0.03 * hu && p.delay == 0 {
            let k = (sp / (0.2 * hu)).min(1.0);
            let (tx, ty) = (p.x - p.vx * 7.0, p.y - p.vy * 7.0);
            cv.glow_line(tx, ty, p.x, p.y, (p.size * 0.45).max(hu * 0.05), col, 0.45 * k);
            cv.line((tx + p.x) * 0.5, (ty + p.y) * 0.5, p.x, p.y, (p.size * 0.08).max(0.8), mix(col, 0xFFFFFF, 0.5), 0.5 * k);
        }
    }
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
        PK::Dragon => {
            let n = p.trail.len();
            let s = p.size;
            for pass in 0..3 {
                for k in (1..n).rev() {
                    let (a, b) = (p.trail[k - 1], p.trail[k]);
                    let q = 1.0 - k as f32 / n as f32;
                    let r = s * (0.25 + 0.6 * q);
                    match pass {
                        0 => cv.glow_line(a.0, a.1, b.0, b.1, r * 2.2, 0xFF4A00, 0.5 * q + 0.2),
                        1 => cv.line(a.0, a.1, b.0, b.1, r, 0xFF8A1E, 0.95),
                        _ => cv.line(a.0, a.1, b.0, b.1, r * 0.45, 0xFFE9A0, 0.95),
                    }
                }
            }
            // Vây lưng.
            for k in (3..n).step_by(4) {
                let (a, b) = (p.trail[k - 1], p.trail[k]);
                let (dx, dy) = (a.0 - b.0, a.1 - b.1);
                let l = (dx * dx + dy * dy).sqrt().max(0.01);
                let q = 1.0 - k as f32 / n as f32;
                let (nx, ny) = (dy / l, -dx / l);
                let r = s * (0.4 + 0.6 * q);
                cv.tri((a.0, a.1), (b.0, b.1), (a.0 + nx * r - dx / l * r * 0.6, a.1 + ny * r - dy / l * r * 0.6), 0xFFB040, 0.9);
            }
            let hd = (p.x, p.y);
            let v = (p.vx * p.vx + p.vy * p.vy).sqrt().max(0.01);
            let (dx, dy) = (p.vx / v, p.vy / v);
            let (nx, ny) = (-dy, dx);
            cv.glow_disc(hd.0, hd.1, s * 1.8, 0xFF5A00, 0.7);
            cv.disc(hd.0, hd.1, s * 0.62, 0xFF9A1E, 1.0);
            let jaw = (hd.0 + dx * s * 1.1, hd.1 + dy * s * 1.1);
            let open = ((p.t as f32 * 0.4).sin() * 0.5 + 0.5) * s * 0.35;
            cv.tri((hd.0 - nx * s * 0.5, hd.1 - ny * s * 0.5), jaw, (hd.0 + nx * s * 0.1, hd.1 + ny * s * 0.1), 0xFFB040, 1.0);
            cv.tri((hd.0 + nx * s * 0.5, hd.1 + ny * s * 0.5), (jaw.0 + nx * open, jaw.1 + ny * open), (hd.0 + nx * s * 0.15, hd.1 + ny * s * 0.15), 0xFF8A1E, 1.0);
            for sd in [-1.0f32, 1.0] {
                let b = (hd.0 - dx * s * 0.2 + nx * sd * s * 0.4, hd.1 - dy * s * 0.2 + ny * sd * s * 0.4);
                cv.line(b.0, b.1, b.0 - dx * s * 0.9 + nx * sd * s * 0.4, b.1 - dy * s * 0.9 + ny * sd * s * 0.4, s * 0.08, 0xFFE9A0, 0.95);
            }
            cv.disc(hd.0 + dx * s * 0.2 - nx * s * 0.25, hd.1 + dy * s * 0.2 - ny * s * 0.25, s * 0.11, INK, 1.0);
        }
        PK::Tornado => {
            let hgt = hu * 1.5;
            let a_in = (p.t as f32 / 8.0).min(1.0) * (p.life as f32 / 10.0).min(1.0);
            for k in 0..9 {
                let q = k as f32 / 8.0;
                let y = p.gy - q * hgt;
                let rr = p.size * (0.25 + 1.0 * q);
                let sway = (p.rot * 0.3 + q * 2.0).sin() * hu * 0.08 * q;
                for j in 0..3 {
                    let ph = p.rot * 1.4 + k as f32 * 0.8 + j as f32 * 2.09;
                    let (c, s) = (ph.cos(), ph.sin());
                    let x0 = p.x + sway + c * rr;
                    let x1 = p.x + sway + (ph + 0.9).cos() * rr;
                    let front = s > 0.0;
                    let col = if front { 0xF4F7FA } else { 0x8E9AA8 };
                    let w = (hu * 0.02).max(1.2) * (0.6 + q);
                    cv.line(x0, y + s * rr * 0.12, x1, y + (ph + 0.9).sin() * rr * 0.12, w + 1.0, 0x5A6470, 0.5 * a_in);
                    cv.line(x0, y + s * rr * 0.12, x1, y + (ph + 0.9).sin() * rr * 0.12, w, col, 0.85 * a_in);
                }
            }
        }
        PK::Hole => {
            let g = (p.t as f32 / p.delay.max(1) as f32).min(1.0) * (p.life as f32 / 6.0).min(1.0);
            let r = p.size * g;
            cv.glow_disc(p.x, p.y, r * 2.6, 0x7A3CFF, 0.6);
            cv.disc(p.x, p.y, r * 1.08, 0xC9A6FF, 0.95);
            cv.disc(p.x, p.y, r, 0x07060C, 1.0);
            for k in 0..3 {
                let a0 = p.t as f32 * 0.25 + k as f32 * 2.09;
                cv.arc(p.x, p.y, r * 1.6, (hu * 0.02).max(1.0), a0, a0 + 1.4, 0xB07CFF, 0.8, true);
            }
        }
        PK::Sword => {
            let al = (p.t as f32 / 6.0).min(1.0) * (p.life as f32 / 10.0).min(1.0);
            let s = p.size;
            let (x, y) = (p.x, p.y);
            if p.vy > 0.0 {
                cv.line(x, y - s * 1.1, x, y - s * 2.6, (hu * 0.012).max(1.0), 0xE8EEF6, 0.5);
            }
            if p.t <= p.delay {
                cv.glow_disc(x, y - s * 0.5, s * 0.5, 0x9FD8FF, 0.35 * al);
            }
            let wd = s * 0.07;
            let ow = (hu * 0.012).max(1.0);
            cv.tri((x - wd - ow, y - s * 0.72), (x + wd + ow, y - s * 0.72), (x, y + ow * 1.5), INK, al);
            cv.tri((x - wd, y - s * 0.72), (x + wd, y - s * 0.72), (x, y), 0xDDE4EC, al);
            cv.line(x, y - s * 0.7, x, y - s * 0.2, wd * 0.25, 0xFFFFFF, al);
            cv.line(x - s * 0.18, y - s * 0.74, x + s * 0.18, y - s * 0.74, s * 0.05 + ow, INK, al);
            cv.line(x, y - s * 0.74, x, y - s, s * 0.06 + ow, INK, al);
            cv.line(x, y - s * 0.76, x, y - s * 0.98, s * 0.05, SCARF[p.owner], al);
        }
        PK::Spike => {
            if p.t <= p.delay {
                return;
            }
            let g = ((p.t - p.delay) as f32 / 4.0).min(1.0);
            let al = (p.life as f32 / 10.0).min(1.0);
            let ht = p.size * g;
            let bw = hu * 0.13;
            let top = (p.x + p.rot * ht, p.gy - ht);
            let ow = (hu * 0.014).max(1.0);
            cv.tri((p.x - bw - ow, p.gy), (p.x + bw + ow, p.gy), (top.0, top.1 - ow * 2.0), 0x1E3A52, al);
            cv.tri((p.x - bw, p.gy), (p.x + bw, p.gy), top, 0xBFEFFF, al * 0.95);
            cv.tri((p.x - bw * 0.2, p.gy), (p.x + bw * 0.6, p.gy), top, 0xFFFFFF, al * 0.6);
            if g < 1.0 {
                cv.glow_disc(top.0, top.1, hu * 0.15, 0x9FE4FF, 0.6);
            }
        }
        PK::Strike => {
            if p.t < p.delay {
                let fl = if (p.t / 3) % 2 == 0 { 0.9 } else { 0.4 };
                let k = p.t as f32 / p.delay as f32;
                cv.glow_line(p.x - p.size, p.gy, p.x + p.size, p.gy, hu * 0.05, 0x6FB8FF, fl * k);
                cv.line(p.x - p.size * k, p.gy, p.x + p.size * k, p.gy, (hu * 0.012).max(1.0), 0xFFFFFF, fl);
            } else {
                let al = 1.0 - (p.t - p.delay) as f32 / 16.0;
                let top = (p.gy - hu * 6.0).max(-hu);
                let mut s = (p.x as u32).wrapping_mul(2654435761) | 1;
                let mut pts = Vec::new();
                let n = 9;
                for k in 0..=n {
                    s ^= s << 13;
                    s ^= s >> 17;
                    s ^= s << 5;
                    let j = if k == 0 || k == n { 0.0 } else { ((s % 1000) as f32 / 1000.0 - 0.5) * hu * 0.45 };
                    pts.push((p.x + j, top + (p.gy - top) * k as f32 / n as f32));
                }
                cv.glow_line(p.x, top, p.x, p.gy, hu * 0.25 * al, 0x6FB8FF, 0.5 * al);
                cv.polyline(&pts, (hu * 0.03).max(1.5), 0xFFFFFF, 0x6FB8FF, al);
                cv.glow_disc(p.x, p.gy, hu * 0.6 * al, 0x9FD8FF, 0.8 * al);
            }
        }
        PK::Orb => {
            let col = mix(SCARF[p.owner], 0xFFFFFF, 0.2);
            cv.line(p.x - p.vx * 2.5, p.y - p.vy * 2.5, p.x, p.y, p.size * 0.9, col, 0.35);
            cv.glow_disc(p.x, p.y, p.size * 2.4, col, 0.85);
            cv.disc(p.x, p.y, p.size * 0.6, 0xFFFFFF, 1.0);
        }
        PK::Ice => {
            let v = (p.vx * p.vx + p.vy * p.vy).sqrt().max(0.01);
            let (dx, dy) = (p.vx / v, p.vy / v);
            let (nx, ny) = (-dy, dx);
            let s = p.size;
            cv.glow_disc(p.x, p.y, s * 2.4, 0x7FD8FF, 0.7);
            let a = (p.x + dx * s * 1.4, p.y + dy * s * 1.4);
            let b = (p.x - dx * s * 0.9, p.y - dy * s * 0.9);
            let c = (p.x + nx * s * 0.6, p.y + ny * s * 0.6);
            let d = (p.x - nx * s * 0.6, p.y - ny * s * 0.6);
            cv.tri(a, c, b, 0xBFEFFF, 1.0);
            cv.tri(a, d, b, 0xE8FAFF, 1.0);
            cv.line(a.0, a.1, b.0, b.1, (hu * 0.008).max(0.8), 0xFFFFFF, 0.9);
        }
        PK::Tide => {
            let dir = sgn(p.vx);
            let s = p.size;
            let al = (p.t as f32 / 6.0).min(1.0) * (p.life as f32 / 12.0).min(1.0);
            let l = s * 1.5;
            let n = 12;
            let mut tops = Vec::with_capacity(n + 1);
            for k in 0..=n {
                let q = k as f32 / n as f32;
                let x = p.x - dir * l * (1.0 - q);
                let h = s * (0.15 + 0.7 * q.powf(1.6)) + (p.rot + q * 6.0).sin() * s * 0.04;
                tops.push((x, p.gy - h));
            }
            for k in 1..=n {
                let (a, b) = (tops[k - 1], tops[k]);
                cv.tri((a.0, p.gy), a, b, 0x1F6FD0, 0.75 * al);
                cv.tri((a.0, p.gy), b, (b.0, p.gy), 0x1F6FD0, 0.75 * al);
                cv.tri((a.0, a.1 + s * 0.12), a, b, 0x6FC0FF, 0.85 * al);
            }
            let tip = tops[n];
            let curl = (tip.0 + dir * s * 0.32, tip.1 + s * 0.12);
            cv.tri(tip, curl, (tip.0 + dir * s * 0.05, tip.1 + s * 0.3), 0x6FC0FF, 0.9 * al);
            for k in 1..=n {
                let (a, b) = (tops[k - 1], tops[k]);
                cv.line(a.0, a.1, b.0, b.1, (hu * 0.02).max(1.2) * (0.5 + k as f32 / n as f32), 0xF4FBFF, 0.95 * al);
            }
            cv.line(tip.0, tip.1, curl.0, curl.1, (hu * 0.025).max(1.2), 0xF4FBFF, 0.95 * al);
        }
        PK::Pillar => {
            let ht = p.gy - p.y;
            if ht < 1.0 {
                return;
            }
            let wd = hu * 0.2;
            let ow = (hu * 0.014).max(1.0);
            let (x0, x1, y0, y1) = (p.x - wd, p.x + wd, p.y, p.gy);
            cv.tri((x0 - ow, y0 - ow), (x1 + ow, y0 - ow), (x1 + ow, y1), INK, 0.95);
            cv.tri((x0 - ow, y0 - ow), (x1 + ow, y1), (x0 - ow, y1), INK, 0.95);
            cv.tri((x0, y0), (x1, y0), (x1, y1), 0x8C8172, 1.0);
            cv.tri((x0, y0), (x1, y1), (x0, y1), 0x8C8172, 1.0);
            cv.tri((x0, y0), (x1, y0), (x0, y0 + wd * 0.5), 0xB3A893, 1.0);
            cv.line(x0 + wd * 0.5, y0 + ht * 0.25, x0 + wd * 0.9, y0 + ht * 0.4, ow, 0x4A4238, 0.9);
            cv.line(x1 - wd * 0.4, y0 + ht * 0.55, x1 - wd * 0.9, y0 + ht * 0.75, ow, 0x4A4238, 0.9);
        }
        PK::Crow => {
            // Quạ mực: thân, đầu, mỏ và hai cánh vỗ.
            let s = p.size;
            let h = p.vy.atan2(p.vx);
            let (c, sn) = (h.cos(), h.sin());
            let flap = p.rot.sin() * 0.7;
            let ow = (hu * 0.012).max(1.0);
            let body = (p.x, p.y);
            let head = (p.x + c * s * 0.22, p.y + sn * s * 0.22);
            for side in [1.0f32, -1.0] {
                let a = h + side * (std::f32::consts::FRAC_PI_2 + 0.5 + flap);
                let mid = (p.x + a.cos() * s * 0.28, p.y + a.sin() * s * 0.28);
                let a2 = a - side * 0.6;
                let tip = (mid.0 + a2.cos() * s * 0.25, mid.1 + a2.sin() * s * 0.25);
                cv.line(body.0, body.1, mid.0, mid.1, s * 0.07 + ow, RIM, 0.7);
                cv.line(mid.0, mid.1, tip.0, tip.1, s * 0.04 + ow, RIM, 0.7);
                cv.line(body.0, body.1, mid.0, mid.1, s * 0.07, INK, 1.0);
                cv.line(mid.0, mid.1, tip.0, tip.1, s * 0.04, INK, 1.0);
            }
            let tail = (p.x - c * s * 0.3, p.y - sn * s * 0.3);
            cv.line(body.0, body.1, tail.0, tail.1, s * 0.06, INK, 1.0);
            cv.disc(body.0, body.1, s * 0.13 + ow, RIM, 0.7);
            cv.disc(body.0, body.1, s * 0.13, INK, 1.0);
            cv.disc(head.0, head.1, s * 0.09, INK, 1.0);
            cv.line(head.0, head.1, head.0 + c * s * 0.14, head.1 + sn * s * 0.14, s * 0.025, 0x3A3A40, 1.0);
            cv.disc(head.0 + c * s * 0.03, head.1 + sn * s * 0.03 - s * 0.03, (s * 0.025).max(0.8), SCARF[p.owner], 1.0);
        }
        PK::Boomer => {
            let s = p.size * 0.5;
            let ow = (hu * 0.014).max(1.0);
            for k in 0..2 {
                let a0 = p.rot + k as f32 * std::f32::consts::PI;
                cv.arc(p.x, p.y, s, s * 0.22 + ow, a0, a0 + 2.0, INK, 1.0, false);
                cv.arc(p.x, p.y, s, s * 0.22, a0, a0 + 2.0, 0xD4DAE2, 1.0, false);
            }
            cv.disc(p.x, p.y, s * 0.22, SCARF[p.owner], 1.0);
        }
        PK::Crack => {
            let al = (p.life as f32 / 14.0).min(1.0);
            let w = (hu * 0.02).max(1.2);
            if p.trail.len() > 1 {
                cv.polyline(&p.trail, w, 0x2A1A10, 0xFF7A1A, 0.9 * al);
            }
            if p.delay == 0 {
                cv.glow_disc(p.x, p.gy, hu * 0.15, 0xFF9A3A, 0.8);
            }
        }
        PK::Hand => {
            let s = p.size;
            let col = mix(SCARF[p.owner], 0xFFE9A0, 0.55);
            let ow = (hu * 0.016).max(1.2);
            let al = (p.life as f32 / 12.0).min(1.0);
            if p.vy >= 0.0 {
                // Bóng in dưới đất báo trước.
                let k = (p.t as f32 / p.delay.max(1) as f32).min(1.0);
                cv.glow_line(p.x - s * 0.8 * k, p.gy, p.x + s * 0.8 * k, p.gy, hu * 0.06, 0x000000, 0.45);
            }
            let (x, y) = (p.x, p.y);
            for pass in 0..2 {
                let (add, c, a) = if pass == 0 { (ow, INK, 0.9 * al) } else { (0.0, col, 0.9 * al) };
                cv.line(x, y - s * 0.3, x, y - s * 2.2, s * 0.34 + add, c, a);
                cv.disc(x, y, s * 0.38 + add, c, a);
                for k in 0..4 {
                    let fx0 = x - s * 0.27 + k as f32 * s * 0.18;
                    let len = s * [0.32, 0.4, 0.38, 0.3][k];
                    cv.line(fx0, y + s * 0.1, fx0, y + s * 0.1 + len, s * 0.075 + add, c, a);
                }
                cv.line(x + s * 0.32, y - s * 0.05, x + s * 0.55, y + s * 0.12, s * 0.08 + add, c, a);
            }
            cv.glow_disc(x, y + s * 0.2, s * 0.9, col, 0.25 * al);
        }
    }
}

fn draw_fx(cv: &mut Canvas, e: &Fx, hu: f32) {
    let k = e.t as f32 / e.life as f32;
    let fade = 1.0 - k;
    let ow = (hu * 0.012).max(1.0);
    match &e.k {
        FxK::Feather { col, rot, .. } => {
            let a = (k * 6.0).min(1.0) * (fade * 2.5).min(1.0);
            let l = hu * 0.14;
            let (c, sn) = ((rot + 1.2).cos(), (rot + 1.2).sin());
            let (x0, y0, x1, y1) = (e.x - c * l * 0.5, e.y - sn * l * 0.5, e.x + c * l * 0.5, e.y + sn * l * 0.5);
            let th = (hu * 0.022).max(1.4);
            cv.line(x0, y0, x1, y1, th + 1.0, RIM, 0.8 * a);
            cv.line(x0, y0, x1, y1, th, INK, a);
            cv.line(x0 + (x1 - x0) * 0.6, y0 + (y1 - y0) * 0.6, x1, y1, th * 0.7, *col, a);
        }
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
        FxK::Star { r, col, rot } => {
            let g = if k < 0.25 { 0.6 + k * 1.6 } else { 1.0 - (k - 0.25) * 0.5 };
            let rr = r * g;
            let a = rot * std::f32::consts::TAU;
            cv.glow_disc(e.x, e.y, rr * 0.8, *col, 0.6 * fade);
            for (ang, len, wd) in [(a, rr * 1.25, rr * 0.11), (a + std::f32::consts::FRAC_PI_2, rr * 0.8, rr * 0.09)] {
                let (c, s) = (ang.cos(), ang.sin());
                let (nx, ny) = (-s * wd, c * wd);
                for sg in [-1.0f32, 1.0] {
                    let tip = (e.x + c * len * sg, e.y + s * len * sg);
                    cv.tri((e.x + nx, e.y + ny), (e.x - nx, e.y - ny), tip, *col, 0.95 * fade);
                    cv.tri((e.x + nx * 0.4, e.y + ny * 0.4), (e.x - nx * 0.4, e.y - ny * 0.4), (e.x + c * len * sg * 0.8, e.y + s * len * sg * 0.8), 0xFFFFFF, fade);
                }
            }
            cv.disc(e.x, e.y, rr * 0.16, 0xFFFFFF, fade);
        }
        FxK::Shard { vx, vy, col } => {
            let w = (hu * 0.014).max(1.0);
            cv.glow_line(e.x, e.y, e.x - vx * 2.2, e.y - vy * 2.2, w * 2.5, *col, 0.5 * fade);
            cv.line(e.x, e.y, e.x - vx * 2.2, e.y - vy * 2.2, w, 0xFFFFFF, fade);
        }
        FxK::Burst { r, rot } => {
            let n = 12;
            let w = (hu * 0.012).max(1.0);
            for q in 0..n {
                let a = q as f32 / n as f32 * std::f32::consts::TAU + rot * 3.0 + ((q * 37 % 7) as f32 - 3.0) * 0.05;
                let (c, s) = (a.cos(), a.sin());
                let l0 = r * (0.45 + 0.6 * k);
                let l1 = r * (0.75 + 0.9 * k) * (0.8 + 0.2 * ((q * 13 % 5) as f32 / 4.0));
                cv.line(e.x + c * l0, e.y + s * l0, e.x + c * l1, e.y + s * l1, w + 1.0, INK, 0.6 * fade);
                cv.line(e.x + c * l0, e.y + s * l0, e.x + c * l1, e.y + s * l1, w, 0xFFFFFF, 0.95 * fade);
            }
        }
        FxK::Ink { vx, vy, r, col, land } => {
            if *land {
                // Vết mực loang, nhạt dần.
                let al = ((e.life - e.t) as f32 / 60.0).min(1.0) * 0.8;
                cv.ellipse(e.x, e.y, r * 1.8, r * 0.55, *col, al);
            } else {
                cv.line(e.x - vx * 1.5, e.y - vy * 1.5, e.x, e.y, *r * 0.7, *col, 0.9);
                cv.disc(e.x, e.y, *r, *col, 0.95);
            }
        }
        FxK::Brush { len, ang, w, seed } => {
            // Nét bút lông: vẽ nhanh trong 6 khung, các sợi lông tạo vệt xơ, mờ dần.
            let grow = (e.t as f32 / 6.0).min(1.0);
            let al = if k < 0.6 { 1.0 } else { ((1.0 - k) / 0.4).max(0.0) };
            let (c, s) = (ang.cos(), ang.sin());
            let (nx, ny) = (-s, c);
            let segs = 28;
            let upto = (segs as f32 * grow) as usize;
            let geo = |q: usize| {
                let t0 = q as f32 / segs as f32;
                let t1 = (q + 1) as f32 / segs as f32;
                let tm = (t0 + t1) * 0.5;
                let thick = w * (std::f32::consts::PI * tm).sin().powf(0.6) * (1.0 - tm * 0.35) * al;
                ((e.x + c * len * t0, e.y + s * len * t0), (e.x + c * len * t1, e.y + s * len * t1), tm, thick)
            };
            for q in 0..upto {
                let (p0, p1, _, thick) = geo(q);
                cv.line(p0.0, p0.1, p1.0, p1.1, thick + ow, RIM, 0.5);
            }
            for q in 0..upto {
                let (p0, p1, tm, thick) = geo(q);
                if tm < 0.72 {
                    cv.line(p0.0, p0.1, p1.0, p1.1, thick, INK, 1.0);
                } else {
                    // Đuôi nét khô: tách thành vài sợi lông.
                    for b in 0..4u32 {
                        let h = seed.wrapping_mul(2654435761).wrapping_add(b * 97) >> 9;
                        if h % 4 == 0 && tm > 0.85 {
                            continue;
                        }
                        let off = (b as f32 - 1.5) / 1.5 * thick * 0.75;
                        cv.line(p0.0 + nx * off, p0.1 + ny * off, p1.0 + nx * off, p1.1 + ny * off, thick * 0.28, INK, 1.0);
                    }
                }
            }
        }
        FxK::Glass { r, seed } => {
            // Vết nứt kính: tia gãy khúc toả ra, vài vòng nứt nối các tia; lan nhanh rồi mờ dần.
            let grow = (e.t as f32 / 8.0).min(1.0);
            let al = if k < 0.7 { 1.0 } else { (1.0 - k) / 0.3 };
            let hsh = |a: u32| {
                let x = a.wrapping_mul(2654435761) ^ seed.wrapping_mul(40503);
                ((x >> 8) & 0xFFFF) as f32 / 65535.0
            };
            let rays = 9u32;
            let mut pts: Vec<[P2; 7]> = Vec::new();
            for q in 0..rays {
                let base = q as f32 / rays as f32 * std::f32::consts::TAU + hsh(q) * 0.4;
                let len = r * (0.55 + 0.45 * hsh(q + 50));
                let mut arr = [(e.x, e.y); 7];
                let mut ang = base;
                for m in 1..7u32 {
                    ang += (hsh(q * 7 + m) - 0.5) * 0.5;
                    let d = len * m as f32 / 6.0 * grow;
                    arr[m as usize] = (e.x + ang.cos() * d, e.y + ang.sin() * d);
                }
                pts.push(arr);
            }
            let lw = (hu * 0.012).max(0.9);
            for arr in &pts {
                for m in 1..7 {
                    let (p, q2) = (arr[m - 1], arr[m]);
                    let wd = lw * (1.3 - m as f32 * 0.15);
                    cv.line(p.0, p.1, q2.0, q2.1, wd + 0.7, 0x2A2E36, 0.4 * al);
                    cv.line(p.0, p.1, q2.0, q2.1, wd, 0xF4FAFF, 0.8 * al);
                }
            }
            // Vòng nứt nối các tia ở nấc 2 và 4.
            for ring in [3usize] {
                for q in 0..pts.len() {
                    if hsh(q as u32 * 13 + ring as u32) < 0.3 {
                        continue;
                    }
                    let (p, q2) = (pts[q][ring], pts[(q + 1) % pts.len()][ring]);
                    cv.line(p.0, p.1, q2.0, q2.1, lw + 0.6, 0x2A2E36, 0.4 * al);
                    cv.line(p.0, p.1, q2.0, q2.1, lw * 0.8, 0xFFFFFF, 0.85 * al);
                }
            }
            // Mảnh kính sáng ở tâm.
            cv.glow_disc(e.x, e.y, r * 0.12 * grow, 0xFFFFFF, 0.6 * al);
        }
        FxK::Enso { r, a0, col } => {
            let grow = (e.t as f32 / 16.0).min(1.0);
            let al = if k < 0.7 { 0.85 } else { (1.0 - k) / 0.3 * 0.85 };
            let n = 48;
            let span = std::f32::consts::TAU * 0.9;
            let upto = (n as f32 * grow) as usize;
            for q in 0..upto {
                let t = q as f32 / n as f32;
                let (b0, b1) = (a0 + span * t, a0 + span * (t + 1.0 / n as f32));
                let wd = r * 0.05 * (1.0 - t * 0.7) * (0.85 + 0.15 * (q as f32 * 1.7).sin());
                let rr = r * (1.0 + 0.04 * (t * 9.0).sin());
                let rr2 = r * (1.0 + 0.04 * ((t + 1.0 / n as f32) * 9.0).sin());
                let (p0, p1) = ((e.x + b0.cos() * rr, e.y + b0.sin() * rr), (e.x + b1.cos() * rr2, e.y + b1.sin() * rr2));
                cv.line(p0.0, p0.1, p1.0, p1.1, (wd * al).max(0.6), *col, al.clamp(0.0, 1.0).powf(0.3));
            }
        }
        FxK::Fist { ang } => {
            let rr = hu * 0.05;
            cv.line(e.x - ang.cos() * rr * 2.5, e.y - ang.sin() * rr * 2.5, e.x, e.y, rr * 0.8, 0xE4E6EA, 0.5 * fade);
            cv.disc(e.x, e.y, rr + ow, RIM, 0.8 * fade);
            cv.disc(e.x, e.y, rr, INK, 0.8 * fade);
        }
    }
}
