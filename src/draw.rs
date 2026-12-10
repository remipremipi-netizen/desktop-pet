// Vẽ pixel art: Canvas + toàn bộ sprite và phụ kiện.

// Lưới vẽ (ô), mỗi ô = `s` pixel thật. Khung rộng để chứa dù, khói, biển báo...
pub const GW: i32 = 40;
pub const GH: i32 = 42;
// Góc trên-trái của thân con vật trong lưới (thân 14 x 10 ô).
pub const BODY_X: i32 = 13;
pub const BODY_Y: i32 = 16;
pub const BODY_W: i32 = 14;
pub const BODY_H: i32 = 10;

// Màu 0xAARRGGBB (đục). Màu mờ dùng `with_alpha` (premultiplied).
pub const ORANGE: u32 = 0xFFD9_7757;
pub const ORANGE_DARK: u32 = 0xFFB3_5A40;
pub const EYE: u32 = 0xFF1E_1E1E;
pub const RED: u32 = 0xFFC9_503A;
pub const CREAM: u32 = 0xFFF3_E7D3;
pub const WHITE: u32 = 0xFFF5_F5F5;
pub const ROPE: u32 = 0xFF9A_9A9A;
pub const LINE: u32 = 0xFFDD_DDDD;
pub const GRAY: u32 = 0xFF8C_8C96;
pub const GRAY_DARK: u32 = 0xFF5A_5A64;
pub const YELLOW: u32 = 0xFFFF_D34D;
pub const FLAME: u32 = 0xFFFF_8A3D;
pub const FLAME_DARK: u32 = 0xFFE0_502A;
pub const BROWN: u32 = 0xFF8B_5A2B;
pub const COFFEE: u32 = 0xFF5C_3A1E;
pub const STRAW: u32 = 0xFFE8_C468;
pub const SMOKE: u32 = 0xFFC8_C8C8;
pub const DUST: u32 = 0xFFB8_A58A;
pub const HEART: u32 = 0xFFFF_5A7A;
pub const ZCOL: u32 = 0xFFE6_E6F0;
pub const STAR: u32 = 0xFFFF_E066;
pub const CAP: u32 = 0xFF5B_7BD5;
pub const SWEAT: u32 = 0xFF7F_C8FF;
pub const FISH: u32 = 0xFF4F_A3E0;
pub const NOTE: u32 = 0xFFB4_8CFF;
pub const SAND: u32 = 0xFFF0_D59A;
pub const SAND_DARK: u32 = 0xFFD4_B06A;
pub const SEA_FOAM: u32 = 0xFFE8_F6FF;
pub const SEA_LIGHT: u32 = 0xFF5E_C8F0;
pub const SEA: u32 = 0xFF2E_9BD6;
pub const SEA_DEEP: u32 = 0xFF1F_7AB8;
pub const WOOD: u32 = 0xFFB0_7A45;
pub const GREEN: u32 = 0xFF4C_B04A;
pub const PINK: u32 = 0xFFFF_7FB0;

/// Bảng màu thân: (tên, màu chính, màu bụng/viền dưới).
pub const COLORS: [(&str, u32, u32); 7] = [
    ("Cam", ORANGE, ORANGE_DARK),
    ("Xanh dương", 0xFF5B_8DEF, 0xFF3F_67B8),
    ("Xanh lá", 0xFF6C_C24A, 0xFF4A_9234),
    ("Hồng", 0xFFF2_8DB2, 0xFFC9_668A),
    ("Tím", 0xFFA5_7FE0, 0xFF7D_5AB5),
    ("Vàng", 0xFFF2_C14E, 0xFFC2_9530),
    ("Xám", 0xFF9A_9AA6, 0xFF6E_6E7A),
];

// ---------- Sprite ----------

pub const BODY: [&str; 8] = [
    "...OOOOOOOO...",
    "..OOOOOOOOOO..",
    "..OOOOOOOOOO..",
    "..OOOOOOOOOO..",
    "OOOOOOOOOOOOOO",
    "OOOOOOOOOOOOOO",
    "..OOOOOOOOOO..",
    "..DDDDDDDDDD..",
];
pub const LEGS_A: [&str; 2] = ["..O.O....O.O..", "..O.O....O.O.."];
pub const LEGS_B: [&str; 2] = ["...O.O..O.O...", "...O.O..O.O..."];

// Nhìn nghiêng, quay sang phải.
pub const SIDE: [&str; 8] = [
    "...OOOOOOOOO..",
    "..OOOOOOOOOOO.",
    "..OOOOOOOOOOO.",
    "..OOOOOOOOOOO.",
    "..OOOOOOOOOOOO",
    "..OOOOOOOOOOOO",
    "..OOOOOOOOOOO.",
    "..DDDDDDDDDDD.",
];
pub const SIDE_EYE_COL: i32 = 10;
pub const SIDE_LEGS: [[&str; 2]; 4] = [
    ["...O..O..O..O.", "...O..O..O..O."],
    ["..O..O..O..O..", "...O..O..O..O."],
    ["...O..O..O..O.", "...O..O..O..O."],
    ["....O..O..O..O", "...O..O..O..O."],
];

// Mũ ngủ, hàng -3..0 (đè lên hàng đầu của thân).
const NIGHTCAP: [&str; 4] = [
    "...........W..",
    "........BBB...",
    "....BBBBBB....",
    "...WWWWWWWW...",
];

// Quyển sách cầm trước bụng, hàng 4..6.
const BOOK: [&str; 3] = ["...cccbbccc...", "..ccccbbcccc..", "..bbbbbbbbbb.."];

pub const Z_SHAPE: [&str; 4] = ["ZZZZ", "..Z.", ".Z..", "ZZZZ"];
pub const HEART_SHAPE: [&str; 4] = [".H.H.", "HHHHH", ".HHH.", "..H.."];
pub const NOTE_SHAPE: [&str; 4] = ["..##", "..#.", "###.", "###."];
pub const SWEAT_SHAPE: [&str; 3] = [".#.", "###", ".#."];
pub const FISH_SHAPE: [&str; 3] = [".###.#", "######", ".###.#"];
pub const CLOUD_SHAPE: [&str; 3] = [".##.", "####", ".##."];
pub const BUBBLE_SHAPE: [&str; 3] = [".#.", "#.#", ".#."];

/// Biểu tượng trên biển nhắc (5x5). g = kính, w = nước, R = đỏ, G = lá.
pub const ICON_GLASS: [&str; 5] = ["g...g", "g...g", "gwwwg", "gwwwg", ".ggg."];
pub const ICON_TOMATO: [&str; 5] = ["..G..", ".GRG.", "RRRRR", "RRRRR", ".RRR."];
pub const ICON_BOWL: [&str; 5] = [".W.W.", "WWWWW", "RRRRR", ".RRR.", "..R.."];
pub const ICON_CLOCK: [&str; 5] = [".KKK.", "KWKWK", "KWKKK", "KWWWK", ".KKK."];
pub const ICON_BATTERY: [&str; 5] = ["..K..", ".KKK.", ".K.K.", ".KRK.", ".KKK."];
pub const ICON_LIXI: [&str; 5] = ["RRRRR", "RRYRR", "RYYYR", "RRYRR", "RRRRR"];

/// Màu ô tô (thân, theo chỉ số).
pub const CAR_COLORS: [u32; 4] = [RED, CAP, 0xFFF2_C14E, GREEN];
pub const GLASS: u32 = 0xFFB8_E4FF;
pub const SNOW: u32 = 0xFFFA_FAFF;
pub const RAIN: u32 = 0xFF8F_C8F5;
pub const CLOUD_DARK: u32 = 0xFF7A_808C;
pub const CARROT: u32 = 0xFFFF_8A2A;

const DIGITS: [[&str; 5]; 10] = [
    ["###", "#.#", "#.#", "#.#", "###"],
    [".#.", "##.", ".#.", ".#.", "###"],
    ["###", "..#", "###", "#..", "###"],
    ["###", "..#", "###", "..#", "###"],
    ["#.#", "#.#", "###", "..#", "..#"],
    ["###", "#..", "###", "..#", "###"],
    ["###", "#..", "###", "#.#", "###"],
    ["###", "..#", "..#", ".#.", ".#."],
    ["###", "#.#", "###", "#.#", "###"],
    ["###", "#.#", "###", "..#", "###"],
];
const COLON: [&str; 5] = [".", "#", ".", "#", "."];

fn palette(ch: u8, body: u32, body_dark: u32) -> Option<u32> {
    Some(match ch {
        b'O' => body,
        b'D' => body_dark,
        b'K' => EYE,
        b'B' => CAP,
        b'W' => WHITE,
        b'b' => BROWN,
        b'c' => CREAM,
        _ => return None,
    })
}

pub fn with_alpha(c: u32, a: f32) -> u32 {
    let a8 = (a.clamp(0.0, 1.0) * 255.0) as u32;
    let r = ((c >> 16) & 0xFF) * a8 / 255;
    let g = ((c >> 8) & 0xFF) * a8 / 255;
    let b = (c & 0xFF) * a8 / 255;
    (a8 << 24) | (r << 16) | (g << 8) | b
}

pub fn darken(c: u32) -> u32 {
    let r = ((c >> 16) & 0xFF) * 4 / 5;
    let g = ((c >> 8) & 0xFF) * 4 / 5;
    let b = (c & 0xFF) * 4 / 5;
    0xFF00_0000 | (r << 16) | (g << 8) | b
}

// ---------- Canvas ----------

/// Cách đặt thân con vật: bình thường, bám tường phải/trái, hay lộn ngược trên trần.
#[derive(Clone, Copy, PartialEq)]
pub enum Xf {
    Normal,
    ClimbRight,
    ClimbLeft,
    Ceiling,
}

pub struct Canvas<'a> {
    pub buf: &'a mut [u32],
    pub w: i32,
    pub h: i32,
    pub s: i32,
    /// Gốc toạ độ của thân (pixel trong canvas).
    pub ox: i32,
    pub oy: i32,
    pub xf: Xf,
    /// Không vẽ pixel có y >= clip_y (dùng để "chui" ra sau taskbar).
    pub clip_y: i32,
    /// Màu thân (đổi được theo từng con).
    pub body: u32,
    pub body_dark: u32,
}

impl<'a> Canvas<'a> {
    pub fn new(buf: &'a mut [u32], w: i32, h: i32, s: i32) -> Self {
        Canvas {
            buf,
            w,
            h,
            s,
            ox: BODY_X * s,
            oy: BODY_Y * s,
            xf: Xf::Normal,
            clip_y: h,
            body: ORANGE,
            body_dark: ORANGE_DARK,
        }
    }

    /// Đặt màu thân theo chỉ số trong `COLORS`.
    pub fn set_color(&mut self, idx: usize) {
        let (_, c, d) = COLORS[idx % COLORS.len()];
        self.body = c;
        self.body_dark = d;
    }

    /// Trộn màu premultiplied `c` lên pixel (src-over).
    pub fn blend(&mut self, x: i32, y: i32, c: u32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || y >= self.clip_y {
            return;
        }
        let i = (y * self.w + x) as usize;
        let a = c >> 24;
        if a >= 255 {
            self.buf[i] = c;
            return;
        }
        let d = self.buf[i];
        let inv = 255 - a;
        let ch = |sh: u32| (((c >> sh) & 0xFF) + ((d >> sh) & 0xFF) * inv / 255).min(255);
        self.buf[i] = (ch(24) << 24) | (ch(16) << 16) | (ch(8) << 8) | ch(0);
    }

    /// Ô thân (c, r) màu đục `color` với độ mờ `a`, trộn lên nền (có lật/xoay như `bcell`).
    pub fn bcell_a(&mut self, c: i32, r: i32, color: u32, a: f32, flip: bool) {
        let (x, y) = self.map(c, r, flip);
        let pc = with_alpha(color, a);
        let s = self.s;
        for dy in 0..s {
            for dx in 0..s {
                self.blend(x + dx, y + dy, pc);
            }
        }
    }

    /// Ô tuyệt đối trong lưới, màu đục `c` với độ mờ `a`.
    pub fn cell_a(&mut self, gx: i32, gy: i32, c: u32, a: f32) {
        if a <= 0.0 {
            return;
        }
        let pc = with_alpha(c, a);
        let s = self.s;
        for dy in 0..s {
            for dx in 0..s {
                self.blend(gx * s + dx, gy * s + dy, pc);
            }
        }
    }

    pub fn px(&mut self, x: i32, y: i32, c: u32) {
        if x >= 0 && y >= 0 && x < self.w && y < self.h && y < self.clip_y {
            self.buf[(y * self.w + x) as usize] = c;
        }
    }

    pub fn block(&mut self, x: i32, y: i32, size: i32, c: u32) {
        for dy in 0..size {
            for dx in 0..size {
                self.px(x + dx, y + dy, c);
            }
        }
    }

    /// Ô tuyệt đối trong lưới.
    pub fn cell(&mut self, gx: i32, gy: i32, c: u32) {
        let s = self.s;
        self.block(gx * s, gy * s, s, c);
    }

    /// Toạ độ pixel (góc trên-trái) của ô thân (c, r), có lật ngang và xoay theo `xf`.
    pub fn map(&self, c: i32, r: i32, flip: bool) -> (i32, i32) {
        let col = if flip { BODY_W - 1 - c } else { c };
        let (cx, cy) = match self.xf {
            Xf::Normal => (col, r),
            Xf::ClimbRight => (r, BODY_W - 1 - col),
            Xf::ClimbLeft => (BODY_H - 1 - r, BODY_W - 1 - col),
            Xf::Ceiling => (col, BODY_H - 1 - r),
        };
        (self.ox + cx * self.s, self.oy + cy * self.s)
    }

    pub fn center(&self, c: i32, r: i32, flip: bool) -> (i32, i32) {
        let (x, y) = self.map(c, r, flip);
        (x + self.s / 2, y + self.s / 2)
    }

    pub fn bcell(&mut self, c: i32, r: i32, color: u32, flip: bool) {
        let (x, y) = self.map(c, r, flip);
        let s = self.s;
        self.block(x, y, s, color);
    }

    pub fn sprite(&mut self, rows: &[&str], r0: i32, flip: bool) {
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                if let Some(color) = palette(ch, self.body, self.body_dark) {
                    self.bcell(c as i32, r0 + r as i32, color, flip);
                }
            }
        }
    }

    pub fn pattern(&mut self, rows: &[&str], x: i32, y: i32, unit: i32, c: u32) {
        for (r, row) in rows.iter().enumerate() {
            for (col, ch) in row.bytes().enumerate() {
                if ch != b'.' {
                    self.block(x + col as i32 * unit, y + r as i32 * unit, unit, c);
                }
            }
        }
    }

    pub fn line(&mut self, (mut x0, mut y0): (i32, i32), (x1, y1): (i32, i32), c: u32, t: i32) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            self.block(x0, y0, t, c);
            if x0 == x1 && y0 == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x0 += sx;
            }
            if e2 <= dx {
                err += dx;
                y0 += sy;
            }
        }
    }
}

// ---------- Thân ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Eyes {
    Open(i32), // lệch -1/0/+1 theo hướng nhìn
    Closed,
    Cross,
    Down,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mouth {
    None,
    Line,
    Open,
}

/// Thân nhìn chính diện. `squash` = bẹp xuống 1 ô (ngủ / vừa tiếp đất).
pub fn front(cv: &mut Canvas, legs: &[&str], squash: bool, eyes: Eyes, mouth: Mouth) {
    let dy = squash as i32;
    cv.sprite(&BODY, dy, false);
    if squash {
        cv.sprite(&legs[1..], 9, false);
    } else {
        cv.sprite(legs, 8, false);
    }
    for base in [4, 9] {
        match eyes {
            Eyes::Open(look) => {
                cv.bcell(base + look, 2 + dy, EYE, false);
                cv.bcell(base + look, 3 + dy, EYE, false);
            }
            Eyes::Down => cv.bcell(base, 3 + dy, EYE, false),
            Eyes::Closed => {
                let out = if base == 4 { -1 } else { 1 };
                cv.bcell(base, 3 + dy, EYE, false);
                cv.bcell(base + out, 3 + dy, EYE, false);
            }
            Eyes::Cross => {
                for (c, r) in [(-1, 1), (1, 1), (0, 2), (-1, 3), (1, 3)] {
                    cv.bcell(base + c, r + dy, EYE, false);
                }
            }
        }
    }
    match mouth {
        Mouth::None => {}
        Mouth::Line => {
            cv.bcell(6, 5 + dy, EYE, false);
            cv.bcell(7, 5 + dy, EYE, false);
        }
        Mouth::Open => {
            for (c, r) in [(6, 5), (7, 5), (6, 6), (7, 6)] {
                cv.bcell(c, r + dy, EYE, false);
            }
        }
    }
}

pub fn side(cv: &mut Canvas, frame: usize, flip: bool, eye_open: bool) {
    cv.sprite(&SIDE, 0, flip);
    cv.sprite(&SIDE_LEGS[frame % 4], 8, flip);
    if eye_open {
        cv.bcell(SIDE_EYE_COL, 2, EYE, flip);
    }
    cv.bcell(SIDE_EYE_COL, 3, EYE, flip);
}

/// Thân nhìn nghiêng không có chân (ngồi trong ô tô).
pub fn side_body(cv: &mut Canvas, flip: bool, eye_open: bool) {
    cv.sprite(&SIDE, 0, flip);
    if eye_open {
        cv.bcell(SIDE_EYE_COL, 2, EYE, flip);
    }
    cv.bcell(SIDE_EYE_COL, 3, EYE, flip);
}

/// Giơ tay (phải, hoặc trái nếu `left`).
pub fn arm(cv: &mut Canvas, left: bool, up: bool) {
    for (c, r) in [(12, 4), (13, 4), (12, 5), (13, 5)] {
        cv.bcell(c, r, 0, left);
    }
    let body = cv.body;
    cv.bcell(12, 4, body, left);
    cv.bcell(12, 5, body, left);
    let cells: [(i32, i32); 3] = if up {
        [(13, 3), (14, 2), (14, 1)]
    } else {
        [(13, 3), (14, 2), (15, 2)]
    };
    for (c, r) in cells {
        cv.bcell(c, r, body, left);
    }
}

pub fn nightcap(cv: &mut Canvas, flip: bool, dy: i32) {
    cv.sprite(&NIGHTCAP, -3 + dy, flip);
}

// ---------- Phụ kiện ----------

pub fn broom(cv: &mut Canvas, flip: bool, swing: bool) {
    let off = if swing { 0 } else { 1 };
    for (c, r) in [(13, 5), (14, 6), (15, 7), (16 + off, 8)] {
        cv.bcell(c, r, BROWN, flip);
    }
    for c in 15..19 {
        cv.bcell(c + off, 9, STRAW, flip);
    }
    cv.bcell(16 + off, 9, darken(STRAW), flip);
}

pub fn stars(cv: &mut Canvas, tick: u64) {
    let s = cv.s as f32;
    let cx = cv.ox as f32 + 7.0 * s;
    let cy = cv.oy as f32 - 1.5 * s;
    let u = (cv.s * 2 / 3).max(1);
    for i in 0..3 {
        let a = tick as f32 * 0.12 + i as f32 * 2.094;
        let x = (cx + a.cos() * 6.0 * s) as i32;
        let y = (cy + a.sin() * 1.5 * s) as i32;
        for (dx, dy) in [(0, 0), (-1, 0), (1, 0), (0, -1), (0, 1)] {
            cv.block(x + dx * u, y + dy * u, u, STAR);
        }
    }
}

pub fn jetpack(cv: &mut Canvas, flame: i32) {
    for base in [-2, 14] {
        for r in 3..7 {
            cv.bcell(base, r, GRAY, false);
            cv.bcell(base + 1, r, GRAY, false);
        }
        cv.bcell(base, 7, GRAY_DARK, false);
        cv.bcell(base + 1, 7, GRAY_DARK, false);
        for i in 0..flame {
            let color = if i == 0 {
                YELLOW
            } else if i < flame - 1 {
                FLAME
            } else {
                FLAME_DARK
            };
            if i < flame - 1 || i == 0 {
                cv.bcell(base, 8 + i, color, false);
                cv.bcell(base + 1, 8 + i, color, false);
            } else {
                cv.bcell(base + (i % 2), 8 + i, color, false);
            }
        }
    }
}

pub fn parachute(cv: &mut Canvas) {
    let s = cv.s;
    let rows = 7;
    let cw = 22;
    let ox = BODY_X - 4;
    let half = cw / 2;
    let t = (s / 3).max(1);
    let bottom = rows * s - 1;
    let arm_y = (BODY_Y + 4) * s + s / 2;
    let top_y = BODY_Y * s + s / 2;
    let px = |gx: i32| (ox + gx) * s;
    cv.line((px(1), bottom), (BODY_X * s + s / 2, arm_y), ROPE, t);
    cv.line(
        (px(cw - 1), bottom),
        ((BODY_X + 13) * s + s / 2, arm_y),
        ROPE,
        t,
    );
    cv.line((px(7), bottom), ((BODY_X + 3) * s, top_y), ROPE, t);
    cv.line((px(cw - 7), bottom), ((BODY_X + 11) * s, top_y), ROPE, t);
    for gy in 0..rows {
        for gx in 0..cw {
            let fx = (gx as f32 + 0.5 - half as f32) / (half as f32 - 0.5);
            let fy = (rows as f32 - gy as f32 - 0.5) / rows as f32;
            if fx * fx + fy * fy > 1.0 {
                continue;
            }
            let idx = if gx < half { half - 1 - gx } else { gx - half };
            let mut c = if (idx / 3) % 2 == 0 { CREAM } else { RED };
            if gy == rows - 1 {
                c = darken(c);
            }
            cv.cell(ox + gx, gy, c);
        }
    }
}

pub fn book(cv: &mut Canvas, flipping: bool) {
    cv.sprite(&BOOK, 4, false);
    if flipping {
        for c in 7..10 {
            cv.bcell(c, 3, CREAM, false);
        }
    }
}

pub fn cup(cv: &mut Canvas, sip: bool) {
    let r0 = if sip { 1 } else { 4 };
    cv.bcell(14, r0, COFFEE, false);
    cv.bcell(15, r0, COFFEE, false);
    for r in r0 + 1..r0 + 3 {
        cv.bcell(14, r, WHITE, false);
        cv.bcell(15, r, WHITE, false);
    }
    cv.bcell(16, r0 + 1, WHITE, false);
}

/// Cần câu: chĩa lên phía trước, dây thả xuống dưới chân (qua taskbar).
pub fn rod(cv: &mut Canvas, flip: bool, bob: i32) {
    for (c, r) in [(13, 4), (14, 3), (15, 2), (16, 1), (17, 0), (18, -1)] {
        cv.bcell(c, r, BROWN, flip);
    }
    let tip = cv.center(18, -1, flip);
    let end = cv.center(18, 13 + bob, flip);
    cv.line(tip, end, LINE, 1);
    cv.bcell(18, 13 + bob, RED, flip);
    cv.bcell(18, 14 + bob, WHITE, flip);
}

/// Tờ giấy (file) đang bị ăn, co dần lại.
pub fn paper(cv: &mut Canvas, size: i32) {
    for r in 0..size {
        for c in 0..size {
            let color = if r % 2 == 1 && c > 0 { GRAY } else { WHITE };
            cv.bcell(6 + c, 5 + r, color, false);
        }
    }
}

/// Biển báo giờ giơ trên đầu: "HH:00".
pub fn sign(cv: &mut Canvas, hour: i32) {
    let text = format!("{:02}:00", hour);
    let widths: Vec<i32> = text
        .chars()
        .map(|ch| if ch == ':' { 1 } else { 3 })
        .collect();
    let tw: i32 = widths.iter().sum::<i32>() + widths.len() as i32 - 1;
    let (bw, bh) = (tw + 4, 9);
    let bx = BODY_X + 7 - bw / 2;
    let by = BODY_Y - 12;
    for gy in by..by + bh {
        for gx in bx..bx + bw {
            let edge = gy == by || gy == by + bh - 1 || gx == bx || gx == bx + bw - 1;
            cv.cell(gx, gy, if edge { BROWN } else { CREAM });
        }
    }
    for gy in by + bh..BODY_Y {
        cv.cell(BODY_X + 7, gy, BROWN);
    }
    let s = cv.s;
    let mut x = bx + 2;
    for (ch, w) in text.chars().zip(widths) {
        let glyph: &[&str] = match ch {
            ':' => &COLON,
            d => &DIGITS[d.to_digit(10).unwrap_or(0) as usize],
        };
        cv.pattern(glyph, x * s, (by + 2) * s, s, EYE);
        x += w + 1;
    }
}

// ---------- Cảnh biển ----------

/// Hàng lưới của mặt sàn khi con vật đứng trên sàn (ngay dưới chân).
pub const FLOOR_ROW: i32 = BODY_Y + BODY_H;
/// Mặt nước (khi bơi) cao hơn sàn 3 ô.
pub const SURFACE_ROW: i32 = FLOOR_ROW - 3;

/// Số giả ngẫu nhiên cố định theo toạ độ (để hạt cát / lấp lánh không nhảy lung tung).
fn hash2(a: i32, b: i32) -> u32 {
    let mut h = (a as u32).wrapping_mul(0x9E37_79B1) ^ (b as u32).wrapping_mul(0x85EB_CA77);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^ (h >> 12)
}

/// Độ mờ dần ở hai mép trái/phải cửa sổ, để mảng nước/cát không bị cắt thẳng.
fn edge_fade(gx: i32) -> f32 {
    let e = gx.min(GW - 1 - gx);
    ((e + 1) as f32 / 6.0).min(1.0)
}

/// Biển: sóng gắn với toạ độ màn hình (`wx_cells`) nên con vật bơi "xuyên qua" nước.
/// `dy` = mặt sàn thật thấp hơn chân con vật bao nhiêu ô (khi đang lao xuống).
pub fn water(cv: &mut Canvas, wx_cells: i32, tick: u64, alpha: f32, dy: i32) {
    if alpha <= 0.0 {
        return;
    }
    let t = tick as f32;
    let bottom = FLOOR_ROW + 6 + dy;
    for gx in 0..GW {
        let x = (gx + wx_cells) as f32;
        let wave = (x * 0.55 + t * 0.07).sin() + (x * 0.23 - t * 0.05).sin() * 0.6;
        let top = SURFACE_ROW + dy - if wave > 0.8 { 1 } else { 0 };
        let fade = edge_fade(gx) * alpha;
        for gy in top..bottom {
            let d = gy - top;
            let mut color = if d == 0 {
                SEA_FOAM
            } else if d == 1 {
                SEA_LIGHT
            } else if gy < bottom - 2 {
                SEA
            } else {
                SEA_DEEP
            };
            if d >= 2 && hash2(gx + wx_cells, gy + (tick / 25) as i32) % 41 == 0 {
                color = SEA_LIGHT; // lấp lánh
            }
            let a = if d == 0 { 0.95 } else { 0.8 };
            cv.cell_a(gx, gy, color, a * fade);
        }
    }
}

/// Bãi cát dưới chân (lấn xuống cả phần taskbar một chút).
pub fn sand(cv: &mut Canvas, wx_cells: i32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    for gx in 1..GW - 1 {
        let fade = edge_fade(gx) * alpha;
        let top = if (6..GW - 6).contains(&gx) {
            FLOOR_ROW - 1
        } else {
            FLOOR_ROW
        };
        for gy in top..FLOOR_ROW + 3 {
            let dark = hash2(gx + wx_cells, gy) % 7 == 0;
            cv.cell_a(gx, gy, if dark { SAND_DARK } else { SAND }, fade);
        }
    }
}

/// Ô che nắng sọc đỏ trắng, cắm cát bên trái con vật.
pub fn umbrella(cv: &mut Canvas, alpha: f32) {
    let (cx, half, top, rows): (i32, i32, i32, i32) = (11, 10, 6, 5);
    for gy in top + rows..FLOOR_ROW + 1 {
        cv.cell_a(cx, gy, WOOD, alpha);
    }
    cv.cell_a(cx, top - 1, WOOD, alpha);
    for r in 0..rows {
        for dx in -half..=half {
            let fx = dx as f32 / (half as f32 + 0.5);
            let fy = (rows as f32 - r as f32 - 0.5) / rows as f32;
            if fx * fx + fy * fy > 1.0 {
                continue;
            }
            let mut c = if (dx.abs() / 3) % 2 == 0 { RED } else { WHITE };
            if r == rows - 1 {
                c = darken(c);
            }
            cv.cell_a(cx + dx, top + r, c, alpha);
        }
    }
}

/// Ghế bãi biển nhìn chính diện, nằm sau lưng con vật.
pub fn chair(cv: &mut Canvas, alpha: f32) {
    let (l, r, top) = (BODY_X - 2, BODY_X + BODY_W + 1, BODY_Y - 4);
    for gx in l..=r {
        cv.cell_a(gx, top, WOOD, alpha);
    }
    for gy in top + 1..FLOOR_ROW + 1 {
        cv.cell_a(l, gy, WOOD, alpha);
        cv.cell_a(r, gy, WOOD, alpha);
    }
    for gy in top + 1..FLOOR_ROW - 2 {
        for gx in l + 1..r {
            let c = if ((gx - l - 1) / 2) % 2 == 0 {
                CAP
            } else {
                WHITE
            };
            cv.cell_a(gx, gy, c, alpha);
        }
    }
    // Tay vịn + mặt ghế.
    for gx in l - 2..=r + 2 {
        cv.cell_a(gx, FLOOR_ROW - 2, WOOD, alpha);
    }
}

/// Lâu đài cát cạnh ghế, xây dần qua 3 giai đoạn.
pub fn castle(cv: &mut Canvas, stage: i32, alpha: f32) {
    if stage <= 0 || alpha <= 0.0 {
        return;
    }
    let f = FLOOR_ROW;
    let shade = |gx: i32, right: i32| if gx == right { SAND_DARK } else { SAND };
    // Ụ cát.
    for gx in 30..37 {
        cv.cell_a(gx, f - 2, shade(gx, 36), alpha);
    }
    for gx in 29..38 {
        cv.cell_a(gx, f - 1, shade(gx, 37), alpha);
    }
    if stage >= 2 {
        for gy in f - 5..f - 2 {
            for gx in 30..37 {
                cv.cell_a(gx, gy, shade(gx, 36), alpha);
            }
        }
        for gx in [30, 32, 34, 36] {
            cv.cell_a(gx, f - 6, shade(gx, 36), alpha);
        }
        cv.cell_a(33, f - 3, BROWN, alpha);
        cv.cell_a(33, f - 4, BROWN, alpha);
    }
    if stage >= 3 {
        for gy in f - 9..f - 5 {
            for gx in 32..35 {
                cv.cell_a(gx, gy, shade(gx, 34), alpha);
            }
        }
        cv.cell_a(32, f - 10, SAND, alpha);
        cv.cell_a(34, f - 10, SAND_DARK, alpha);
        for gy in f - 13..f - 9 {
            cv.cell_a(33, gy, WOOD, alpha);
        }
        cv.cell_a(34, f - 13, PINK, alpha);
        cv.cell_a(35, f - 13, PINK, alpha);
        cv.cell_a(34, f - 12, PINK, alpha);
    }
}

/// Kính râm che hai mắt (thân chính diện, `dy` = 1 khi đang bẹp/ngồi).
pub fn sunglasses(cv: &mut Canvas, dy: i32) {
    for c in [3, 4, 5, 8, 9, 10] {
        cv.bcell(c, 2 + dy, EYE, false);
        cv.bcell(c, 3 + dy, EYE, false);
    }
    cv.bcell(6, 2 + dy, EYE, false);
    cv.bcell(7, 2 + dy, EYE, false);
    cv.bcell(4, 2 + dy, GRAY_DARK, false); // ánh phản chiếu
    cv.bcell(9, 2 + dy, GRAY_DARK, false);
}

/// Trái dừa có ống hút; `sip` = đưa lên miệng.
pub fn coconut(cv: &mut Canvas, sip: bool) {
    let r0 = if sip { 2 } else { 5 };
    for (c, r) in [(14, r0), (15, r0), (14, r0 + 1), (15, r0 + 1)] {
        cv.bcell(c, r, BROWN, false);
    }
    cv.bcell(14, r0, CREAM, false);
    cv.bcell(14, r0 - 1, PINK, false);
    cv.bcell(13, r0 - 2, PINK, false);
}

/// Tay quạt nước khi bơi (nhìn nghiêng).
pub fn swim_arm(cv: &mut Canvas, flip: bool, stroke: i32) {
    let body = cv.body;
    let cells: [(i32, i32); 2] = match stroke % 3 {
        0 => [(13, 4), (14, 3)],
        1 => [(13, 5), (14, 5)],
        _ => [(13, 5), (14, 6)],
    };
    for (c, r) in cells {
        cv.bcell(c, r, body, flip);
    }
}

/// Thông số để vẽ một khung hình của chuyến đi biển.
pub struct BeachPose {
    /// 0 lao xuống, 1 bơi, 2 lên bờ, 3 xây lâu đài, 4 ngồi ghế, 5 dọn về.
    pub phase: i32,
    pub wx_cells: i32,
    pub tick: u64,
    pub water: f32,
    pub sand: f32,
    pub castle: i32,
    pub sink: f32,
    /// Mặt sàn thật thấp hơn chân bao nhiêu ô (chỉ khác 0 khi đang lao xuống).
    pub floor_dy: i32,
    pub flip: bool,
    pub blink: bool,
    pub sip: bool,
}

pub fn beach_scene(cv: &mut Canvas, p: &BeachPose) {
    let s = cv.s;
    let t = p.tick;
    match p.phase {
        0 => {
            // Lộn ngược, chắp tay lao đầu xuống biển.
            cv.xf = Xf::Ceiling;
            front(cv, &LEGS_B, false, Eyes::Closed, Mouth::Open);
            arm(cv, false, true);
            arm(cv, true, true);
            cv.xf = Xf::Normal;
            water(cv, p.wx_cells, t, p.water, p.floor_dy);
        }
        1 | 2 => {
            sand(cv, p.wx_cells, p.sand);
            let oy = cv.oy;
            cv.oy += (p.sink * s as f32) as i32;
            let frame = if p.phase == 1 {
                0
            } else {
                ((t / 6) % 4) as usize
            };
            side(cv, frame, p.flip, !p.blink);
            if p.phase == 1 {
                swim_arm(cv, p.flip, (t / 10) as i32);
            }
            cv.oy = oy;
            water(cv, p.wx_cells, t, p.water, 0);
        }
        3 => {
            umbrella(cv, p.sand);
            sand(cv, p.wx_cells, p.sand);
            castle(cv, p.castle, p.sand);
            side(cv, 0, false, !p.blink);
            swim_arm(cv, false, if (t / 12) % 2 == 0 { 0 } else { 2 });
        }
        _ => {
            umbrella(cv, p.sand);
            sand(cv, p.wx_cells, p.sand);
            castle(cv, p.castle, p.sand);
            if p.phase == 4 {
                chair(cv, p.sand);
                front(cv, &LEGS_A, true, Eyes::Open(0), Mouth::None);
                sunglasses(cv, 1);
                coconut(cv, p.sip);
            } else {
                front(
                    cv,
                    &LEGS_A,
                    false,
                    if p.blink { Eyes::Closed } else { Eyes::Open(0) },
                    Mouth::None,
                );
                arm(cv, false, (t / 10) % 2 == 0);
            }
        }
    }
}

/// Biển nhắc giơ trên đầu với một biểu tượng 5x5.
pub fn notice_sign(cv: &mut Canvas, icon: &[&str; 5]) {
    let (bw, bh) = (9, 9);
    let bx = BODY_X + 7 - bw / 2;
    let by = BODY_Y - 12;
    for gy in by..by + bh {
        for gx in bx..bx + bw {
            let edge = gy == by || gy == by + bh - 1 || gx == bx || gx == bx + bw - 1;
            cv.cell(gx, gy, if edge { BROWN } else { CREAM });
        }
    }
    for gy in by + bh..BODY_Y {
        cv.cell(BODY_X + 7, gy, BROWN);
    }
    for (r, row) in icon.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            let color = match ch {
                b'g' => GRAY,
                b'w' => SEA_LIGHT,
                b'R' => RED,
                b'G' => GREEN,
                b'W' => WHITE,
                b'K' => EYE,
                b'Y' => YELLOW,
                b'b' => BROWN,
                _ => continue,
            };
            cv.cell(bx + 2 + c as i32, by + 2 + r as i32, color);
        }
    }
}

/// Tư thế nhắc nhở: giơ biển, vẫy tay, miệng mở.
pub fn notice_scene(cv: &mut Canvas, icon: &[&str; 5], tick: u64, blink: bool) {
    let eyes = if blink { Eyes::Closed } else { Eyes::Open(0) };
    let mouth = if (tick / 15) % 2 == 0 {
        Mouth::Open
    } else {
        Mouth::Line
    };
    let hop = (tick / 20) % 4 == 0;
    if hop {
        cv.oy -= cv.s;
    }
    front(cv, &LEGS_A, false, eyes, mouth);
    arm(cv, true, true);
    arm(cv, false, (tick / 10) % 2 == 0);
    notice_sign(cv, icon);
    if hop {
        cv.oy += cv.s;
    }
}

// ---------- Ô tô ----------

/// Ô tô con có mui (nhìn nghiêng, quay sang phải). Ô thứ i của mỗi hàng nằm ở cột thân i - 9,
/// hàng đầu là hàng thân -2. C = thân xe, D = viền tối, g = kính (mờ, nhìn thấy người ngồi trong),
/// Y = đèn pha, L = đèn hậu, K = lốp.
const CAR: [&str; 12] = [
    "......CCCCCCCCCCCCCCCC......",
    ".....CgggggCgggggggggggC....",
    "....CggggggCggggggggggggC...",
    "...CgggggggCgggggggggggggC..",
    "..CggggggggCggggggggggggggC.",
    "..CggggggggCgggggggggggggggC",
    "CCCCCCCCCCCCCCCCCCCCCCCCCCCY",
    "LCCCCCCCCCCCCCDCCCCCCCCCCCCC",
    "CCDDDDDDCCCCCCCCCCCDDDDDDDCC",
    "CDDDDDDDDCCCCCCCCCDDDDDDDDDC",
    "..KKKKK............KKKKK....",
    "..KKKKK............KKKKK....",
];

/// Đầu con nhỏ ngồi ghế sau (O = màu thân, K = mắt), cột thân -5..-1, hàng 0..3.
const PASSENGER: [&str; 4] = [".OOO.", "OOOOO", "OOOKO", "OOOOO"];

/// Vẽ ô tô quanh thân (vẽ SAU thân để kính phủ lên người lái). `spin` = khung quay bánh.
/// `passenger` = màu (chỉ số COLORS) của con nhỏ ngồi ghế sau, nếu có.
pub fn car(cv: &mut Canvas, flip: bool, spin: u64, color: u32, passenger: Option<usize>) {
    // Con nhỏ ghế sau: vẽ trước để kính phủ lên giống người lái.
    if let Some(pc) = passenger {
        let (_, body, _) = COLORS[pc % COLORS.len()];
        for (r, row) in PASSENGER.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                let col = match ch {
                    b'O' => body,
                    b'K' => EYE,
                    _ => continue,
                };
                cv.bcell(c as i32 - 6, r as i32 + 1, col, flip);
            }
        }
    }
    let dark = darken(darken(color));
    for (r, row) in CAR.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            let (gc, gr) = (c as i32 - 9, r as i32 - 2);
            let col = match ch {
                b'C' => color,
                b'D' => dark,
                b'Y' => YELLOW,
                b'L' => RED,
                b'K' => EYE,
                b'g' => {
                    // Kính trong mờ: trộn lên những gì đã vẽ phía sau.
                    cv.bcell_a(gc, gr, GLASS, 0.35, flip);
                    continue;
                }
                _ => continue,
            };
            cv.bcell(gc, gr, col, flip);
        }
    }
    // Vệt sáng trên kính.
    cv.bcell_a(5, -1, WHITE, 0.6, flip);
    cv.bcell_a(4, 0, WHITE, 0.6, flip);
    // Mâm bánh xe xoay: một chấm xám chạy vòng.
    let spots = [(0, 0), (1, 0), (1, 1), (0, 1)];
    let (dx, dy) = spots[(spin % 4) as usize];
    for wheel in [-6, 11] {
        cv.bcell(wheel + dx, 8 + dy, GRAY, flip);
    }
}

// ---------- Đồ ăn ----------

/// Món ăn cầm trước miệng, bị cắn dần (`left` = số cột còn lại, 0..4).
pub fn food(cv: &mut Canvas, kind: u8, left: i32) {
    const BREAD: [&str; 4] = ["bbbb", "bccb", "bccb", "bbbb"];
    const FISHF: [&str; 4] = ["....", "Fff.", "FFFF", "Fff."];
    const ICE: [&str; 4] = [".PP.", "PPPP", ".SS.", "..S."];
    const RICE: [&str; 4] = ["WWWW", "RRRR", ".RR.", "...."];
    let rows = match kind {
        0 => &BREAD,
        1 => &FISHF,
        2 => &ICE,
        _ => &RICE,
    };
    for (r, row) in rows.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            if c as i32 >= left {
                continue;
            }
            let col = match ch {
                b'b' => BROWN,
                b'c' => STRAW,
                b'F' => FISH,
                b'f' => darken(FISH),
                b'P' => PINK,
                b'S' => STRAW,
                b'W' => WHITE,
                b'R' => RED,
                _ => continue,
            };
            cv.bcell(5 + c as i32, 5 + r as i32, col, false);
        }
    }
}

// ---------- Thời tiết ----------

/// Ô nhỏ che trên đầu khi trời mưa.
pub fn small_umbrella(cv: &mut Canvas, flip: bool) {
    let half: i32 = 9;
    for r in 0..4 {
        for dx in -half..=half {
            let fx = dx as f32 / (half as f32 + 0.5);
            let fy = (4.0 - r as f32 - 0.5) / 4.0;
            if fx * fx + fy * fy > 1.0 {
                continue;
            }
            let mut c = if (dx.abs() / 3) % 2 == 0 { CAP } else { WHITE };
            if r == 3 {
                c = darken(c);
            }
            cv.bcell(7 + dx, -8 + r, c, flip);
        }
    }
    cv.bcell(7, -9, BROWN, flip);
    for r in -4..0 {
        cv.bcell(7, r, BROWN, flip);
    }
}

/// Mũ len + khăn quàng khi có tuyết.
pub fn beanie(cv: &mut Canvas, flip: bool, dy: i32) {
    const HAT: [&str; 4] = [
        "......W.......",
        ".....RRR......",
        "....RRRRR.....",
        "...WWWWWWW....",
    ];
    for (r, row) in HAT.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            let col = match ch {
                b'R' => RED,
                b'W' => WHITE,
                _ => continue,
            };
            cv.bcell(c as i32, r as i32 - 3 + dy, col, flip);
        }
    }
    for c in 2..12 {
        cv.bcell(c, 6 + dy, RED, flip);
    }
    cv.bcell(3, 7 + dy, RED, flip);
    cv.bcell(3, 8 + dy, darken(RED), flip);
}

/// Người tuyết cạnh con vật, nặn dần qua 3 giai đoạn.
pub fn snowman(cv: &mut Canvas, stage: i32) {
    let f = FLOOR_ROW;
    let ball = |cv: &mut Canvas, cx: f32, cy: f32, r: f32| {
        for gy in (cy - r) as i32..=(cy + r) as i32 {
            for gx in (cx - r) as i32..=(cx + r) as i32 {
                let (dx, dy) = (gx as f32 + 0.5 - cx, gy as f32 + 0.5 - cy);
                if dx * dx + dy * dy <= r * r {
                    let c = if dx > r * 0.4 { ZCOL } else { SNOW };
                    cv.cell(gx, gy, c);
                }
            }
        }
    };
    if stage >= 1 {
        ball(cv, 33.0, f as f32 - 3.0, 3.2);
    }
    if stage >= 2 {
        ball(cv, 33.0, f as f32 - 8.0, 2.4);
        cv.cell(33, f - 8, EYE);
        cv.cell(33, f - 7, EYE);
        for (x, y) in [(30, f - 9), (29, f - 10), (36, f - 9), (37, f - 10)] {
            cv.cell(x, y, BROWN);
        }
    }
    if stage >= 3 {
        ball(cv, 33.0, f as f32 - 12.0, 1.8);
        cv.cell(32, f - 13, EYE);
        cv.cell(34, f - 13, EYE);
        cv.cell(33, f - 12, CARROT);
        cv.cell(34, f - 12, CARROT);
        for x in 31..36 {
            cv.cell(x, f - 14, EYE);
        }
        for x in 32..35 {
            cv.cell(x, f - 15, EYE);
        }
    }
}

/// Mây đen phía trên đầu khi mưa.
pub fn rain_cloud(cv: &mut Canvas, tick: u64) {
    const CL: [&str; 4] = [
        "....####......",
        "..########.##.",
        ".#############",
        "..##########..",
    ];
    let drift = ((tick / 40) % 3) as i32 - 1;
    for (r, row) in CL.iter().enumerate() {
        for (c, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                let col = if r == 3 {
                    darken(CLOUD_DARK)
                } else {
                    CLOUD_DARK
                };
                cv.cell(BODY_X + c as i32 + drift, 1 + r as i32, col);
            }
        }
    }
}
