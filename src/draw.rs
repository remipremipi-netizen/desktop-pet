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
pub const GRAY: u32 = 0xFF8C_8C96;
pub const YELLOW: u32 = 0xFFFF_D34D;
pub const BROWN: u32 = 0xFF8B_5A2B;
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
pub const SEA_LIGHT: u32 = 0xFF5E_C8F0;
pub const GREEN: u32 = 0xFF4C_B04A;

// ---------- Bộ lông mèo ----------

/// Kiểu hoa văn của bộ lông.
#[derive(Clone, Copy, PartialEq)]
pub enum Pattern {
    /// Một màu.
    Solid,
    /// Mướp: có sọc vằn đậm.
    Tabby,
    /// Tam thể: nền trắng, mảng cam và mảng đen.
    Calico,
    /// Xiêm: thân kem, tai/mặt/chân/đuôi sẫm màu.
    Point,
    /// Bò sữa: đen, mõm/ngực/chân trắng.
    Tuxedo,
}

/// Một kiểu lông mèo ngoài đời.
pub struct Coat {
    pub name: &'static str,
    /// Màu lông chính.
    pub base: u32,
    /// Sọc (mướp) / màu điểm (Xiêm).
    pub mark: u32,
    /// Mõm, ngực.
    pub light: u32,
    pub pattern: Pattern,
    /// Màu mắt.
    pub eye: u32,
}

const EYE_GOLD: u32 = 0xFFE8_C83A;
const EYE_BLUE: u32 = 0xFF4A_9BE8;
const CALICO_ORANGE: u32 = 0xFFE8_8A3C;
const CALICO_BLACK: u32 = 0xFF34_2E2C;
pub const OUTLINE: u32 = 0xFF16_1214;
pub const EAR_PINK: u32 = 0xFFF2_A0B0;
pub const NOSE: u32 = 0xFFE8_7088;

pub const COATS: [Coat; 10] = [
    Coat {
        name: "Mèo cam",
        base: 0xFFE8_8A32,
        mark: 0xFF9A_4E16,
        light: 0xFFFA_FAFA,
        pattern: Pattern::Tabby,
        eye: EYE,
    },
    Coat {
        name: "Mèo mướp",
        base: 0xFFA8_9472,
        mark: 0xFF4E_4232,
        light: 0xFFEA_E0CC,
        pattern: Pattern::Tabby,
        eye: EYE,
    },
    Coat {
        name: "Mèo xám tro",
        base: 0xFF8E_9AAC,
        mark: 0xFF70_7C8E,
        light: 0xFFB6_C0CE,
        pattern: Pattern::Solid,
        eye: EYE,
    },
    Coat {
        name: "Mèo mun (đen)",
        base: 0xFF2E_2C34,
        mark: 0xFF1E_1C22,
        light: 0xFF46_4450,
        pattern: Pattern::Solid,
        eye: EYE_GOLD,
    },
    Coat {
        name: "Mèo trắng",
        base: 0xFFF8_F5EF,
        mark: 0xFFDC_D6CC,
        light: 0xFFFF_FFFF,
        pattern: Pattern::Solid,
        eye: EYE,
    },
    Coat {
        name: "Mèo tam thể",
        base: 0xFFFA_F6EE,
        mark: CALICO_ORANGE,
        light: 0xFFFF_FFFF,
        pattern: Pattern::Calico,
        eye: EYE,
    },
    Coat {
        name: "Mèo Xiêm",
        base: 0xFFF2_E4CA,
        mark: 0xFF5C_4232,
        light: 0xFFF8_EEDC,
        pattern: Pattern::Point,
        eye: EYE_BLUE,
    },
    Coat {
        name: "Mèo bò sữa",
        base: 0xFF2A_2A30,
        mark: 0xFF1C_1C20,
        light: 0xFFF8_F8F8,
        pattern: Pattern::Tuxedo,
        eye: EYE_GOLD,
    },
    Coat {
        name: "Mèo vàng kem",
        base: 0xFFF4_D8A4,
        mark: 0xFFDA_B274,
        light: 0xFFFF_F4E0,
        pattern: Pattern::Tabby,
        eye: EYE,
    },
    Coat {
        name: "Mèo xám vằn",
        base: 0xFFB8_BCC6,
        mark: 0xFF56_5A66,
        light: 0xFFEC_EEF2,
        pattern: Pattern::Tabby,
        eye: EYE,
    },
];

/// Lông tối (mắt nhắm / râu phải vẽ màu sáng cho dễ nhìn).
pub fn coat_is_dark(coat: &Coat) -> bool {
    let c = coat.base;
    let l = ((c >> 16) & 0xFF) * 3 + ((c >> 8) & 0xFF) * 6 + (c & 0xFF);
    l < 900
}

/// Góc nhìn của sprite (để đặt sọc / mảng màu cho đúng chỗ).
#[derive(Clone, Copy, PartialEq)]
pub enum View {
    Front,
    Side,
    Curl,
}

/// Màu của một ô lông. `part`: A tai, E trong tai, O lông, D bóng dưới bụng,
/// M mõm/ngực, N mũi, P bàn chân, T đuôi (`c` = thứ tự ô dọc đuôi).
pub fn fur(coat: &Coat, part: u8, c: i32, r: i32, view: View) -> Option<u32> {
    use Pattern::*;
    let base = coat.base;
    let shade = darken(base);
    Some(match part {
        b'E' => EAR_PINK,
        b'N' => NOSE,
        b'K' => coat.eye,
        b'D' => match coat.pattern {
            Calico => 0xFFE4_DED4,
            Point => darken(base),
            _ => shade,
        },
        b'M' => match coat.pattern {
            Point if r <= 4 && view == View::Front || r <= 5 && view != View::Front => blend_px(coat.light, coat.mark, 0.6),
            Point => coat.light,
            Calico | Tuxedo => coat.light,
            _ => coat.light,
        },
        b'P' => match coat.pattern {
            Point => coat.mark,
            _ => coat.light,
        },
        b'T' if c >= 5 && coat.pattern != Pattern::Point => coat.light,
        b'T' => match coat.pattern {
            Tabby => {
                if c % 2 == 1 {
                    coat.mark
                } else {
                    base
                }
            }
            Point => coat.mark,
            Calico => {
                if c < 3 {
                    CALICO_BLACK
                } else {
                    CALICO_ORANGE
                }
            }
            _ => base,
        },
        b'A' => match coat.pattern {
            Point => coat.mark,
            Calico => {
                if view == View::Side || c < 7 {
                    CALICO_ORANGE
                } else {
                    CALICO_BLACK
                }
            }
            _ => base,
        },
        // Lông sau gáy (nhìn từ phía sau): không có mặt nạ / yếm trắng.
        b'B' => match coat.pattern {
            Tabby if stripe(c, r, view) => coat.mark,
            Calico => calico(c, r, view),
            Tuxedo => base,
            _ => base,
        },
        b'O' => match coat.pattern {
            Tabby if stripe(c, r, view) => coat.mark,
            Calico => calico(c, r, view),
            Point if point_face(c, r, view) => blend_px(base, coat.mark, 0.55),
            Tuxedo if tux_white(c, r, view) => coat.light,
            _ => base,
        },
        _ => return None,
    })
}

fn blend_px(a: u32, b: u32, t: f32) -> u32 {
    let ch = |sh: u32| {
        let x = ((a >> sh) & 0xFF) as f32;
        let y = ((b >> sh) & 0xFF) as f32;
        ((x + (y - x) * t) as u32) & 0xFF
    };
    0xFF00_0000 | (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

fn stripe(c: i32, r: i32, view: View) -> bool {
    match view {
        View::Front => matches!(
            (c, r),
            (5, -1) | (8, -1) | (5, 0) | (8, 0) | (6, 1) | (7, 1) | (1, 2) | (12, 2) | (1, 3) | (12, 3)
                | (3, 5) | (10, 5) | (2, 7) | (11, 7) | (1, 8) | (12, 8) | (2, 9) | (11, 9) | (3, 4) | (10, 4)
        ),
        View::Side => {
            ((3..=5).contains(&r) && matches!(c, 2 | 4 | 6) && !(r == 5 && c == 6))
                || matches!((c, r), (9, 0) | (10, 0) | (8, 1) | (1, 5))
        }
        View::Curl => ((5..=7).contains(&r) && (c == 3 || c == 6)) || matches!((c, r), (9, 4) | (10, 4)),
    }
}

fn calico(c: i32, r: i32, view: View) -> u32 {
    let white = 0xFFFA_F6EE;
    match view {
        View::Front => {
            if r <= 0 && c <= 5 {
                CALICO_ORANGE
            } else if r <= 1 && c >= 9 {
                CALICO_BLACK
            } else if r >= 7 && c >= 10 {
                CALICO_ORANGE
            } else {
                white
            }
        }
        View::Side => {
            if r <= 2 && c >= 8 {
                CALICO_ORANGE
            } else if (2..=5).contains(&c) && r <= 6 {
                CALICO_BLACK
            } else if (6..=8).contains(&c) && (4..=5).contains(&r) {
                CALICO_ORANGE
            } else {
                white
            }
        }
        View::Curl => {
            if c <= 4 {
                CALICO_BLACK
            } else if c >= 7 && r <= 5 {
                CALICO_ORANGE
            } else {
                white
            }
        }
    }
}

fn point_face(c: i32, r: i32, view: View) -> bool {
    match view {
        View::Front => (r == 2 && (5..=8).contains(&c)) || (r == 3 && (4..=9).contains(&c)),
        View::Side => c >= 11 && (0..=3).contains(&r),
        View::Curl => (8..=11).contains(&c) && r >= 6,
    }
}

fn tux_white(c: i32, r: i32, view: View) -> bool {
    match view {
        View::Front => r >= 3 && (4..=9).contains(&c),
        View::Side => (c >= 10 && r >= 5) || (c >= 11 && r >= 3),
        View::Curl => c >= 8 && r >= 7,
    }
}

// ---------- Sprite mèo ----------
// A tai, E trong tai, O lông, D bóng bụng, M mõm/ngực, N mũi, P bàn chân, T đuôi.

/// Mèo ngồi thẳng nhìn chính diện: hàng -4..7 (tai nhọn cao, đầu to), hàng 8..9 là hông + chân.
pub const BODY: [&str; 12] = [
    ".A..........A.",
    ".AA........AA.",
    ".AEA......AEA.",
    ".AEEOOOOOOEEA.",
    ".OOOOOOOOOOOO.",
    ".OOOOOOOOOOOO.",
    ".OOOOOOOOOOOO.",
    ".OOOOMMMMOOOO.",
    "..OOMMMMMMOO..",
    "...OOOMMOOO...",
    "...OOMMMMOO...",
    "..OOOMMMMOOO..",
];
/// Hàng đầu tiên của `BODY`.
pub const BODY_TOP: i32 = -4;
/// Ngồi: hông hai bên, hai chân trước trắng ở giữa.
pub const LEGS_A: [&str; 2] = [".OOOPMMMMPOOO.", ".OOPPMMMMPPOO."];
/// Bị nhấc / đang rơi: chân buông thõng.
pub const LEGS_B: [&str; 2] = ["..OOOMMMMOOO..", "..PP......PP.."];
/// Nằm khoanh (bánh mì): chân giấu dưới bụng.
pub const LEGS_LOAF: [&str; 2] = [".OOOOMMMMOOOO.", ".ODDPPDDPPDDO."];

/// Nhìn nghiêng, quay sang phải.
pub const SIDE: [&str; 10] = [
    "........A...A..",
    "........AA.AEA.",
    "........OOOOOO.",
    ".......OOOOOOOO",
    ".......OOOOOOON",
    "..OOOOOOOOOOMMM",
    ".OOOOOOOOOOMMM.",
    ".OOOOOOOOOOOM..",
    ".OOOOOOOOOOO...",
    "..DDDDDDDDDD...",
];
/// Hàng đầu tiên của `SIDE` (tai).
pub const SIDE_TOP: i32 = -2;
/// Cột trái của mắt (2 ô) khi nhìn nghiêng.
pub const SIDE_EYE_COL: i32 = 11;

/// Một chu kỳ bước 8 nhịp: (lệch bàn chân, nhấc chân?) theo nhịp.
const GAIT: [(i32, bool); 8] = [
    (1, false),
    (1, false),
    (0, false),
    (0, false),
    (-1, false),
    (-1, true),
    (0, true),
    (1, true),
];
/// Bốn chân nhìn nghiêng: (cột gốc, lệch pha, chân phía xa?).
const SIDE_LEG_DEF: [(i32, usize, bool); 4] = [(4, 4, true), (10, 6, true), (2, 0, false), (8, 2, false)];

/// Chân nhìn nghiêng. `frame` 0 = đứng yên; 1..=8 = nhịp bước. Trả về ô chân gần (để kẻ vạch tách).
fn side_legs(cv: &mut Canvas, frame: usize, flip: bool, r0: i32, short: bool) -> Vec<(i32, i32)> {
    let mut near = Vec::new();
    let mut far = Vec::new();
    for &(base, ph, is_far) in &SIDE_LEG_DEF {
        let (dx, lift) = if frame == 0 { (0, false) } else { GAIT[(frame - 1 + ph) % 8] };
        let fur = if is_far { b'D' } else { b'O' };
        let mut cells: Vec<(i32, i32, u8)> = Vec::new();
        if short {
            // Cúi rạp: chân gập, chỉ còn bàn chân.
            cells.push((base + dx.max(0), r0, b'P'));
        } else if lift {
            // Chân nhấc: co lên sát bụng, bàn chân hơi đưa về trước.
            cells.push((base + dx.max(0), r0, b'P'));
        } else {
            cells.push((base, r0, fur));
            cells.push((base + dx, r0 + 1, b'P'));
            if dx != 0 {
                // Chân xiên: thêm ô nối cho liền mạch.
                cells.push((base + dx, r0, fur));
            }
        }
        for (c, r, ch) in cells {
            let col = if ch == b'P' && is_far {
                let p = cv.fur(b'P', c, r, View::Side).unwrap_or(cv.body);
                blend_px(p, 0xFF20_1820, 0.3)
            } else {
                cv.fur(ch, c, r, View::Side).unwrap_or(cv.body)
            };
            cv.cat_cell(c, r, col, flip);
            if is_far { far.push((c, r)) } else { near.push((c, r)) }
        }
    }
    // Chỉ giữ cặp ô gần-xa kề nhau để vẽ vạch tách.
    near.retain(|n| far.iter().any(|f| f.1 == n.1 && (f.0 - n.0).abs() == 1));
    let _ = far;
    near
}

/// Nằm cuộn tròn ngủ (hàng 3..9), đầu bên phải, đuôi vòng trước bụng.
pub const CURL: [&str; 7] = [
    ".......AA..AA.",
    ".......AEOOEA.",
    "...OOOOOOOOOOO",
    "..OOOOOOOOOOOO",
    ".OOOOOOOMNNMOO",
    ".OOOOOOOOMMOOO",
    "..DDDDDDDDDDD.",
];
const CURL_TAIL: [(i32, i32); 12] = [
    (1, 8),
    (1, 9),
    (2, 9),
    (3, 9),
    (4, 9),
    (5, 9),
    (6, 9),
    (7, 9),
    (8, 9),
    (9, 9),
    (10, 9),
    (11, 9),
];

// Mũ ngủ, hàng -3..0 (đè lên đỉnh đầu, giữa hai tai).

pub const Z_SHAPE: [&str; 4] = ["ZZZZ", "..Z.", ".Z..", "ZZZZ"];
pub const HEART_SHAPE: [&str; 4] = [".H.H.", "HHHHH", ".HHH.", "..H.."];
pub const NOTE_SHAPE: [&str; 4] = ["..##", "..#.", "###.", "###."];
pub const SWEAT_SHAPE: [&str; 3] = [".#.", "###", ".#."];
pub const FISH_SHAPE: [&str; 3] = [".###.#", "######", ".###.#"];
pub const CLOUD_SHAPE: [&str; 3] = [".##.", "####", ".##."];

/// Biểu tượng trên biển nhắc (5x5). g = kính, w = nước, R = đỏ, G = lá.
pub const ICON_GLASS: [&str; 5] = ["g...g", "g...g", "gwwwg", "gwwwg", ".ggg."];
pub const ICON_TOMATO: [&str; 5] = ["..G..", ".GRG.", "RRRRR", "RRRRR", ".RRR."];
pub const ICON_BOWL: [&str; 5] = [".W.W.", "WWWWW", "RRRRR", ".RRR.", "..R.."];
pub const ICON_CLOCK: [&str; 5] = [".KKK.", "KWKWK", "KWKKK", "KWWWK", ".KKK."];
pub const ICON_BATTERY: [&str; 5] = ["..K..", ".KKK.", ".K.K.", ".KRK.", ".KKK."];
pub const ICON_LIXI: [&str; 5] = ["RRRRR", "RRYRR", "RYYYR", "RRYRR", "RRRRR"];

/// Màu ô tô (thân, theo chỉ số).
pub const SNOW: u32 = 0xFFFA_FAFF;
pub const RAIN: u32 = 0xFF8F_C8F5;
pub const CLOUD_DARK: u32 = 0xFF7A_808C;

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
    /// Chỉ số bộ lông trong `COATS`.
    pub coat: usize,
    /// Lông tối màu (vẽ nét mắt/râu màu sáng).
    pub dark: bool,
    pub eye: u32,
    /// Khung hình hiện tại (để vẽ đuôi phe phẩy).
    pub tick: u64,
    /// Hàng thân của đỉnh đầu (giữa hai tai) của tư thế đang vẽ, để đặt mũ / ô / biển.
    pub head_top: i32,
    /// Tư thế đầu vừa vẽ: (nhìn nghiêng?, lật?, lệch hàng) để đội mũ đúng chỗ.
    pub head: (bool, bool, i32),
    /// Tư thế vừa vẽ có đầu nhìn thẳng/nghiêng chuẩn (để đeo phụ kiện).
    pub has_head: bool,
    /// Các ô lông mèo đã vẽ (toạ độ pixel góc trên-trái -> màu), để kẻ viền.
    pub cat: std::collections::HashMap<(i32, i32), u32>,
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
            coat: 0,
            dark: false,
            eye: EYE,
            tick: 0,
            head_top: 0,
            head: (false, false, 0),
            has_head: false,
            cat: std::collections::HashMap::new(),
        }
    }

    /// Đặt bộ lông theo chỉ số trong `COATS`.
    pub fn set_color(&mut self, idx: usize) {
        let coat = &COATS[idx % COATS.len()];
        self.coat = idx % COATS.len();
        self.body = coat.base;
        self.body_dark = darken(coat.base);
        self.dark = coat_is_dark(coat);
        self.eye = coat.eye;
    }

    /// Màu ô lông `part` (xem `fur`).
    pub fn fur(&self, part: u8, c: i32, r: i32, view: View) -> Option<u32> {
        fur(&COATS[self.coat], part, c, r, view)
    }

    /// Vẽ sprite mèo: mỗi ký tự là một phần lông, tô theo bộ lông hiện tại.
    pub fn cat_sprite(&mut self, rows: &[&str], r0: i32, flip: bool, view: View) {
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                let (c, r) = (c as i32, r0 + r as i32);
                if let Some(color) = self.fur(ch, c, r, view) {
                    self.cat_cell(c, r, color, flip);
                }
            }
        }
    }

    /// Một ô lông mèo (được ghi lại để kẻ viền).
    pub fn cat_cell(&mut self, c: i32, r: i32, color: u32, flip: bool) {
        let (x, y) = self.map(c, r, flip);
        let s = self.s;
        self.block(x, y, s, color);
        self.cat.insert((x, y), color);
    }

    /// Kẻ viền đen đậm bên ngoài hình con mèo (chỗ ô lông giáp nền trống), kiểu pixel art.
    pub fn outline(&mut self) {
        let s = self.s;
        let t = (s * 3 / 4).max(1);
        let cells: Vec<(i32, i32)> = self.cat.keys().copied().collect();
        for (x, y) in cells {
            if !self.cat.contains_key(&(x - s, y)) {
                self.rect(x - t, y, t, s, OUTLINE);
            }
            if !self.cat.contains_key(&(x + s, y)) {
                self.rect(x + s, y, t, s, OUTLINE);
            }
            if !self.cat.contains_key(&(x, y - s)) {
                self.rect(x, y - t, s, t, OUTLINE);
            }
            if !self.cat.contains_key(&(x, y + s)) {
                self.rect(x, y + s, s, t, OUTLINE);
            }
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        for dy in 0..h {
            for dx in 0..w {
                self.px(x + dx, y + dy, c);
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


    pub fn bcell(&mut self, c: i32, r: i32, color: u32, flip: bool) {
        let (x, y) = self.map(c, r, flip);
        let s = self.s;
        self.block(x, y, s, color);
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

// ---------- Thân mèo ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Eyes {
    Open(i32), // lệch -1/0/+1 theo hướng nhìn
    Closed,
    Cross,
    Down,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Mouth {
    /// Miệng "ω" nhỏ.
    None,
    /// Miệng thẳng (buồn / mệt).
    Line,
    /// Há miệng (kêu meo / nhai).
    Open,
}

/// Đuôi ngồi: cong ra bên phải, ngọn đuôi phe phẩy theo `tick`.
pub fn tail_sit(cv: &mut Canvas, tick: u64, flip: bool) {
    let sway = ((tick / 18) % 4) as i32;
    let tip = [(14, 5), (15, 5), (14, 5), (13, 5)][sway as usize];
    let cells = [(11, 9), (12, 9), (13, 9), (14, 8), (14, 7), (14, 6), tip];
    for (i, (c, r)) in cells.iter().enumerate() {
        if let Some(col) = cv.fur(b'T', i as i32, 0, View::Front) {
            cv.cat_cell(*c, *r, col, flip);
        }
    }
}

/// Đuôi khi đi (nhìn nghiêng): dựng lên phía sau, ngọn hơi cong.
pub fn tail_side(cv: &mut Canvas, tick: u64, flip: bool, low: bool) {
    // Đuôi đung đưa êm theo 4 tư thế qua lại (0 1 2 3 2 1 ...).
    const POSES: [[(i32, i32); 6]; 4] = [
        [(0, 4), (-1, 3), (-1, 2), (-1, 1), (-1, 0), (0, -1)],
        [(0, 4), (-1, 3), (-2, 2), (-2, 1), (-2, 0), (-1, -1)],
        [(0, 4), (-1, 4), (-2, 3), (-3, 2), (-3, 1), (-3, 0)],
        [(0, 4), (-1, 4), (-2, 4), (-3, 3), (-4, 2), (-4, 1)],
    ];
    let cells: [(i32, i32); 6] = if low {
        let sway = (tick / 10) % 4;
        [(0, 4), (-1, 4), (-2, 4), (-3, 4), (-4, if sway == 1 { 3 } else { 4 }), (-5, if sway == 1 { 2 } else if sway == 3 { 4 } else { 3 })]
    } else {
        let k = ((tick / 12) % 6) as usize;
        POSES[[0, 1, 2, 3, 2, 1][k]]
    };
    for (i, (c, r)) in cells.iter().enumerate() {
        if let Some(col) = cv.fur(b'T', i as i32, 0, View::Side) {
            cv.cat_cell(*c, *r, col, flip);
        }
    }
}

/// Mắt to tròn 2x2 ô, có đồng tử và hai đốm sáng (`dx` = lệch theo hướng nhìn, tính bằng pixel).
fn big_eye(cv: &mut Canvas, c: i32, r: i32, dx: i32) {
    big_eye_f(cv, c, r, dx, false);
}


fn big_eye_f(cv: &mut Canvas, c: i32, r: i32, dx: i32, flip: bool) {
    // dx > 0: con ngươi bên phải; dx < 0: bên trái (theo hướng màn hình).
    let s = cv.s;
    let (x, y) = if flip {
        cv.map(c + 1, r, true)
    } else {
        cv.map(c, r, false)
    };
    cv.rect(x, y, 2 * s, 2 * s, WHITE);
    let px = if dx > 0 { x + s } else { x };
    let eye = cv.eye;
    cv.rect(px, y, s, 2 * s, eye);
    if eye != EYE {
        // Mắt màu (vàng, xanh): khe con ngươi đen.
        let t = (s / 3).max(1);
        cv.rect(px + (s - t) / 2, y + s / 4, t, 2 * s - s / 2, EYE);
    }
    // Đốm sáng.
    let d = (s / 3).max(1);
    cv.block(px + s / 4, y + s / 4, d, WHITE);
}

/// Mắt nhắm cười "^": nét mảnh hình chữ V ngược.
fn happy_eye(cv: &mut Canvas, c: i32, r: i32, col: u32) {
    let s = cv.s;
    let t = (s / 3).max(1);
    let (x, y) = cv.map(c, r, false);
    cv.line((x, y + s * 3 / 2), (x + s - t / 2, y + s / 2 + t), col, t);
    cv.line((x + s - t / 2, y + s / 2 + t), (x + 2 * s - t, y + s * 3 / 2), col, t);
}

/// Râu mèo hai bên má (nét mảnh).
fn whiskers(cv: &mut Canvas, dy: i32) {
    let s = cv.s;
    let t = (s / 4).max(1);
    let col = if cv.dark { 0xFFC8_C8CC } else { 0xFF7A_7070 };
    let (lx, ly) = cv.map(0, 5 + dy, false);
    let (rx, ry) = cv.map(13, 5 + dy, false);
    let rx = rx + s;
    for (dy0, dy1) in [(s / 3, -s / 3), (s * 2 / 3, s * 2 / 3)] {
        cv.line((lx + s / 2, ly + dy0), (lx - s * 3 / 2, ly + dy1), col, t);
        cv.line((rx - s / 2, ry + dy0), (rx + s * 3 / 2 - t, ry + dy1), col, t);
    }
}

/// Mèo ngồi nhìn chính diện. `squash` = bẹp xuống 1 ô (vừa tiếp đất).
pub fn front(cv: &mut Canvas, legs: &[&str], squash: bool, eyes: Eyes, mouth: Mouth) {
    let dy = squash as i32;
    cv.head_top = -1;
    cv.head = (false, false, dy);
    cv.has_head = true;
    cv.cat_sprite(&BODY, BODY_TOP + dy, false, View::Front);
    if squash {
        cv.cat_sprite(&legs[1..], 9, false, View::Front);
    } else {
        cv.cat_sprite(legs, 8, false, View::Front);
    }
    cv.outline();
    let last = legs[legs.len() - 1];
    let paws: Vec<i32> = last
        .bytes()
        .enumerate()
        .filter(|(_, b)| *b == b'P')
        .map(|(i, _)| i as i32)
        .collect();
    toe_beans(cv, 9, &paws, false);
    // Nét đen tách hai chân trước khỏi hông (như tranh pixel ngồi thẳng).
    if legs[1].as_bytes()[3] == b'P' {
        let s = cv.s;
        let t = (s / 3).max(1);
        let rows = if squash { 9..10 } else { 7..10 };
        for r in rows {
            let (lx, y) = cv.map(3, r, false);
            let (rx, _) = cv.map(11, r, false);
            cv.rect(lx - t / 2, y, t, s, OUTLINE);
            cv.rect(rx - t / 2, y, t, s, OUTLINE);
        }
    }
    face(cv, dy - 2, eyes, mouth);
}

/// Mắt, miệng, râu, má hồng của mặt nhìn thẳng (hàng đầu ở `dy`).
pub fn face(cv: &mut Canvas, dy: i32, eyes: Eyes, mouth: Mouth) {
    let s = cv.s;
    let line = if cv.dark { 0xFFC8_C0C8 } else { 0xFF3A_2830 };
    for base in [3, 9] {
        let inner = if base == 3 { 1 } else { -1 };
        match eyes {
            Eyes::Open(look) => big_eye(cv, base, 3 + dy, if look != 0 { look } else { inner }),
            Eyes::Down => {
                let (x, y) = cv.map(base, 4 + dy, false);
                let k = (s / 3).max(1);
                cv.rect(x, y, 2 * s, s - k / 2, cv.eye);
                cv.rect(x + k, y + s - k / 2, 2 * s - 2 * k, k / 2 + 1, cv.eye);
                cv.block(x + k, y + k / 2, (s / 2).max(1), WHITE);
            }
            Eyes::Closed => happy_eye(cv, base, 3 + dy, line),
            Eyes::Cross => {
                let (x, y) = cv.map(base, 3 + dy, false);
                let t = (s / 3).max(1);
                cv.line((x, y), (x + 2 * s - t, y + 2 * s - t), line, t);
                cv.line((x + 2 * s - t, y), (x, y + 2 * s - t), line, t);
            }
        }
    }
    // Mũi hồng nhỏ hình tam giác.
    let (nx, ny) = cv.map(7, 5 + dy, false);
    let nh = (s * 2 / 3).max(2);
    for i in 0..nh {
        let half = (s * 2 / 3 - i).max(1);
        cv.rect(nx - half, ny + i, 2 * half, 1, NOSE);
    }
    let t = (s / 4).max(1);
    let my = ny + nh;
    let mouth_col = if cv.dark { 0xFFC8_C0C8 } else { OUTLINE };
    match mouth {
        Mouth::None => {
            // Miệng "⊥": nét dọc dưới mũi + nét ngang.
            let t2 = (s / 3).max(1);
            cv.rect(nx - t2 / 2, my, t2, s / 2, mouth_col);
            cv.rect(nx - s / 2 - t2 / 2, my + s / 2, s + t2, t2, mouth_col);
        }
        Mouth::Line => cv.line((nx - s / 2, my + s / 2), (nx + s / 2, my + s / 2), mouth_col, t),
        Mouth::Open => {
            let w = s + s / 3;
            cv.rect(nx - w / 2, my + t, w, s, 0xFF8A_2A3A);
            cv.rect(nx - w / 2 + t, my + s / 2 + t, w - 2 * t, s / 2, 0xFFFF_7F9A);
        }
    }
    whiskers(cv, dy);
}

/// Đệm thịt: nét chia ngón trên bàn chân (hàng `r`, các cột bàn chân `cols`).
fn toe_beans(cv: &mut Canvas, r: i32, cols: &[i32], flip: bool) {
    let s = cv.s;
    let t = (s / 5).max(1);
    for &c in cols {
        let col = cv.fur(b'P', 0, 0, View::Front).unwrap_or(cv.body);
        let line = blend_px(col, 0xFF3A_2830, 0.45);
        let (x, y) = cv.map(c, r, flip);
        cv.rect(x + s / 2, y + s / 3, t, s - s / 3, line);
    }
}

/// Mèo nhìn nghiêng đang đi/chạy (`frame` 0..3). `low` = cúi rạp người (rình mồi).
pub fn side_cat(cv: &mut Canvas, frame: usize, flip: bool, eye_open: bool, tick: u64, low: bool) {
    let dy = low as i32;
    cv.head = (true, flip, dy);
    cv.has_head = true;
    let oy = cv.oy;
    cv.oy += dy * cv.s;
    tail_side(cv, tick, flip, low);
    cv.cat_sprite(&SIDE, SIDE_TOP, flip, View::Side);
    cv.oy = oy;
    let seams = side_legs(cv, frame, flip, if low { 9 } else { 8 }, low);
    cv.outline();
    // Vạch mảnh tách chân gần với chân xa phía sau.
    let s = cv.s;
    let t = (s / 4).max(1);
    let line = blend_px(OUTLINE, cv.body, 0.25);
    for (c, r) in seams {
        let (x, y) = cv.map(c, r, flip);
        cv.rect(x, y, t, s, line);
        cv.rect(x + s - t, y, t, s, line);
    }
    cv.oy += dy * cv.s;
    side_face(cv, flip, eye_open);
    cv.oy = oy;
}

/// Toạ độ màn hình của điểm (`fx`,`fy` px) trong ô (c, r), tính cả lật ngang (rộng `w` px).
fn spx(cv: &Canvas, c: i32, r: i32, fx: i32, fy: i32, w: i32, flip: bool) -> (i32, i32) {
    let (x, y) = cv.map(c, r, flip);
    if flip {
        (x + cv.s - fx - w, y + fy)
    } else {
        (x + fx, y + fy)
    }
}

/// Mặt nhìn nghiêng: mắt to, má hồng, miệng, râu.
fn side_face(cv: &mut Canvas, flip: bool, eye_open: bool) {
    let s = cv.s;
    let line = if cv.dark { 0xFFC8_C0C8 } else { 0xFF3A_2830 };
    if eye_open {
        big_eye_f(cv, SIDE_EYE_COL, 0, if flip { -1 } else { 1 }, flip);
    } else {
        // Mắt nhắm cong "‿".
        let t = (s / 3).max(1);
        let a = spx(cv, SIDE_EYE_COL, 1, 0, s / 4, 0, flip);
        let m = spx(cv, SIDE_EYE_COL, 1, s, s * 3 / 4, 0, flip);
        let b = spx(cv, SIDE_EYE_COL + 1, 1, s - t, s / 4, 0, flip);
        cv.line(a, m, line, t);
        cv.line(m, b, line, t);
    }
    // Má hồng sau mắt.
    let (bx, by) = spx(cv, 10, 2, s / 6, s / 4, s * 2 / 3, flip);
    cv.rect(bx, by, s * 2 / 3, s / 2, with_alpha(EAR_PINK, 0.85));
    // Miệng dưới mũi: nét dọc + móc nhỏ.
    let t = (s / 4).max(1);
    let mouth = if cv.dark { 0xFFC8_C0C8 } else { OUTLINE };
    let (mx, my) = spx(cv, 14, 3, s / 3, 0, t, flip);
    cv.rect(mx, my, t, s / 2, mouth);
    let (hx, hy) = spx(cv, 13, 3, s / 2, s / 2, s / 2 + t, flip);
    cv.rect(hx, hy, s / 2 + t, t, mouth);
    // Râu chĩa ra trước.
    let wc = if cv.dark { 0xFFC8_C8CC } else { 0xFF7A_7070 };
    let a = spx(cv, 14, 2, s / 2, s * 3 / 4, 0, flip);
    for (dc, dy) in [(2, -s / 3), (2, s / 2)] {
        let b = spx(cv, 14 + dc, 2, 0, s * 3 / 4 + dy, 0, flip);
        cv.line(a, b, wc, t);
    }
}

pub fn side(cv: &mut Canvas, frame: usize, flip: bool, eye_open: bool) {
    let tick = cv.tick;
    side_cat(cv, frame, flip, eye_open, tick, false);
}

/// Thân nhìn nghiêng không có chân trước (đứng lên cào / với đồ vật).
pub fn side_body(cv: &mut Canvas, flip: bool, eye_open: bool) {
    let tick = cv.tick;
    cv.head = (true, flip, 0);
    cv.has_head = true;
    tail_side(cv, tick, flip, false);
    cv.cat_sprite(&SIDE, SIDE_TOP, flip, View::Side);
    cv.cat_sprite(&["..OO..........", "..PP.........."], 8, flip, View::Side);
    cv.cat_sprite(&["....DD........", "....PP........"], 8, flip, View::Side);
    cv.outline();
    side_face(cv, flip, eye_open);
}

/// Mèo cuộn tròn ngủ.
pub fn curl(cv: &mut Canvas, tick: u64) {
    cv.cat_sprite(&CURL, 3, false, View::Curl);
    // Đuôi quấn trước bụng, ngọn đuôi khẽ động.
    for (i, (c, r)) in CURL_TAIL.iter().enumerate() {
        if let Some(col) = cv.fur(b'T', i as i32, 0, View::Curl) {
            cv.cat_cell(*c, *r, col, false);
        }
    }
    if (tick / 60).is_multiple_of(3) {
        if let Some(col) = cv.fur(b'T', 0, 0, View::Curl) {
            cv.cat_cell(0, 8, col, false);
        }
    }
    // Bụng phập phồng.
    if (tick / 40).is_multiple_of(2) {
        if let Some(col) = cv.fur(b'O', 4, 4, View::Curl) {
            for c in 4..7 {
                cv.cat_cell(c, 4, col, false);
            }
        }
    }
    cv.outline();
    let s = cv.s;
    let line = if cv.dark { 0xFFC8_C0C8 } else { 0xFF3A_2830 };
    let t = (s / 3).max(1);
    for c in [7, 11] {
        // Mắt nhắm ngủ say "‿".
        let (x, y) = cv.map(c, 6, false);
        cv.line((x, y + s / 3), (x + s - t / 2, y + s * 2 / 3), line, t);
        cv.line((x + s - t / 2, y + s * 2 / 3), (x + 2 * s - t, y + s / 3), line, t);
    }
}

/// Vẽ đồ trang trí (mũ, khăn, tay giơ) theo ô, có viền đen riêng.
/// `solid`: ô coi như đã kín (không kẻ viền về phía đó); `no_bottom`/`no_top`: bỏ viền dưới/trên.
fn deco(cv: &mut Canvas, cells: &[(i32, i32, u32)], flip: bool, solid: &[(i32, i32)], no_top: bool, no_bottom: bool) {
    let s = cv.s;
    let t = (s * 3 / 4).max(1);
    let has = |c: i32, r: i32| cells.iter().any(|&(a, b, _)| a == c && b == r) || solid.contains(&(c, r));
    for &(c, r, _) in cells {
        let (x, y) = cv.map(c, r, flip);
        // Bên trái/phải trên màn hình đổi chỗ khi lật.
        let (l, rr) = if flip { (c + 1, c - 1) } else { (c - 1, c + 1) };
        if !has(l, r) {
            cv.rect(x - t, y, t, s, OUTLINE);
        }
        if !has(rr, r) {
            cv.rect(x + s, y, t, s, OUTLINE);
        }
        if !no_top && !has(c, r - 1) {
            cv.rect(x - if has(l, r) { 0 } else { t }, y - t, s + if has(l, r) { 0 } else { t } + if has(rr, r) { 0 } else { t }, t, OUTLINE);
        }
        if !no_bottom && !has(c, r + 1) {
            cv.rect(x - if has(l, r) { 0 } else { t }, y + s, s + if has(l, r) { 0 } else { t } + if has(rr, r) { 0 } else { t }, t, OUTLINE);
        }
    }
    for &(c, r, col) in cells {
        let (x, y) = cv.map(c, r, flip);
        cv.rect(x, y, s, s, col);
    }
}

/// Bàn chân 2x2 (ô trên-trái `c`,`r`) với đệm thịt hồng và nét chia ngón.
fn paw2(cv: &mut Canvas, c: i32, r: i32, flip: bool) {
    let s = cv.s;
    let c0 = if flip { c + 1 } else { c };
    let (x, y) = cv.map(c0, r, flip);
    let paw = cv.fur(b'P', 0, 0, View::Front).unwrap_or(cv.body);
    let line = blend_px(paw, 0xFF3A_2830, 0.5);
    let t = (s / 4).max(1);
    cv.rect(x + s * 2 / 3, y + s / 6, t, s * 2 / 3, line);
    cv.rect(x + s * 4 / 3, y + s / 6, t, s * 2 / 3, line);
    let d = (s * 2 / 3).max(1);
    cv.rect(x + s - d / 2 - d / 4, y + s, d + d / 2, d, EAR_PINK);
    let _ = paw;
}

/// Giơ bàn chân trước ra ngoài thân (`left` = true: phía đuôi): vẫy, nhảy múa...
pub fn arm(cv: &mut Canvas, left: bool, up: bool) {
    let fur_col = cv.fur(b'O', 10, 6, View::Front).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Front).unwrap_or(cv.body);
    let mut cells: Vec<(i32, i32, u32)> = Vec::new();
    let (arm_cells, pc, pr): (&[(i32, i32)], i32, i32) = if up {
        (&[(11, 6), (12, 5), (13, 4), (13, 3)], 13, 1)
    } else {
        (&[(11, 6), (12, 6), (13, 5)], 14, 4)
    };
    for &(c, r) in arm_cells {
        cells.push((c, r, fur_col));
    }
    for (dc, dr) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        if !arm_cells.contains(&(pc + dc, pr + dr)) {
            cells.push((pc + dc, pr + dr, paw));
        }
    }
    // `left` = false: tay bên trái màn hình (bên phải là đuôi).
    let flip = !left;
    deco(cv, &cells, flip, &[(10, 6), (10, 5), (11, 5), (10, 7), (11, 7)], false, false);
    paw2(cv, pc, pr, flip);
}

/// Vẫy chào: cánh tay giơ cao cố định, bàn chân lắc qua lại êm (4 nhịp 0-1-2-1).
/// `left` = false: tay bên trái màn hình (bên phải là đuôi).
pub fn wave_arm(cv: &mut Canvas, left: bool, tick: u64) {
    let flip = !left;
    let fur_col = cv.fur(b'O', 10, 6, View::Front).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Front).unwrap_or(cv.body);
    // Cẳng tay: vai -> khuỷu -> cổ tay.
    let step = [0, 1, 2, 1][((tick / 9) % 4) as usize];
    let mut cells: Vec<(i32, i32, u32)> = vec![(11, 6, fur_col), (12, 5, fur_col), (13, 4, fur_col), (14, 3, fur_col)];
    // Bàn chân 2x2 nghiêng theo nhịp.
    let (pc, pr) = match step {
        0 => (13, 1),
        1 => (14, 1),
        _ => (15, 2),
    };
    if step == 2 {
        cells.push((15, 3, fur_col));
    }
    for (dc, dr) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        let c = (pc + dc, pr + dr);
        cells.retain(|x| (x.0, x.1) != c);
        cells.push((c.0, c.1, paw));
    }
    deco(cv, &cells, flip, &[(10, 6), (10, 5), (11, 5), (10, 7), (11, 7)], false, false);
    paw2(cv, pc, pr, flip);
    // Vệt chuyển động nhỏ bên ngoài bàn chân.
    if step != 1 {
        let s = cv.s;
        let t = (s / 4).max(1);
        let col = with_alpha(0xFFFF_FFFF, 0.7);
        let side = if step == 0 { pc - 1 } else { pc + 2 };
        let (x, y) = spx(cv, side, pr, s / 3, s / 4, t, flip);
        cv.rect(x, y, t, s * 3 / 2, col);
    }
}

/// Liếm chân: bàn chân giơ lên trước miệng, lưỡi hồng thè ra.
pub fn groom(cv: &mut Canvas, tick: u64) {
    front(cv, &LEGS_A, false, Eyes::Closed, Mouth::None);
    let up = (tick / 12).is_multiple_of(2);
    let fur_col = cv.fur(b'O', 2, 8, View::Front).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Front).unwrap_or(cv.body);
    // Cẳng tay từ vai trái đưa chéo lên, bàn chân che miệng; khi "liếm" bàn chân nhích lên.
    let pr = if up { 3 } else { 4 };
    let mut cells: Vec<(i32, i32, u32)> = vec![(3, 7, fur_col), (3, 6, fur_col), (4, 6, fur_col)];
    if up {
        cells.push((4, 5, fur_col));
    }
    for (dc, dr) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
        cells.push((4 + dc, pr + dr, paw));
    }
    deco(cv, &cells, false, &[(2, 7), (3, 8), (4, 8), (2, 6)], false, false);
    paw2(cv, 4, pr, false);
    // Lưỡi hồng thè ra liếm cạnh bàn chân.
    if up {
        let s = cv.s;
        let (x, y) = cv.map(6, 4, false);
        cv.rect(x + s / 4, y, s * 2 / 3, s * 2 / 3, 0xFF8A_2A3A);
        cv.rect(x + s / 3, y + s / 6, s / 2, s / 2, 0xFFFF_7F9A);
    }
}

/// Hàng đỉnh đầu (nơi đặt vành mũ) và tâm/phạm vi đầu theo tư thế đã vẽ.
fn hat_cells(cv: &Canvas, dy: i32, brim: u32, dome: u32, ball: u32, floppy: bool) -> (Vec<(i32, i32, u32)>, bool) {
    let (side, flip, hdy) = cv.head;
    let shade = darken(dome);
    let mut v = Vec::new();
    if side {
        // Đầu nghiêng: cột 7..14, tai ở hàng -2..-1.
        let h = -1 + hdy + dy;
        for c in 8..=13 {
            v.push((c, h, brim));
        }
        for c in 9..=12 {
            v.push((c, h - 1, if c == 12 { shade } else { dome }));
        }
        if floppy {
            for c in 8..=11 {
                v.push((c, h - 2, dome));
            }
            v.push((7, h - 2, dome));
            v.push((6, h - 1, ball));
        } else {
            for c in 10..=11 {
                v.push((c, h - 2, if c == 11 { shade } else { dome }));
            }
            v.push((10, h - 3, ball));
            v.push((11, h - 3, ball));
        }
        (v, flip)
    } else {
        // Đầu nhìn thẳng: giữa hai tai (cột 3..10), tâm giữa cột 6 và 7.
        let h = -1 + hdy + dy;
        for c in 3..=10 {
            v.push((c, h, brim));
        }
        for c in 4..=9 {
            v.push((c, h - 1, if c == 9 { shade } else { dome }));
        }
        if floppy {
            for c in 6..=10 {
                v.push((c, h - 2, if c == 10 { shade } else { dome }));
            }
            v.push((10, h - 3, dome));
            v.push((11, h - 3, dome));
            v.push((12, h - 2, ball));
        } else {
            for c in 5..=8 {
                v.push((c, h - 2, if c == 8 { shade } else { dome }));
            }
            v.push((6, h - 3, ball));
            v.push((7, h - 3, ball));
        }
        (v, false)
    }
}

pub fn nightcap(cv: &mut Canvas, _flip: bool, dy: i32) {
    let (cells, flip) = hat_cells(cv, dy, WHITE, CAP, WHITE, true);
    deco(cv, &cells, flip, &[], false, true);
}

/// Cột cào móng (bên phải con mèo).
pub fn scratch_post(cv: &mut Canvas, flip: bool) {
    for r in -4..9 {
        for c in 14..17 {
            let col = if (r + c) % 3 == 0 { darken(STRAW) } else { STRAW };
            cv.bcell(c, r, col, flip);
        }
    }
    for c in 13..18 {
        cv.bcell(c, -5, BROWN, flip);
        cv.bcell(c, 9, BROWN, flip);
    }
}

/// Mèo đứng lên bằng hai chân sau, hai chân trước cào cột.
pub fn scratching(cv: &mut Canvas, flip: bool, tick: u64) {
    scratch_post(cv, flip);
    side_body(cv, flip, false);
    let a = (tick / 5).is_multiple_of(2);
    let fur_col = cv.fur(b'O', 11, 5, View::Side).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Side).unwrap_or(cv.body);
    let (r1, r2) = if a { (3, 5) } else { (4, 2) };
    for (r, pr) in [(6, r1), (7, r2)] {
        cv.cat_cell(12, r, fur_col, flip);
        cv.cat_cell(13, pr, paw, flip);
        cv.cat_cell(12, (r + pr) / 2, fur_col, flip);
    }
    cv.outline();
}

/// Hộp các-tông: mèo chui vào, chỉ ló đầu (vẽ SAU con mèo đã hạ thấp 2 hàng).
pub fn cardboard_box(cv: &mut Canvas) {
    const BOX: u32 = 0xFFC8_9A62;
    const BOX_DARK: u32 = 0xFFA0_7444;
    for r in 7..10 {
        for c in 0..14 {
            let col = if r == 7 || c == 0 || c == 13 { BOX_DARK } else { BOX };
            cv.bcell(c, r, col, false);
        }
    }
    // Băng dính + nắp hộp mở hai bên.
    for r in 8..10 {
        cv.bcell(7, r, 0xFFE0_C890, false);
    }
    for (c, r) in [(-1, 6), (-2, 5), (14, 6), (15, 5)] {
        cv.bcell(c, r, BOX_DARK, false);
    }
    for (c, r) in [(0, 6), (-1, 5), (13, 6), (14, 5)] {
        cv.bcell(c, r, BOX, false);
    }
}

/// Cái cốc trên mép cửa sổ (mèo sắp hất đổ).
pub fn knock_cup(cv: &mut Canvas, flip: bool, tilt: bool) {
    let cells: &[(i32, i32, u32)] = if tilt {
        &[(16, 6, WHITE), (17, 6, WHITE), (16, 7, WHITE), (17, 7, WHITE), (17, 8, WHITE), (18, 7, CAP), (15, 6, CAP)]
    } else {
        &[(16, 6, CAP), (17, 6, CAP), (16, 7, WHITE), (17, 7, WHITE), (16, 8, WHITE), (17, 8, WHITE), (18, 7, WHITE)]
    };
    for (c, r, col) in cells {
        cv.bcell(*c, *r + 1, *col, flip);
    }
}

/// Chân trước vươn ra khều đồ vật phía trước.
pub fn paw_reach(cv: &mut Canvas, flip: bool, out: bool) {
    let fur_col = cv.fur(b'O', 11, 5, View::Side).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Side).unwrap_or(cv.body);
    if out {
        cv.cat_cell(12, 7, fur_col, flip);
        cv.cat_cell(13, 7, fur_col, flip);
        cv.cat_cell(14, 7, paw, flip);
    } else {
        cv.cat_cell(11, 8, fur_col, flip);
        cv.cat_cell(11, 9, paw, flip);
    }
    cv.outline();
}

// ---------- Phụ kiện ----------

pub fn stars(cv: &mut Canvas, tick: u64) {
    let s = cv.s as f32;
    let cx = cv.ox as f32 + 7.0 * s;
    let cy = cv.oy as f32 + (cv.head_top as f32 - 4.5) * s;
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
    let by = BODY_Y - 12 + if cv.head_top < 0 { -3 } else { 0 };
    for gy in by..by + bh {
        for gx in bx..bx + bw {
            let edge = gy == by || gy == by + bh - 1 || gx == bx || gx == bx + bw - 1;
            cv.cell(gx, gy, if edge { BROWN } else { CREAM });
        }
    }
    let pole_end = BODY_Y + if cv.head_top < 0 { cv.head_top - 3 } else { 0 };
    for gy in by + bh..pole_end {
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



/// Biển nhắc giơ trên đầu với một biểu tượng 5x5.
pub fn notice_sign(cv: &mut Canvas, icon: &[&str; 5]) {
    let (bw, bh) = (9, 9);
    let bx = BODY_X + 7 - bw / 2;
    let by = BODY_Y - 12 + if cv.head_top < 0 { -3 } else { 0 };
    for gy in by..by + bh {
        for gx in bx..bx + bw {
            let edge = gy == by || gy == by + bh - 1 || gx == bx || gx == bx + bw - 1;
            cv.cell(gx, gy, if edge { BROWN } else { CREAM });
        }
    }
    let pole_end = BODY_Y + if cv.head_top < 0 { cv.head_top - 3 } else { 0 };
    for gy in by + bh..pole_end {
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
    let mouth = if (tick / 15).is_multiple_of(2) {
        Mouth::Open
    } else {
        Mouth::Line
    };
    let hop = (tick / 20).is_multiple_of(4);
    if hop {
        cv.oy -= cv.s;
    }
    front(cv, &LEGS_A, false, eyes, mouth);
    arm(cv, true, true);
    wave_arm(cv, false, tick);
    notice_sign(cv, icon);
    if hop {
        cv.oy += cv.s;
    }
}

// ---------- Đồ ăn ----------

/// Đồ ăn của mèo (`left` = phần còn lại, 0..4): 0 cá ngậm ở miệng, 1 pate, 2 sữa, 3 hạt (trong bát).
pub fn food(cv: &mut Canvas, kind: u8, left: i32) {
    if kind == 0 {
        const FISHF: [&str; 3] = ["Fff..F", "FFFFFF", "Fff..F"];
        for (r, row) in FISHF.iter().enumerate() {
            for (c, ch) in row.bytes().enumerate() {
                if c as i32 >= left + 2 {
                    continue;
                }
                let col = match ch {
                    b'F' => FISH,
                    b'f' => darken(FISH),
                    _ => continue,
                };
                cv.bcell(4 + c as i32, 4 + r as i32, col, false);
            }
        }
        cv.bcell(5, 4, WHITE, false);
        return;
    }
    // Bát ăn trước hai chân.
    let bowl = match kind {
        1 => 0xFFE0_6A6A,
        2 => CAP,
        _ => 0xFF6C_C24A,
    };
    for c in 3..11 {
        cv.bcell(c, 9, darken(bowl), false);
    }
    for c in 2..12 {
        cv.bcell(c, 8, bowl, false);
    }
    let (fill, fill2) = match kind {
        1 => (0xFFC8_8A6A, 0xFFA8_6A4A),
        2 => (WHITE, 0xFFE8_E8F0),
        _ => (BROWN, 0xFF6A_4020),
    };
    let w = left.clamp(0, 4) * 2;
    for c in 7 - w / 2..7 + w / 2 {
        let col = if kind != 2 && c % 2 == 0 { fill2 } else { fill };
        cv.bcell(c, 7, col, false);
    }
}

// ---------- Thời tiết ----------

/// Ô nhỏ che trên đầu khi trời mưa.
pub fn small_umbrella(cv: &mut Canvas, flip: bool) {
    // Tay cầm dừng ngay trên đỉnh tai.
    let ht = if cv.head.0 { -2 + cv.head.2 } else { cv.head_top.min(0) - if cv.head_top < 0 { 3 } else { 0 } };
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
            cv.bcell(7 + dx, -8 + r + ht, c, flip);
        }
    }
    cv.bcell(7, -9 + ht, BROWN, flip);
    for r in -4 + ht..ht {
        cv.bcell(7, r, BROWN, flip);
    }
}

/// Mũ len + khăn quàng khi có tuyết.
pub fn beanie(cv: &mut Canvas, _flip: bool, dy: i32) {
    let (side, flip, hdy) = cv.head;
    // Khăn quàng quanh cổ (vẽ trước để mũ không bị đè).
    let dark = darken(RED);
    let r = 5 + hdy + dy;
    let mut scarf: Vec<(i32, i32, u32)> = (3..=10).map(|c| (c, r, if c % 2 == 0 { RED } else { dark })).collect();
    scarf.push((4, r + 1, RED));
    scarf.push((4, r + 2, dark));
    // Nhìn nghiêng: chỉ đội mũ (khăn trông như miếng vá trên lưng nên bỏ).
    if !side {
        deco(cv, &scarf, flip, &[], true, false);
    }
    let (cells, flip) = hat_cells(cv, dy, WHITE, RED, WHITE, false);
    deco(cv, &cells, flip, &[], false, true);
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
                cv.cell(BODY_X + c as i32 + drift, r as i32, col);
            }
        }
    }
}


// ---------- Săn mồi, bắt cá, cảm xúc, phụ kiện ----------

const WATER: u32 = 0xFF4A_90D8;
const GLASS: u32 = 0xFFD8_ECFA;
const GOLD: u32 = 0xFFF2_C232;
const GOLD_DARK: u32 = 0xFFB0_8418;
const BOW_PINK: u32 = 0xFFFF_7AA8;
pub const MOUSE_GRAY: u32 = 0xFF9A_98A4;

/// Bể cá tròn bên cạnh mèo (phía trước mặt), cá nhỏ bơi qua lại.
/// `fish` = có còn cá không; `ripple` = mặt nước gợn (vừa khều).
pub fn fish_bowl(cv: &mut Canvas, flip: bool, tick: u64, fish: bool, ripple: bool) {
    let glass = with_alpha(GLASS, 0.85);
    let water = with_alpha(WATER, 0.75);
    let water_hi = with_alpha(0xFF8C_C4F0, 0.85);
    // Thân bể: hàng 3 (miệng) .. 9 (đáy), cột 15..22.
    let rows: [(i32, i32, i32); 7] = [(3, 16, 21), (4, 15, 22), (5, 15, 22), (6, 15, 22), (7, 15, 22), (8, 16, 21), (9, 17, 20)];
    for (r, l, rr) in rows {
        for c in l..=rr {
            let edge = c == l || c == rr || r == 9 || r == 3;
            let col = if edge {
                glass
            } else if r == 4 {
                if ripple && (c + (tick / 4) as i32) % 2 == 0 { water_hi } else { with_alpha(0xFFEFF8FF, 0.25) }
            } else if r == 5 {
                water_hi
            } else {
                water
            };
            cv.bcell(c, r, col, flip);
        }
    }
    // Viền đen mảnh quanh bể.
    let s = cv.s;
    let t = (s / 3).max(1);
    for (r, l, rr) in rows {
        let (x0, y) = cv.map(if flip { rr } else { l }, r, flip);
        let (x1, _) = cv.map(if flip { l } else { rr }, r, flip);
        cv.rect(x0 - t, y, t, s, OUTLINE);
        cv.rect(x1 + s, y, t, s, OUTLINE);
    }
    let (bx, by) = cv.map(if flip { 20 } else { 17 }, 9, flip);
    cv.rect(bx, by + s, 4 * s, t, OUTLINE);
    // Sỏi đáy.
    for (c, col) in [(17, 0xFFE0_B070), (18, 0xFF9A_C870), (19, 0xFFE0_8070), (20, 0xFFE0_B070)] {
        cv.bcell(c, 8, col, flip);
    }
    // Ánh sáng trên kính.
    cv.bcell(16, 5, with_alpha(0xFFFF_FFFF, 0.8), flip);
    cv.bcell(16, 6, with_alpha(0xFFFF_FFFF, 0.5), flip);
    if fish {
        // Cá vàng bơi qua lại.
        let k = ((tick / 6) % 10) as i32;
        let pos = if k < 5 { k } else { 9 - k };
        let right = k < 5;
        let fx = 16 + pos;
        let fr = 6 + ((tick / 20) % 2) as i32;
        let orange = 0xFFFF_8A2A;
        cv.bcell(fx, fr, orange, flip);
        cv.bcell(fx + 1, fr, orange, flip);
        let tail = if right { fx - 1 } else { fx + 2 };
        if (16..=21).contains(&tail) {
            cv.bcell(tail, fr, 0xFFFF_C060, flip);
        }
        let eye = if right { fx + 1 } else { fx };
        let (ex, ey) = cv.map(eye, fr, flip);
        cv.block(ex + s / 3, ey + s / 4, (s / 3).max(1), EYE);
    }
}

/// Mèo nhìn nghiêng đứng cạnh bể, chân trước khều vào nước (`dip`) hoặc giơ sẵn.
pub fn paw_dip(cv: &mut Canvas, flip: bool, dip: bool) {
    let fur_col = cv.fur(b'O', 12, 5, View::Side).unwrap_or(cv.body);
    let paw = cv.fur(b'P', 0, 0, View::Side).unwrap_or(cv.body);
    let cells: Vec<(i32, i32, u32)> = if dip {
        vec![(12, 5, fur_col), (13, 4, fur_col), (14, 3, fur_col), (15, 3, fur_col), (16, 4, paw), (17, 4, paw)]
    } else {
        vec![(12, 5, fur_col), (13, 4, fur_col), (14, 3, fur_col), (14, 2, paw), (15, 2, paw)]
    };
    deco(cv, &cells, flip, &[(11, 5), (12, 4), (13, 3), (11, 4), (12, 6)], false, false);
}

/// Con mồi (vẽ trong cửa sổ riêng của nó, gốc toạ độ = góc trên-trái).
/// kind: 0 chuột, 1 bướm, 2 ruồi. `flip` = quay trái. `frame` = nhịp chạy / vỗ cánh.
pub fn prey(cv: &mut Canvas, kind: u8, flip: bool, frame: u32, wing: u32) {
    cv.ox = 0;
    cv.oy = 0;
    match kind {
        0 => {
            // Chuột xám nhìn nghiêng (quay phải), lưới 14 cột.
            const MOUSE: [&str; 5] = [
                "........GG....",
                ".......GEGG...",
                ".....GGGGGKG..",
                "....GGGGGGGGN.",
                "....GGGGGLL...",
            ];
            let tail_y = if frame.is_multiple_of(2) { 3 } else { 2 };
            for (i, (c, r)) in [(3, 4), (2, 4), (1, tail_y), (0, tail_y - 1)].iter().enumerate() {
                let col = if i == 0 { 0xFFD8_8A9A } else { 0xFFE8_A0B0 };
                cv.cat_cell(*c, *r + 1, col, flip);
            }
            for (r, row) in MOUSE.iter().enumerate() {
                for (c, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'G' => MOUSE_GRAY,
                        b'E' => EAR_PINK,
                        b'K' => EYE,
                        b'N' => NOSE,
                        b'L' => 0xFFD8_D6E0,
                        _ => continue,
                    };
                    cv.cat_cell(c as i32, r as i32 + 1, col, flip);
                }
            }
            let feet: [i32; 4] = if frame.is_multiple_of(2) { [5, 7, 9, 11] } else { [4, 6, 10, 12] };
            for c in feet {
                cv.cat_cell(c, 6, 0xFFE8_A0B0, flip);
            }
            cv.outline();
            // Mắt long lanh + râu.
            let s = cv.s;
            let (ex, ey) = cv.map(10, 3, flip);
            cv.block(ex + if flip { s / 2 } else { 0 }, ey, (s / 2).max(1), WHITE);
            let (nx, ny) = cv.map(12, 4, flip);
            let wc = 0xFF5A_5A60;
            let d = if flip { -1 } else { 1 };
            let t = (s / 4).max(1);
            cv.line((nx + s / 2, ny + s / 2), (nx + s / 2 + d * 2 * s, ny), wc, t);
            cv.line((nx + s / 2, ny + s / 2), (nx + s / 2 + d * 2 * s, ny + s), wc, t);
        }
        1 => {
            // Bướm nhìn thẳng, vỗ cánh.
            let palette = [(0xFFFF_9AC8, 0xFFFF_E0F0), (0xFFFF_D34D, 0xFFFF_F0A0), (0xFF7F_B8FF, 0xFFD0_E8FF)];
            let (wcol, spot) = palette[(frame % 3) as usize];
            let open = wing.is_multiple_of(2);
            let rows: &[&str] = if open {
                &["..K...K..", "OO.K.K.OO", "OYOOKOOYO", "OOOOKOOOO", ".OOOKOOO.", ".OO.K.OO.", "..O...O.."]
            } else {
                &["..K...K..", "...K.K...", "..OOKOO..", "..OYKYO..", "..OOKOO..", "...OKO...", "........."]
            };
            for (r, row) in rows.iter().enumerate() {
                for (c, ch) in row.bytes().enumerate() {
                    let col = match ch {
                        b'O' => wcol,
                        b'Y' => spot,
                        b'K' => 0xFF3A_2E3A,
                        _ => continue,
                    };
                    cv.cat_cell(c as i32 + 1, r as i32 + 1, col, false);
                }
            }
            cv.outline();
        }
        _ => {
            // Ruồi nhỏ, cánh mờ vù vù.
            let up = wing.is_multiple_of(2);
            let w = with_alpha(0xFFE8_F0FF, 0.8);
            let body = 0xFF30_3038;
            for (c, r, col) in [(2, 3, body), (3, 3, body), (4, 3, body), (3, 4, body), (5, 3, 0xFFB0_2020)] {
                cv.cat_cell(c, r, col, flip);
            }
            cv.outline();
            let wr = if up { 1 } else { 2 };
            for (c, r) in [(2, wr), (3, wr), (3, wr + 1)] {
                cv.bcell(c, r, w, flip);
            }
        }
    }
}

/// Mèo nằm ngửa phơi bụng, bốn chân khều khều trên không.
pub fn belly_up(cv: &mut Canvas, tick: u64) {
    let s = cv.s;
    let xf = cv.xf;
    cv.xf = Xf::Ceiling;
    cv.oy -= 2 * s;
    cv.has_head = false;
    tail_side(cv, tick / 2, false, false);
    cv.cat_sprite(&SIDE, SIDE_TOP, false, View::Side);
    let frame = 1 + ((tick / 10) % 8) as usize;
    side_legs(cv, frame, false, 8, false);
    // Bụng trắng mềm lộ ra.
    let light = COATS[cv.coat].light;
    for c in 4..=9 {
        cv.cat_cell(c, 7, light, false);
    }
    cv.outline();
    side_face(cv, false, false);
    cv.oy += 2 * s;
    cv.xf = xf;
}

/// Mèo xù lông, cong lưng, đuôi dựng: đang giận ("Khè!").
pub fn arch_angry(cv: &mut Canvas, flip: bool, tick: u64) {
    cv.head = (true, flip, 0);
    cv.has_head = false;
    let tail = cv.fur(b'T', 2, 0, View::Side).unwrap_or(cv.body);
    // Đuôi xù dựng thẳng.
    for r in -3..=4 {
        cv.cat_cell(0, r, tail, flip);
        cv.cat_cell(1, r, tail, flip);
    }
    cv.cat_cell(-1, -2 + ((tick / 4) % 2) as i32, tail, flip);
    // Thân (bỏ tai dựng: tai cụp ra sau).
    cv.cat_sprite(&SIDE[2..], SIDE_TOP + 2, flip, View::Side);
    let ear = cv.fur(b'A', 9, -1, View::Side).unwrap_or(cv.body);
    for c in [7, 8, 11, 12] {
        cv.cat_cell(c, -1, ear, flip);
    }
    // Lưng cong vồng lên + lông dựng tua tủa.
    let fur = cv.fur(b'O', 4, 2, View::Side).unwrap_or(cv.body);
    for (r, l, rr) in [(2, 1, 7), (1, 2, 6), (0, 3, 5)] {
        for c in l..=rr {
            cv.cat_cell(c, r, fur, flip);
        }
    }
    let spike = ((tick / 3) % 2) as i32;
    for (c, r) in [(2, 0), (4, -1), (6, spike), (1, 1)] {
        cv.cat_cell(c, r, fur, flip);
    }
    // Đuôi xù to thêm một cột.
    for r in -2..=3 {
        cv.cat_cell(-1, r, tail, flip);
    }
    side_legs(cv, 0, flip, 8, false);
    cv.outline();
    let s = cv.s;
    // Mắt trợn + lông mày giận.
    big_eye_f(cv, SIDE_EYE_COL, 0, if flip { -1 } else { 1 }, flip);
    let t = (s / 3).max(1);
    let a = spx(cv, 11, 0, 0, -s / 3, 0, flip);
    let b = spx(cv, 12, 0, s, 0, 0, flip);
    cv.line(a, b, OUTLINE, t);
    // Miệng há "khè" với răng nanh.
    let (mx, my) = spx(cv, 13, 3, s / 4, 0, s + s / 2, flip);
    cv.rect(mx, my, s + s / 2, s, 0xFF8A_2A3A);
    let (fx, fy) = spx(cv, 13, 3, s / 3, 0, (s / 3).max(1), flip);
    cv.rect(fx, fy, (s / 3).max(1), s / 2, WHITE);
}

/// Mèo quay lưng ngồi dỗi (nhìn từ phía sau), đuôi quất qua lại.
pub fn back_view(cv: &mut Canvas, tick: u64) {
    cv.has_head = false;
    let rows: Vec<String> = BODY
        .iter()
        .map(|r| r.replace('E', "A").replace('M', "O").replace('O', "B"))
        .collect();
    let refs: Vec<&str> = rows.iter().map(|r| r.as_str()).collect();
    cv.cat_sprite(&refs, BODY_TOP, false, View::Front);
    cv.cat_sprite(&[".OOOOOOOOOOOO.", ".OOOOOOOOOOOO."], 8, false, View::Front);
    // Đuôi quét trên sàn, ngọn đuôi quất.
    let tail = cv.fur(b'T', 2, 0, View::Front).unwrap_or(cv.body);
    let tip = cv.fur(b'T', 6, 0, View::Front).unwrap_or(tail);
    let flick = ((tick / 15) % 2) as i32;
    for c in 7..=12 {
        cv.cat_cell(c, 9, tail, false);
    }
    cv.cat_cell(13, 9 - flick, tail, false);
    cv.cat_cell(14, 8 - flick, tip, false);
    cv.outline();
    // Ký hiệu giận dỗi đỏ.
    let s = cv.s;
    let t = (s / 3).max(1);
    let (x, y) = cv.map(13, -3, false);
    let red = 0xFFE8_3A3A;
    for (dx, dy) in [(0, 0), (s, 0), (0, s), (s, s)] {
        let (cx, cy) = (x + dx, y + dy);
        cv.rect(cx, cy + s / 2 - t / 2, s * 2 / 3, t, red);
        cv.rect(cx + s / 3 - t / 2, cy + s / 6, t, s * 2 / 3, red);
    }
}

/// Lưỡi hồng thè ra liếm (mèo nhìn nghiêng, ví dụ liếm lông mèo con).
pub fn tongue_side(cv: &mut Canvas, flip: bool, out: bool) {
    let s = cv.s;
    let (x, y) = spx(cv, 14, 3, s / 2, s / 3, s, flip);
    if out {
        cv.rect(x - 1, y - 1, s + 2, s + 2, OUTLINE);
        cv.rect(x, y, s, s, 0xFFFF_7F9A);
        cv.rect(x + s / 2 - 1, y, (s / 4).max(1), s * 2 / 3, 0xFFD0_5070);
    }
}

/// Chuột đồ chơi nằm cạnh chân (khoe chiến lợi phẩm).
pub fn trophy_mouse(cv: &mut Canvas) {
    let cells = [
        (-4, 9, MOUSE_GRAY),
        (-3, 9, MOUSE_GRAY),
        (-2, 9, MOUSE_GRAY),
        (-3, 8, MOUSE_GRAY),
        (-2, 8, EAR_PINK),
        (-1, 9, NOSE),
        (-5, 9, 0xFFE8_A0B0),
        (-6, 8, 0xFFE8_A0B0),
    ];
    deco(cv, &cells, false, &[], false, false);
    let s = cv.s;
    // Mắt "x_x".
    let (x, y) = cv.map(-2, 9, false);
    let t = (s / 4).max(1);
    cv.line((x, y), (x + s / 2, y + s / 2), EYE, t);
    cv.line((x + s / 2, y), (x, y + s / 2), EYE, t);
}

/// Phụ kiện: 1 vòng cổ, 2 chuông, 3 nơ, 4 kính râm, 5 vương miện. `hat` = đang đội mũ (bỏ nơ/vương miện).
pub fn accessory(cv: &mut Canvas, acc: u8, hat: bool) {
    if acc == 0 || !cv.has_head {
        return;
    }
    let (side, flip, hdy) = cv.head;
    let s = cv.s;
    let t = (s * 2 / 3).max(1);
    if side {
        match acc {
            1 | 2 => {
                let a = spx(cv, 8, 3 + hdy, s / 2, 0, 0, flip);
                let b = spx(cv, 11, 5 + hdy, s / 2, s / 3, 0, flip);
                cv.line(a, b, OUTLINE, t + 2);
                cv.line(a, b, RED, t);
                if acc == 2 {
                    let (x, y) = spx(cv, 11, 5 + hdy, 0, s / 2, s + s / 3, flip);
                    cv.rect(x - 1, y - 1, s + s / 3 + 2, s + 2, OUTLINE);
                    cv.rect(x, y, s + s / 3, s, GOLD);
                    cv.rect(x + s / 2, y + s / 2, (s / 3).max(1), s / 2, GOLD_DARK);
                }
            }
            3 if !hat => {
                let c = [(11, -3 + hdy, BOW_PINK), (11, -2 + hdy, BOW_PINK), (12, -2 + hdy, darken(BOW_PINK)), (13, -3 + hdy, BOW_PINK), (13, -2 + hdy, BOW_PINK)];
                deco(cv, &c, flip, &[], false, false);
            }
            4 => {
                let (x, y) = spx(cv, 11, hdy, 0, 0, 2 * s + s / 3, flip);
                cv.rect(x - s / 6, y, 2 * s + s / 3, 2 * s - s / 3, 0xFF20_2028);
                let (hx, hy) = spx(cv, 11, hdy, s / 4, s / 4, (s / 3).max(1), flip);
                cv.rect(hx, hy, (s / 3).max(1), s / 2, 0xFF9A_B0D0);
                let a = spx(cv, 11, hdy, 0, s / 3, 0, flip);
                let b = spx(cv, 9, hdy, 0, s / 2, 0, flip);
                cv.line(a, b, 0xFF20_2028, (s / 3).max(1));
            }
            5 if !hat => {
                let h = -2 + hdy;
                let mut c: Vec<(i32, i32, u32)> = (9..=12).map(|x| (x, h, GOLD)).collect();
                c.push((9, h - 1, GOLD));
                c.push((12, h - 1, GOLD));
                c.push((10, h, RED));
                deco(cv, &c, flip, &[], false, true);
            }
            _ => {}
        }
    } else {
        match acc {
            1 | 2 => {
                let (x, y) = cv.map(3, 5 + hdy, false);
                cv.rect(x, y - t / 2, 8 * s, t + 2, OUTLINE);
                cv.rect(x, y - t / 2 + 1, 8 * s, t, RED);
                if acc == 2 {
                    let (bx, by) = cv.map(7, 5 + hdy, false);
                    let w = s + s / 2;
                    cv.rect(bx - w / 2 - 1, by - 1, w + 2, w + 2, OUTLINE);
                    cv.rect(bx - w / 2, by, w, w, GOLD);
                    cv.rect(bx - w / 2 + 1, by + 1, (s / 3).max(1), (s / 3).max(1), 0xFFFF_F0B0);
                    cv.rect(bx - (s / 3).max(1) / 2, by + w / 2, (s / 3).max(1), w / 2, GOLD_DARK);
                }
            }
            3 if !hat => {
                let h = -3 + hdy;
                let c = [(9, h, BOW_PINK), (9, h + 1, BOW_PINK), (10, h + 1, darken(BOW_PINK)), (11, h, BOW_PINK), (11, h + 1, BOW_PINK)];
                deco(cv, &c, false, &[], false, false);
            }
            4 => {
                let dark = 0xFF20_2028;
                for c in [3, 9] {
                    let (x, y) = cv.map(c, 1 + hdy, false);
                    cv.rect(x - s / 4, y, 2 * s + s / 2, 2 * s - s / 4, dark);
                    cv.rect(x + s / 6, y + s / 4, (s / 3).max(1), s / 2, 0xFF9A_B0D0);
                }
                let (x, y) = cv.map(5, 1 + hdy, false);
                cv.rect(x, y + s / 4, 4 * s, (s / 3).max(1), dark);
            }
            5 if !hat => {
                let h = -1 + hdy;
                let mut c: Vec<(i32, i32, u32)> = (4..=9).map(|x| (x, h, GOLD)).collect();
                for x in [4, 6, 7, 9] {
                    c.push((x, h - 1, GOLD));
                }
                c.push((6, h, RED));
                c.push((7, h, RED));
                deco(cv, &c, false, &[], false, true);
            }
            _ => {}
        }
    }
}
