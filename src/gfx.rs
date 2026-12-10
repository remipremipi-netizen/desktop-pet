// Vẽ vector mềm (khử răng cưa) lên bộ đệm ARGB premultiplied: nét, chấm, vòng, cung, phát sáng.
// Không phụ thuộc Windows để có thể vẽ thử / xuất video trên máy khác.

/// Màu dạng 0xRRGGBB.
pub type Rgb = u32;

pub struct Canvas {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
    /// Vùng đã vẽ (x0, y0, x1, y1) trong khung hình này.
    pub dirty: Option<(i32, i32, i32, i32)>,
    /// Dời toàn bộ nét vẽ (rung màn hình khi trúng đòn mạnh).
    pub shake: (f32, f32),
}

#[inline]
fn ch(c: u32, sh: u32) -> f32 {
    ((c >> sh) & 0xFF) as f32
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let m = |sh: u32| ((ch(a, sh) * (1.0 - t) + ch(b, sh) * t) as u32) << sh;
    m(16) | m(8) | m(0)
}

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        Canvas { w, h, px: vec![0; (w.max(1) * h.max(1)) as usize], dirty: None, shake: (0.0, 0.0) }
    }

    /// Xoá vùng đã vẽ lần trước.
    pub fn clear(&mut self) {
        if let Some((x0, y0, x1, y1)) = self.dirty.take() {
            for y in y0.max(0)..y1.min(self.h) {
                let row = (y * self.w) as usize;
                self.px[row + x0.max(0) as usize..row + x1.min(self.w) as usize].fill(0);
            }
        }
    }

    fn touch(&mut self, x0: i32, y0: i32, x1: i32, y1: i32) {
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.w), y1.min(self.h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        self.dirty = Some(match self.dirty {
            None => (x0, y0, x1, y1),
            Some((a, b, c, d)) => (a.min(x0), b.min(y0), c.max(x1), d.max(y1)),
        });
    }

    /// Phủ màu `c` với độ đục `a` (0..1), kiểu chồng thường.
    #[inline]
    fn over(&mut self, i: usize, c: Rgb, a: f32) {
        if a <= 0.004 {
            return;
        }
        let a = a.min(1.0);
        let d = self.px[i];
        let k = 1.0 - a;
        let m = |sh: u32| (((ch(c, sh) * a) + ch(d, sh) * k).min(255.0) as u32) << sh;
        let na = ((a * 255.0) + ch(d, 24) * k).min(255.0) as u32;
        self.px[i] = (na << 24) | m(16) | m(8) | m(0);
    }

    /// Cộng sáng (phát quang).
    #[inline]
    fn add(&mut self, i: usize, c: Rgb, a: f32) {
        if a <= 0.004 {
            return;
        }
        let d = self.px[i];
        let m = |sh: u32| ((ch(c, sh) * a + ch(d, sh)).min(255.0) as u32) << sh;
        let lum = (ch(c, 16).max(ch(c, 8)).max(ch(c, 0))) / 255.0;
        let na = (a * 255.0 * lum + ch(d, 24)).min(255.0) as u32;
        // Giữ premultiplied hợp lệ: kênh màu không vượt alpha.
        let na = na.max(((m(16) >> 16).max(m(8) >> 8).max(m(0))) & 0xFF);
        self.px[i] = (na << 24) | m(16) | m(8) | m(0);
    }

    /// Duyệt các pixel trong hộp, gọi `f(dx, dy) -> độ phủ`.
    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, alpha: f32, glow: bool, f: impl Fn(f32, f32) -> f32) {
        let (sx, sy) = self.shake;
        let bx0 = (x0 + sx).floor() as i32 - 1;
        let by0 = (y0 + sy).floor() as i32 - 1;
        let bx1 = (x1 + sx).ceil() as i32 + 2;
        let by1 = (y1 + sy).ceil() as i32 + 2;
        let (cx0, cy0, cx1, cy1) = (bx0.max(0), by0.max(0), bx1.min(self.w), by1.min(self.h));
        if cx0 >= cx1 || cy0 >= cy1 {
            return;
        }
        self.touch(cx0, cy0, cx1, cy1);
        for y in cy0..cy1 {
            let fy = y as f32 + 0.5 - sy;
            for x in cx0..cx1 {
                let cov = f(x as f32 + 0.5 - sx, fy);
                if cov > 0.0 {
                    let i = (y * self.w + x) as usize;
                    if glow {
                        self.add(i, c, cov * alpha);
                    } else {
                        self.over(i, c, cov * alpha);
                    }
                }
            }
        }
    }

    /// Nét thẳng đầu tròn, dày 2r.
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: Rgb, a: f32) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(1e-4);
        self.fill(x0.min(x1) - r, y0.min(y1) - r, x0.max(x1) + r, y0.max(y1) + r, c, a, false, |px, py| {
            let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
            let (qx, qy) = (x0 + dx * t - px, y0 + dy * t - py);
            (r + 0.5 - (qx * qx + qy * qy).sqrt()).clamp(0.0, 1.0)
        });
    }

    /// Quầng sáng mềm quanh một nét (cộng sáng).
    pub fn glow_line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: Rgb, a: f32) {
        let (dx, dy) = (x1 - x0, y1 - y0);
        let len2 = (dx * dx + dy * dy).max(1e-4);
        self.fill(x0.min(x1) - r, y0.min(y1) - r, x0.max(x1) + r, y0.max(y1) + r, c, a, true, |px, py| {
            let t = (((px - x0) * dx + (py - y0) * dy) / len2).clamp(0.0, 1.0);
            let (qx, qy) = (x0 + dx * t - px, y0 + dy * t - py);
            let d = (qx * qx + qy * qy).sqrt() / r;
            if d >= 1.0 {
                0.0
            } else {
                (1.0 - d) * (1.0 - d)
            }
        });
    }

    pub fn disc(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        self.fill(cx - r, cy - r, cx + r, cy + r, c, a, false, |px, py| {
            let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            (r + 0.5 - d).clamp(0.0, 1.0)
        });
    }

    pub fn glow_disc(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: f32) {
        self.fill(cx - r, cy - r, cx + r, cy + r, c, a, true, |px, py| {
            let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() / r;
            if d >= 1.0 {
                0.0
            } else {
                (1.0 - d) * (1.0 - d)
            }
        });
    }

    /// Vòng tròn rỗng dày `wd`.
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, wd: f32, c: Rgb, a: f32, glow: bool) {
        let o = r + wd;
        self.fill(cx - o, cy - o, cx + o, cy + o, c, a, glow, |px, py| {
            let d = ((px - cx).powi(2) + (py - cy).powi(2)).sqrt();
            (wd * 0.5 + 0.5 - (d - r).abs()).clamp(0.0, 1.0)
        });
    }

    /// Cung (vệt chém): từ góc a0 tới a1 (radian), dày nhất ở giữa, mờ dần ở đuôi a0.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, wd: f32, a0: f32, a1: f32, c: Rgb, a: f32, glow: bool) {
        let o = r + wd;
        let span = a1 - a0;
        if span.abs() < 1e-3 {
            return;
        }
        self.fill(cx - o, cy - o, cx + o, cy + o, c, a, glow, |px, py| {
            let (dx, dy) = (px - cx, py - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let mut ang = dy.atan2(dx);
            // Đưa góc về gần khoảng [a0, a1].
            let mid = a0 + span / 2.0;
            while ang - mid > std::f32::consts::PI {
                ang -= std::f32::consts::TAU;
            }
            while ang - mid < -std::f32::consts::PI {
                ang += std::f32::consts::TAU;
            }
            let t = (ang - a0) / span;
            if !(0.0..=1.0).contains(&t) {
                return 0.0;
            }
            // Đầu vệt (t=1) dày và sáng nhất.
            let w = wd * (0.15 + 0.85 * t);
            (w * 0.5 + 0.5 - (d - r).abs()).clamp(0.0, 1.0) * t.sqrt()
        });
    }

    /// Tam giác đặc (khử răng cưa), không phụ thuộc chiều đỉnh.
    pub fn tri(&mut self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Rgb, alpha: f32) {
        let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
        if area.abs() < 0.05 {
            return;
        }
        let (b, c) = if area < 0.0 { (c, b) } else { (b, c) };
        let edges = [(a, b), (b, c), (c, a)].map(|(p, q)| {
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let l = (dx * dx + dy * dy).sqrt().max(1e-4);
            (p, dx / l, dy / l)
        });
        let x0 = a.0.min(b.0).min(c.0);
        let y0 = a.1.min(b.1).min(c.1);
        let x1 = a.0.max(b.0).max(c.0);
        let y1 = a.1.max(b.1).max(c.1);
        self.fill(x0, y0, x1, y1, col, alpha, false, |px, py| {
            let mut m = f32::MAX;
            for (p, dx, dy) in edges {
                // Khoảng cách có dấu tới cạnh, dương = bên trong.
                let d = (px - p.0) * dy - (py - p.1) * dx;
                m = m.min(-d);
            }
            (m + 0.5).clamp(0.0, 1.0)
        });
    }

    /// Phủ màu cả vùng (nền kết giới).
    pub fn rect(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, a: f32) {
        self.fill(x0, y0, x1, y1, c, a, false, |px, py| {
            if px >= x0 && px <= x1 && py >= y0 && py <= y1 {
                1.0
            } else {
                0.0
            }
        });
    }

    /// Đường gấp khúc (tia sét).
    pub fn polyline(&mut self, pts: &[(f32, f32)], r: f32, core: Rgb, glow: Rgb, a: f32) {
        for w in pts.windows(2) {
            self.glow_line(w[0].0, w[0].1, w[1].0, w[1].1, r * 4.0, glow, 0.5 * a);
        }
        for w in pts.windows(2) {
            self.line(w[0].0, w[0].1, w[1].0, w[1].1, r, core, a);
        }
    }

    /// Chữ pixel 3x5 phóng to `s` lần, có viền tối cho dễ đọc trên mọi nền.
    pub fn text(&mut self, x: f32, y: f32, s: f32, txt: &str, c: Rgb, a: f32) {
        let t = ascii(txt);
        for pass in 0..2 {
            let mut cx = x;
            for chr in t.chars() {
                if chr == ' ' {
                    cx += 3.0 * s;
                    continue;
                }
                let g = glyph(chr);
                for (r, bits) in g.iter().enumerate() {
                    for k in 0..3 {
                        if bits & (4 >> k) != 0 {
                            let px = cx + k as f32 * s;
                            let py = y + r as f32 * s;
                            if pass == 0 {
                                self.rect(px - s * 0.6, py - s * 0.6, px + s * 1.6, py + s * 1.6, 0x101018, 0.85 * a);
                            } else {
                                self.rect(px, py, px + s, py + s, c, a);
                            }
                        }
                    }
                }
                cx += 4.0 * s;
            }
        }
    }

    /// Ô gần như trong suốt để cửa sổ nhận chuột ở vùng này (thân stickman mảnh khó bấm).
    pub fn hit_area(&mut self, x0: f32, y0: f32, x1: f32, y1: f32) {
        let (x0, y0) = ((x0 + self.shake.0) as i32, (y0 + self.shake.1) as i32);
        let (x1, y1) = ((x1 + self.shake.0) as i32, (y1 + self.shake.1) as i32);
        let (x0, y0, x1, y1) = (x0.max(0), y0.max(0), x1.min(self.w), y1.min(self.h));
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        self.touch(x0, y0, x1, y1);
        for y in y0..y1 {
            for x in x0..x1 {
                let i = (y * self.w + x) as usize;
                if self.px[i] == 0 {
                    self.px[i] = 0x0100_0000;
                }
            }
        }
    }
}

pub fn text_width(txt: &str, s: f32) -> f32 {
    ascii(txt).chars().map(|c| if c == ' ' { 3.0 } else { 4.0 }).sum::<f32>() * s - s
}

/// Chữ 3x5.
pub fn glyph(ch: char) -> [u8; 5] {
    match ch.to_ascii_uppercase() {
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 2, 2, 2],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 6, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '!' => [2, 2, 2, 0, 2],
        '%' => [5, 1, 2, 4, 5],
        '-' => [0, 0, 7, 0, 0],
        '+' => [0, 2, 7, 2, 0],
        ':' => [0, 2, 0, 2, 0],
        '.' => [0, 0, 0, 0, 2],
        _ => [0, 0, 0, 0, 0],
    }
}

/// Bỏ dấu tiếng Việt để in bằng phông pixel.
pub fn ascii(s: &str) -> String {
    const MAP: &str = "àáạảãâầấậẩẫăằắặẳẵ:a èéẹẻẽêềếệểễ:e ìíịỉĩ:i òóọỏõôồốộổỗơờớợởỡ:o ùúụủũưừứựửữ:u ỳýỵỷỹ:y đ:d ÀÁẠẢÃÂẦẤẬẨẪĂẰẮẶẲẴ:A ÈÉẸẺẼÊỀẾỆỂỄ:E ÌÍỊỈĨ:I ÒÓỌỎÕÔỒỐỘỔỖƠỜỚỢỞỠ:O ÙÚỤỦŨƯỪỨỰỬỮ:U ỲÝỴỶỸ:Y Đ:D";
    s.chars()
        .map(|c| {
            if c.is_ascii() {
                return c;
            }
            for grp in MAP.split(' ') {
                if let Some((chars, base)) = grp.split_once(':') {
                    if chars.contains(c) {
                        return base.chars().next().unwrap_or(c);
                    }
                }
            }
            c
        })
        .collect()
}
