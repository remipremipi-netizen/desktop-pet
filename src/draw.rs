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

fn palette(ch: u8) -> Option<u32> {
    Some(match ch {
        b'O' => ORANGE,
        b'D' => ORANGE_DARK,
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
                if let Some(color) = palette(ch) {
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

/// Giơ tay (phải, hoặc trái nếu `left`).
pub fn arm(cv: &mut Canvas, left: bool, up: bool) {
    for (c, r) in [(12, 4), (13, 4), (12, 5), (13, 5)] {
        cv.bcell(c, r, 0, left);
    }
    cv.bcell(12, 4, ORANGE, left);
    cv.bcell(12, 5, ORANGE, left);
    let cells: [(i32, i32); 3] = if up {
        [(13, 3), (14, 2), (14, 1)]
    } else {
        [(13, 3), (14, 2), (15, 2)]
    };
    for (c, r) in cells {
        cv.bcell(c, r, ORANGE, left);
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
    cv.line((px(cw - 1), bottom), ((BODY_X + 13) * s + s / 2, arm_y), ROPE, t);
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
    let widths: Vec<i32> = text.chars().map(|ch| if ch == ':' { 1 } else { 3 }).collect();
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
