// Lịch nhắc do người dùng tự đặt: file chữ %LOCALAPPDATA%\DesktopCat\lich-nhac.txt
//
//   11:30 T2-T6 Đến giờ ăn trưa rồi!
//   15:00 Giải lao 10 phút nào!
//
// Mỗi dòng: GIỜ:PHÚT, (tuỳ chọn) ngày trong tuần, rồi lời nhắc. Dòng bắt đầu bằng # là ghi chú.

pub const DEFAULT_FILE: &str = "\
# LỊCH NHẮC CỦA DESKTOP CAT (MÈO CƯNG)
# Mỗi dòng một lời nhắc:  GIỜ:PHÚT  [ngày]  lời nhắc
#   - Giờ ghi kiểu 24h (14:30) hoặc kiểu AM/PM như đồng hồ máy (2:30 PM, 9:00 AM; SA/CH cũng được).
#   - Ngày (không bắt buộc): T2..T7, CN; khoảng như T2-T6; nhiều ngày như T2,T4,T6.
#     Không ghi ngày = nhắc mọi ngày.
#   - Lời nhắc có chữ \"ăn\" hoặc \"cơm\" thì mèo giơ biển bát cơm, còn lại giơ đồng hồ.
# Dòng bắt đầu bằng # là ghi chú. Sửa xong bấm Lưu (Ctrl+S), app tự cập nhật.

11:30 T2-T6 Đến giờ ăn trưa rồi! Đi ăn thôi~
15:00 T2-T6 Giải lao 10 phút nào!
17:30 T2-T6 Hết giờ làm rồi, về nhà thôi!
";

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub hour: i32,
    pub minute: i32,
    /// Bit i bật = nhắc vào ngày i (0 = Chủ nhật ... 6 = thứ Bảy).
    pub days: u8,
    pub text: String,
}

impl Entry {
    pub fn on_day(&self, wday: i32) -> bool {
        (0..7).contains(&wday) && self.days & (1 << wday) != 0
    }

    /// Lời nhắc về chuyện ăn uống (để chọn biểu tượng bát cơm).
    pub fn is_meal(&self) -> bool {
        let t = self.text.to_lowercase();
        t.contains("ăn") || t.contains("cơm")
    }

    /// Mô tả ngắn cho menu, ví dụ "11:30 (T2-T6) Đến giờ ăn trưa rồi!".
    pub fn label(&self) -> String {
        let days = match self.days {
            0x7F => String::new(),
            0x3E => " (T2-T6)".to_string(),
            d => {
                let names: Vec<&str> = [1, 2, 3, 4, 5, 6, 0]
                    .iter()
                    .filter(|&&i| d & (1 << i) != 0)
                    .map(|&i| DAY_NAMES[i as usize])
                    .collect();
                format!(" ({})", names.join(","))
            }
        };
        let mut text = self.text.clone();
        if text.chars().count() > 40 {
            text = text.chars().take(38).collect::<String>() + "…";
        }
        format!("{:02}:{:02}{} {}", self.hour, self.minute, days, text)
    }
}

const DAY_NAMES: [&str; 7] = ["CN", "T2", "T3", "T4", "T5", "T6", "T7"];

/// "T2".."T7" -> 1..6, "CN" -> 7 (để khoảng T2-CN đi theo thứ tự trong tuần).
fn day_num(s: &str) -> Option<i32> {
    let s = s.trim().to_uppercase();
    if s == "CN" {
        return Some(7);
    }
    let n: i32 = s.strip_prefix('T')?.parse().ok()?;
    (2..=7).contains(&n).then_some(n - 1)
}

/// Phân tích "T2-T6", "T2,T4,CN", "CN"... thành bitmask; None nếu không phải chuỗi ngày.
fn parse_days(tok: &str) -> Option<u8> {
    let mut mask = 0u8;
    for part in tok.split(',') {
        let (a, b) = match part.split_once('-') {
            Some((a, b)) => (day_num(a)?, day_num(b)?),
            None => {
                let d = day_num(part)?;
                (d, d)
            }
        };
        if a > b {
            return None;
        }
        for d in a..=b {
            mask |= 1 << (d % 7);
        }
    }
    (mask != 0).then_some(mask)
}

/// "AM"/"SA" -> Some(false), "PM"/"CH" -> Some(true) (sáng / chiều theo kiểu đồng hồ 12 giờ).
fn meridiem(tok: &str) -> Option<bool> {
    match tok.to_lowercase().replace('.', "").as_str() {
        "am" | "sa" => Some(false),
        "pm" | "ch" => Some(true),
        _ => None,
    }
}

/// Đổi giờ 12h sang 24h: 12 AM = 0 giờ, 12 PM = 12 giờ.
fn to_24h((h, m): (i32, i32), pm: bool) -> Option<(i32, i32)> {
    (1..=12).contains(&h).then_some((h % 12 + if pm { 12 } else { 0 }, m))
}

/// Giờ ở đầu dòng: "14:30", "2:30 PM", "2:30PM", "9h CH"... Trả về (giờ, phút) và phần còn lại.
fn parse_clock(line: &str) -> Option<((i32, i32), &str)> {
    let (tok, rest) = match line.split_once(char::is_whitespace) {
        Some((t, r)) => (t, r.trim_start()),
        None => (line, ""),
    };
    // "2:30PM" dính liền.
    let lower = tok.to_lowercase();
    for suf in ["am", "pm", "a.m.", "p.m.", "sa", "ch"] {
        if lower.len() > suf.len() && lower.ends_with(suf) {
            let num = &tok[..tok.len() - suf.len()];
            if let Some(t) = parse_time(num) {
                return Some((to_24h(t, meridiem(suf)?)?, rest));
            }
        }
    }
    let t = parse_time(tok)?;
    // "2:30 PM" tách rời.
    let (next, after) = match rest.split_once(char::is_whitespace) {
        Some((n, a)) => (n, a.trim_start()),
        None => (rest, ""),
    };
    match meridiem(next) {
        Some(pm) => Some((to_24h(t, pm)?, after)),
        None => Some((t, rest)),
    }
}

fn parse_time(tok: &str) -> Option<(i32, i32)> {
    let (h, m) = tok.split_once([':', 'h', 'H'])?;
    let h: i32 = h.parse().ok()?;
    let m: i32 = if m.is_empty() { 0 } else { m.parse().ok()? };
    ((0..24).contains(&h) && (0..60).contains(&m)).then_some((h, m))
}

pub fn parse(src: &str) -> Vec<Entry> {
    let src = src.trim_start_matches('\u{feff}');
    let mut out = Vec::new();
    for line in src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some(((hour, minute), rest)) = parse_clock(line) else {
            continue;
        };
        let rest = rest.trim();
        let (days, text) = match rest.split_once(char::is_whitespace) {
            Some((first, more)) => match parse_days(first) {
                Some(d) => (d, more.trim()),
                None => (0x7F, rest),
            },
            None => match parse_days(rest) {
                Some(d) => (d, ""),
                None => (0x7F, rest),
            },
        };
        let text = if text.is_empty() {
            "Đến giờ rồi!"
        } else {
            text
        };
        out.push(Entry {
            hour,
            minute,
            days,
            text: text.to_string(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_file_parses() {
        let e = parse(DEFAULT_FILE);
        assert_eq!(e.len(), 3);
        assert_eq!((e[0].hour, e[0].minute), (11, 30));
        assert_eq!(e[0].days, 0b0011_1110);
        assert!(e[0].is_meal());
        assert!(!e[1].is_meal());
        assert!(e[0].on_day(1) && e[0].on_day(5) && !e[0].on_day(6) && !e[0].on_day(0));
    }

    #[test]
    fn variants() {
        let e = parse("\u{feff}7:05 Dậy thôi\n12h T7,CN Ăn trưa\n9:00 T2\n# x\nrác\n25:00 sai\n18:00 CN-T2 sai thứ tự");
        assert_eq!(e.len(), 4);
        assert_eq!((e[0].hour, e[0].minute, e[0].days), (7, 5, 0x7F));
        assert_eq!(e[0].text, "Dậy thôi");
        assert_eq!((e[1].hour, e[1].minute), (12, 0));
        assert_eq!(e[1].days, (1 << 6) | 1);
        assert_eq!(e[2].days, 1 << 1);
        assert_eq!(e[2].text, "Đến giờ rồi!");
        // "CN-T2" không phải khoảng hợp lệ -> coi là một phần lời nhắc.
        assert_eq!(e[3].days, 0x7F);
        assert_eq!(e[3].text, "CN-T2 sai thứ tự");
    }

    #[test]
    fn am_pm() {
        let e = parse("2:30 PM Họp\n12:00 AM Ngủ\n11:30am T2-T6 Ăn\n9:00 CH Về\n12h PM Trưa\n7:15 sa\n13:00 PM sai");
        assert_eq!(e.len(), 6);
        assert_eq!((e[0].hour, e[0].minute), (14, 30));
        assert_eq!(e[0].text, "Họp");
        assert_eq!((e[1].hour, e[1].minute), (0, 0));
        assert_eq!((e[2].hour, e[2].minute, e[2].days), (11, 30, 0x3E));
        assert_eq!(e[2].text, "Ăn");
        assert_eq!(e[3].hour, 21);
        assert_eq!((e[4].hour, e[4].minute), (12, 0));
        assert_eq!((e[5].hour, e[5].minute), (7, 15));
        assert_eq!(e[5].text, "Đến giờ rồi!");
    }

    #[test]
    fn labels() {
        let e = parse("11:30 T2-T6 Ăn trưa\n8:00 T2,T4 Họp\n6:00 Dậy");
        assert_eq!(e[0].label(), "11:30 (T2-T6) Ăn trưa");
        assert_eq!(e[1].label(), "08:00 (T2,T4) Họp");
        assert_eq!(e[2].label(), "06:00 Dậy");
    }
}
