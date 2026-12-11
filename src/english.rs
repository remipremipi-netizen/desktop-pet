// Học tiếng Anh cùng con vật: thẻ từ mới, đố vui chọn đáp án, nhớ từ đã thuộc.
//
// Danh sách từ: file chữ %LOCALAPPDATA%\DesktopPet\tu-vung.txt (người dùng sửa được)
//   goal | mục tiêu | My goal is to learn 5 words a day. | /goul/ (n.)
// Tiến độ: %LOCALAPPDATA%\DesktopPet\tien-do-tieng-anh.txt (mỗi dòng: từ<TAB>mức).

use std::collections::HashMap;

/// Trả lời đúng liên tiếp bao nhiêu lần thì coi là đã thuộc.
pub const LEARNED_STREAK: u8 = 3;

/// Danh sách mặc định: 3000 từ thông dụng, mỗi từ kèm một câu ví dụ.
pub const DEFAULT_FILE: &str = include_str!("tu-vung.txt");

/// Tăng số này khi đổi danh sách mặc định, để app thay file cũ của người dùng.
pub const DEFAULT_VERSION: u32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub en: String,
    pub vi: String,
    pub ex: String,
    /// Phiên âm, loại từ... (hiện cạnh từ trên thẻ), có thể rỗng.
    pub extra: String,
}

impl Word {
    /// Thẻ từ: "goal /goul/ (n.) = mục tiêu\nMy goal is ...".
    pub fn card(&self) -> String {
        let mut s = self.en.clone();
        if !self.extra.is_empty() {
            s += " ";
            s += &self.extra;
        }
        s += " = ";
        s += &self.vi;
        if !self.ex.is_empty() {
            s += "\n";
            s += &self.ex;
        }
        s
    }
}

/// Đọc danh sách từ. Dòng không có dấu `|` (hoặc thiếu nghĩa) bị bỏ qua.
pub fn parse(src: &str) -> Vec<Word> {
    let src = src.trim_start_matches('\u{feff}');
    let mut out: Vec<Word> = Vec::new();
    for line in src.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut it = line.splitn(4, '|').map(str::trim);
        let (Some(en), Some(vi)) = (it.next(), it.next()) else {
            continue;
        };
        if en.is_empty() || vi.is_empty() {
            continue;
        }
        // Trùng từ: giữ dòng đầu tiên.
        if out.iter().any(|w| w.en.eq_ignore_ascii_case(en)) {
            continue;
        }
        out.push(Word {
            en: en.to_string(),
            vi: vi.to_string(),
            ex: it.next().unwrap_or("").to_string(),
            extra: it.next().unwrap_or("").to_string(),
        });
    }
    out
}

/// Mức nhớ của từng từ (khoá = từ tiếng Anh viết thường).
///  0 / không có = chưa học; 1 = đã xem; 2.. = 1 + số lần đúng liên tiếp.
#[derive(Default)]
pub struct Progress {
    pub level: HashMap<String, u8>,
}

impl Progress {
    pub fn parse(src: &str) -> Progress {
        let mut level = HashMap::new();
        for line in src.trim_start_matches('\u{feff}').lines() {
            if let Some((w, l)) = line.split_once('\t') {
                if let Ok(l) = l.trim().parse::<u8>() {
                    level.insert(w.trim().to_lowercase(), l.min(1 + LEARNED_STREAK));
                }
            }
        }
        Progress { level }
    }

    pub fn serialize(&self) -> String {
        let mut keys: Vec<_> = self.level.iter().filter(|(_, &l)| l > 0).collect();
        keys.sort();
        keys.iter()
            .map(|(w, l)| format!("{}\t{}\n", w, l))
            .collect()
    }

    pub fn get(&self, w: &Word) -> u8 {
        *self.level.get(&w.en.to_lowercase()).unwrap_or(&0)
    }

    pub fn learned(&self, w: &Word) -> bool {
        self.get(w) > LEARNED_STREAK
    }

    pub fn mark_seen(&mut self, w: &Word) {
        let l = self.level.entry(w.en.to_lowercase()).or_insert(0);
        *l = (*l).max(1);
    }

    pub fn answer(&mut self, w: &Word, correct: bool) {
        let l = self.level.entry(w.en.to_lowercase()).or_insert(0);
        *l = if correct {
            ((*l).max(1) + 1).min(1 + LEARNED_STREAK)
        } else {
            1
        };
    }

    pub fn count_learned(&self, words: &[Word]) -> usize {
        words.iter().filter(|w| self.learned(w)).count()
    }

    /// Từ sẽ dạy tiếp: từ chưa học đầu tiên; hết thì một từ chưa thuộc; hết nữa thì bất kỳ.
    pub fn next_new(&self, words: &[Word], r: u64) -> Option<usize> {
        if words.is_empty() {
            return None;
        }
        if let Some(i) = words.iter().position(|w| self.get(w) == 0) {
            return Some(i);
        }
        let weak: Vec<usize> = (0..words.len())
            .filter(|&i| !self.learned(&words[i]))
            .collect();
        if !weak.is_empty() {
            return Some(weak[(r % weak.len() as u64) as usize]);
        }
        Some((r % words.len() as u64) as usize)
    }

    /// Từ để đố: ưu tiên từ đã xem mà chưa thuộc (mức càng thấp càng hay được hỏi).
    pub fn pick_quiz(&self, words: &[Word], r: u64) -> Option<usize> {
        if words.is_empty() {
            return None;
        }
        let weight = |w: &Word| -> u64 {
            match self.get(w) {
                0 => 1,
                l if l > LEARNED_STREAK => 1,
                l => 2 + 3 * (1 + LEARNED_STREAK - l) as u64,
            }
        };
        let total: u64 = words.iter().map(weight).sum();
        let mut x = r % total;
        for (i, w) in words.iter().enumerate() {
            let k = weight(w);
            if x < k {
                return Some(i);
            }
            x -= k;
        }
        Some(words.len() - 1)
    }
}

/// Một câu đố chọn đáp án.
pub struct Quiz {
    pub word: usize,
    /// true: hỏi nghĩa tiếng Việt -> chọn từ tiếng Anh; false: ngược lại.
    pub vi_to_en: bool,
    /// Chỉ số các từ làm đáp án (đã xáo), có chứa `word`.
    pub choices: Vec<usize>,
}

impl Quiz {
    /// Tạo câu đố cho từ `word` với tối đa 4 đáp án. `rand` sinh số ngẫu nhiên.
    pub fn new(words: &[Word], word: usize, mut rand: impl FnMut() -> u64) -> Quiz {
        let vi_to_en = rand() % 2 == 0;
        let mut choices = vec![word];
        let want = 4.min(words.len());
        let mut tries = 0;
        while choices.len() < want && tries < 200 {
            tries += 1;
            let c = (rand() % words.len() as u64) as usize;
            // Bỏ đáp án trùng chữ hiển thị để không có hai lựa chọn giống nhau.
            let same = |a: &Word, b: &Word| {
                if vi_to_en {
                    a.en.eq_ignore_ascii_case(&b.en)
                } else {
                    a.vi.to_lowercase() == b.vi.to_lowercase()
                }
            };
            if !choices
                .iter()
                .any(|&k| k == c || same(&words[k], &words[c]))
            {
                choices.push(c);
            }
        }
        for i in (1..choices.len()).rev() {
            let j = (rand() % (i as u64 + 1)) as usize;
            choices.swap(i, j);
        }
        Quiz {
            word,
            vi_to_en,
            choices,
        }
    }

    pub fn question(&self, words: &[Word]) -> String {
        let w = &words[self.word];
        if self.vi_to_en {
            format!("\"{}\" tiếng Anh là gì?", w.vi)
        } else {
            format!("\"{}\" nghĩa là gì?", w.en)
        }
    }

    pub fn choice_text(&self, words: &[Word], i: usize) -> String {
        let w = &words[self.choices[i]];
        if self.vi_to_en {
            w.en.clone()
        } else {
            w.vi.clone()
        }
    }

    pub fn is_correct(&self, i: usize) -> bool {
        self.choices.get(i) == Some(&self.word)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: u64) -> impl FnMut() -> u64 {
        let mut s = seed | 1;
        move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            s
        }
    }

    #[test]
    fn default_file_parses() {
        let w = parse(DEFAULT_FILE);
        assert!(w.len() >= 3000, "{}", w.len());
        assert_eq!(w[0].en, "abandon");
        assert_eq!(w[0].vi, "bỏ, từ bỏ");
        assert_eq!(w[0].extra, "/ə'bændən/ (v.)");
        // Từ nào cũng có nghĩa và câu ví dụ.
        assert!(w
            .iter()
            .all(|x| !x.en.is_empty() && !x.vi.is_empty() && !x.ex.is_empty()));
        // Không trùng từ.
        let mut keys: Vec<String> = w.iter().map(|x| x.en.to_lowercase()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), w.len());
    }

    #[test]
    fn parse_variants() {
        let w = parse(
            "\u{feff}# x\nhello | xin chào\nbad line\n hi|chào|Hi there! | /hai/ (excl.) \nHello | trùng\n",
        );
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].ex, "");
        assert_eq!(w[0].card(), "hello = xin chào");
        assert_eq!(w[1].ex, "Hi there!");
        assert_eq!(w[1].extra, "/hai/ (excl.)");
        assert_eq!(w[1].card(), "hi /hai/ (excl.) = chào\nHi there!");
    }

    #[test]
    fn progress_roundtrip_and_learning() {
        let words = parse(DEFAULT_FILE);
        let mut p = Progress::default();
        assert_eq!(p.next_new(&words, 0), Some(0));
        p.mark_seen(&words[0]);
        assert_eq!(p.next_new(&words, 0), Some(1));
        for _ in 0..LEARNED_STREAK {
            assert!(!p.learned(&words[0]));
            p.answer(&words[0], true);
        }
        assert!(p.learned(&words[0]));
        p.answer(&words[0], false);
        assert!(!p.learned(&words[0]));
        p.answer(&words[1], true);
        let q = Progress::parse(&p.serialize());
        assert_eq!(q.get(&words[0]), 1);
        assert_eq!(q.get(&words[1]), 2);
        assert_eq!(q.count_learned(&words), 0);
    }

    #[test]
    fn quiz_has_unique_choices_with_answer() {
        let words = parse(DEFAULT_FILE);
        let mut r = rng(42);
        let p = Progress::default();
        for _ in 0..500 {
            let i = p.pick_quiz(&words, r()).unwrap();
            let q = Quiz::new(&words, i, &mut r);
            assert_eq!(q.choices.len(), 4);
            assert_eq!(q.choices.iter().filter(|&&c| c == i).count(), 1);
            let texts: Vec<String> = (0..4).map(|k| q.choice_text(&words, k)).collect();
            for a in 0..4 {
                for b in a + 1..4 {
                    assert_ne!(texts[a].to_lowercase(), texts[b].to_lowercase());
                }
            }
            assert_eq!((0..4).filter(|&k| q.is_correct(k)).count(), 1);
        }
    }

    #[test]
    fn small_lists_work() {
        let words = parse("a | một\nb | hai");
        let q = Quiz::new(&words, 1, rng(7));
        assert_eq!(q.choices.len(), 2);
        assert!(parse("").is_empty());
        assert_eq!(Progress::default().pick_quiz(&[], 3), None);
    }

    #[test]
    fn weak_words_asked_more() {
        let words = parse("a | một\nb | hai\nc | ba\nd | bốn");
        let mut p = Progress::default();
        for w in &words {
            for _ in 0..=LEARNED_STREAK {
                p.answer(w, true);
            }
        }
        p.answer(&words[2], false);
        let mut r = rng(1);
        let hits = (0..1000)
            .filter(|_| p.pick_quiz(&words, r()) == Some(2))
            .count();
        assert!(hits > 500, "{}", hits);
    }
}
