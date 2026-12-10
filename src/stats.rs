// Thống kê, cấp độ và nhiệm vụ hằng ngày (lưu trong HKCU qua sys::get/set_setting).

use crate::sys;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stat {
    Feed,
    /// Một giây được vuốt ve.
    Pet,
    Kick,
    Mouse,
    Fish,
    Bug,
    /// Mèo chơi / cụng mũi với nhau.
    Social,
}

const STATS: [(Stat, &str); 7] = [
    (Stat::Feed, "St_feed"),
    (Stat::Pet, "St_pet"),
    (Stat::Kick, "St_kick"),
    (Stat::Mouse, "St_mouse"),
    (Stat::Fish, "St_fish"),
    (Stat::Bug, "St_bug"),
    (Stat::Social, "St_social"),
];

/// Điểm kinh nghiệm cho mỗi lần.
fn xp_of(s: Stat) -> u32 {
    match s {
        Stat::Feed => 10,
        Stat::Pet => 1,
        Stat::Kick => 3,
        Stat::Mouse => 20,
        Stat::Fish => 15,
        Stat::Bug => 12,
        Stat::Social => 8,
    }
}

/// Phụ kiện: (tên, cấp mở khoá).
pub const ACCESSORIES: [(&str, u32); 6] = [
    ("Không đeo gì", 1),
    ("Vòng cổ đỏ", 2),
    ("Chuông vàng", 3),
    ("Nơ hồng", 4),
    ("Kính râm", 5),
    ("Vương miện", 7),
];

/// Mẫu nhiệm vụ: (loại, mục tiêu, mô tả có {n}).
const QUESTS: [(Stat, u32, &str); 8] = [
    (Stat::Feed, 2, "Cho mèo ăn {n} lần"),
    (Stat::Pet, 30, "Vuốt ve mèo {n} giây"),
    (Stat::Kick, 8, "Chơi cuộn len ({n} cú đá)"),
    (Stat::Mouse, 2, "Để mèo bắt {n} con chuột"),
    (Stat::Fish, 1, "Để mèo bắt {n} con cá"),
    (Stat::Bug, 1, "Để mèo bắt {n} con bướm/ruồi"),
    (Stat::Social, 2, "Cho mèo chơi với nhau {n} lần"),
    (Stat::Pet, 60, "Vuốt ve mèo {n} giây"),
];

#[derive(Clone, Copy)]
pub struct Quest {
    pub stat: Stat,
    pub target: u32,
    pub progress: u32,
    tmpl: usize,
}

impl Quest {
    pub fn text(&self) -> String {
        QUESTS[self.tmpl].2.replace("{n}", &self.target.to_string())
    }
    pub fn done(&self) -> bool {
        self.progress >= self.target
    }
}

pub struct Stats {
    counts: [u32; 7],
    pub xp: u32,
    pub day: u32,
    pub quests: Vec<Quest>,
}

/// XP tối thiểu để đạt cấp `level`: 0, 60, 180, 360, 600...
fn need_for(level: u32) -> u32 {
    if level <= 1 {
        0
    } else {
        60 * (level - 1) * level / 2
    }
}

pub fn level(xp: u32) -> u32 {
    let mut lv = 1;
    while lv < 99 && xp >= need_for(lv + 1) {
        lv += 1;
    }
    lv
}

impl Stats {
    pub fn load() -> Stats {
        let mut counts = [0u32; 7];
        for (i, (_, key)) in STATS.iter().enumerate() {
            counts[i] = sys::get_setting(key, 0);
        }
        let mut st = Stats {
            counts,
            xp: sys::get_setting("St_xp", 0),
            day: sys::get_setting("Q_day", 0),
            quests: Vec::new(),
        };
        for i in 0..3 {
            let v = sys::get_setting(&format!("Q{}", i), u32::MAX);
            if v == u32::MAX {
                continue;
            }
            let tmpl = (v >> 16) as usize % QUESTS.len();
            let (stat, target, _) = QUESTS[tmpl];
            st.quests.push(Quest {
                stat,
                target,
                progress: v & 0xFFFF,
                tmpl,
            });
        }
        st
    }

    pub fn save(&self) {
        for (i, (_, key)) in STATS.iter().enumerate() {
            sys::set_setting(key, self.counts[i]);
        }
        sys::set_setting("St_xp", self.xp);
        sys::set_setting("Q_day", self.day);
        for (i, q) in self.quests.iter().enumerate() {
            sys::set_setting(&format!("Q{}", i), ((q.tmpl as u32) << 16) | q.progress.min(0xFFFF));
        }
    }

    pub fn count(&self, s: Stat) -> u32 {
        STATS.iter().position(|(k, _)| *k == s).map_or(0, |i| self.counts[i])
    }

    pub fn level(&self) -> u32 {
        level(self.xp)
    }

    /// Sang ngày mới: chọn 3 nhiệm vụ khác nhau.
    pub fn new_day(&mut self, ymd: u32) {
        if self.day == ymd && self.quests.len() == 3 {
            return;
        }
        self.day = ymd;
        self.quests.clear();
        let mut seed = ymd as u64 * 2_654_435_761 + 12345;
        let mut used = Vec::new();
        while self.quests.len() < 3 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let t = (seed % QUESTS.len() as u64) as usize;
            let stat = QUESTS[t].0;
            if used.contains(&stat) {
                continue;
            }
            used.push(stat);
            self.quests.push(Quest {
                stat,
                target: QUESTS[t].1,
                progress: 0,
                tmpl: t,
            });
        }
        self.save();
    }

    /// Ghi nhận một lần; trả về các câu thông báo (xong nhiệm vụ, lên cấp).
    pub fn add(&mut self, s: Stat) -> Vec<String> {
        let mut msgs = Vec::new();
        if let Some(i) = STATS.iter().position(|(k, _)| *k == s) {
            self.counts[i] = self.counts[i].saturating_add(1);
        }
        let before = self.level();
        self.xp += xp_of(s);
        for q in &mut self.quests {
            if q.stat == s && !q.done() {
                q.progress += 1;
                if q.done() {
                    self.xp += 50;
                    msgs.push(format!("Xong nhiệm vụ: {}! (+50 XP)", q.text()));
                }
            }
        }
        let after = self.level();
        if after > before {
            let unlock: Vec<&str> = ACCESSORIES
                .iter()
                .filter(|(_, lv)| *lv > before && *lv <= after)
                .map(|(n, _)| *n)
                .collect();
            if unlock.is_empty() {
                msgs.push(format!("Mèo lên cấp {}!", after));
            } else {
                msgs.push(format!("Mèo lên cấp {}! Mở khoá: {}", after, unlock.join(", ")));
            }
        }
        // Vuốt ve tính từng giây: lưu thưa thôi.
        if s != Stat::Pet || self.counts[1].is_multiple_of(10) || !msgs.is_empty() {
            self.save();
        }
        msgs
    }

    pub fn summary(&self) -> String {
        let lv = self.level();
        let next = need_for(lv + 1);
        let mut t = format!(
            "Cấp {}  ·  {} / {} XP\n\n\
             THỐNG KÊ\n\
             • Cho ăn: {} lần\n\
             • Được vuốt ve: {} phút {} giây\n\
             • Đá cuộn len: {} cú\n\
             • Bắt chuột: {} con\n\
             • Bắt cá: {} con\n\
             • Bắt bướm/ruồi: {} con\n\
             • Chơi với mèo khác: {} lần\n\n\
             NHIỆM VỤ HÔM NAY\n",
            lv,
            self.xp,
            next,
            self.count(Stat::Feed),
            self.count(Stat::Pet) / 60,
            self.count(Stat::Pet) % 60,
            self.count(Stat::Kick),
            self.count(Stat::Mouse),
            self.count(Stat::Fish),
            self.count(Stat::Bug),
            self.count(Stat::Social),
        );
        for q in &self.quests {
            t += &format!(
                "{} {}  ({}/{})\n",
                if q.done() { "✔" } else { "○" },
                q.text(),
                q.progress.min(q.target),
                q.target
            );
        }
        t += "\nPHỤ KIỆN\n";
        for (name, need) in ACCESSORIES.iter().skip(1) {
            if lv >= *need {
                t += &format!("✔ {}\n", name);
            } else {
                t += &format!("🔒 {} (cấp {})\n", name, need);
            }
        }
        t
    }
}
