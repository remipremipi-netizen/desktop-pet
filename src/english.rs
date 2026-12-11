// Học tiếng Anh cùng con vật: thẻ từ mới, đố vui chọn đáp án, nhớ từ đã thuộc.
//
// Danh sách từ: file chữ %LOCALAPPDATA%\DesktopPet\tu-vung.txt (người dùng sửa được)
//   goal | mục tiêu | My goal is to learn 5 words a day.
// Tiến độ: %LOCALAPPDATA%\DesktopPet\tien-do-tieng-anh.txt (mỗi dòng: từ<TAB>mức).

use std::collections::HashMap;

/// Trả lời đúng liên tiếp bao nhiêu lần thì coi là đã thuộc.
pub const LEARNED_STREAK: u8 = 3;

pub const DEFAULT_FILE: &str = "\
# DANH SÁCH TỪ VỰNG CỦA DESKTOP PET
# Mỗi dòng một từ:   từ tiếng Anh | nghĩa tiếng Việt | câu ví dụ (không bắt buộc)
# Dòng bắt đầu bằng # là ghi chú. Thêm/xoá từ tuỳ ý, sửa xong bấm Lưu (Ctrl+S).
# Con vật dạy lần lượt từ trên xuống; trong phần đố vui, từ nào bạn hay sai sẽ được hỏi lại nhiều hơn.

# --- Công việc ---
goal | mục tiêu | My goal is to learn 5 words a day.
deadline | hạn chót | The deadline is Friday.
schedule | lịch trình | Let me check my schedule.
meeting | cuộc họp | The meeting starts at 9.
colleague | đồng nghiệp | She is my colleague.
task | nhiệm vụ, việc cần làm | I have three tasks today.
report | báo cáo | Please send me the report.
manager | người quản lý | My manager is very kind.
salary | tiền lương | He got a higher salary.
office | văn phòng | I work in an office.
busy | bận rộn | I'm busy right now.
finish | hoàn thành | I will finish it today.
focus | tập trung | Focus on one task at a time.
improve | cải thiện | I want to improve my English.
decide | quyết định | I can't decide.
explain | giải thích | Can you explain it again?
prepare | chuẩn bị | I need to prepare for the test.
suggest | gợi ý, đề xuất | I suggest we take a break.
agree | đồng ý | I agree with you.
support | hỗ trợ | Thanks for your support.
achieve | đạt được | You can achieve your goal.
experience | kinh nghiệm | He has a lot of experience.
opportunity | cơ hội | Don't miss this opportunity.
skill | kỹ năng | Listening is an important skill.
solve | giải quyết | We solved the problem together.
problem | vấn đề | No problem!
plan | kế hoạch | What's the plan for today?
result | kết quả | The result is great.
effort | nỗ lực | Thanks for your effort.
progress | sự tiến bộ | You made great progress!

# --- Cuộc sống hằng ngày ---
weather | thời tiết | The weather is nice today.
weekend | cuối tuần | Any plans for the weekend?
breakfast | bữa sáng | I had bread for breakfast.
lunch | bữa trưa | Let's have lunch together.
dinner | bữa tối | Dinner is ready!
kitchen | nhà bếp | Mom is in the kitchen.
neighbor | hàng xóm | My neighbor has a cat.
grocery | tạp hoá, đồ thực phẩm | I need to buy groceries.
umbrella | cái ô | Take an umbrella, it's raining.
borrow | mượn | Can I borrow your pen?
lend | cho mượn | Can you lend me some money?
remember | nhớ | Remember to drink water.
forget | quên | Don't forget your keys.
arrive | đến nơi | What time did you arrive?
leave | rời đi | I leave home at 7.
wait | chờ đợi | Please wait a minute.
hurry | vội vàng | Hurry up, we're late!
early | sớm | I wake up early.
late | muộn | Sorry, I'm late.
enough | đủ | That's enough for today.
probably | có lẽ | It will probably rain.
usually | thường thường | I usually walk to work.
sometimes | thỉnh thoảng | Sometimes I cook at home.
always | luôn luôn | She always smiles.
never | không bao giờ | Never give up!
quiet | yên tĩnh | The library is quiet.
noisy | ồn ào | The street is noisy.
cheap | rẻ | This shirt is cheap.
expensive | đắt | That phone is expensive.
comfortable | thoải mái, dễ chịu | This chair is comfortable.

# --- Sức khoẻ và cảm xúc ---
healthy | khoẻ mạnh | Walking keeps you healthy.
tired | mệt | I'm tired but happy.
sleepy | buồn ngủ | I feel sleepy after lunch.
hungry | đói | I'm hungry!
thirsty | khát nước | I'm thirsty, let's get some water.
headache | đau đầu | I have a headache.
relax | thư giãn | Relax for five minutes.
exercise | tập thể dục | I exercise every morning.
habit | thói quen | Reading is a good habit.
patient | kiên nhẫn | Be patient with yourself.
happy | vui vẻ | I'm happy to see you.
excited | hào hứng | I'm excited for tomorrow.
worried | lo lắng | Don't be worried.
nervous | hồi hộp | I'm nervous before the exam.
proud | tự hào | I'm proud of you.
grateful | biết ơn | I'm grateful for today.
confident | tự tin | Be confident when you speak!
lonely | cô đơn | I feel lonely sometimes.
angry | tức giận | Why are you angry?
surprised | ngạc nhiên | I was surprised by the news.

# --- Học tập ---
practice | luyện tập | Practice makes perfect.
mistake | lỗi sai | Everyone makes mistakes.
review | ôn lại | Review the words this week.
understand | hiểu | I don't understand this word.
answer | câu trả lời | Do you know the answer?
question | câu hỏi | Can I ask a question?
example | ví dụ | Can you give me an example?
meaning | ý nghĩa | What's the meaning of this word?
pronounce | phát âm | How do you pronounce it?
spell | đánh vần | How do you spell your name?
useful | hữu ích | This app is useful.
difficult | khó | English is not so difficult.
easy | dễ | This lesson is easy.
knowledge | kiến thức | Books give us knowledge.
curious | tò mò | Cats are curious animals.
explore | khám phá | Let's explore new ideas.
journey | hành trình | Life is a journey.
dream | giấc mơ, ước mơ | Follow your dream.
believe | tin tưởng | I believe in you.
enjoy | tận hưởng, thích | Enjoy your weekend!
";

#[derive(Clone, Debug, PartialEq)]
pub struct Word {
    pub en: String,
    pub vi: String,
    pub ex: String,
}

impl Word {
    /// Thẻ từ: "goal = mục tiêu\nMy goal is ...".
    pub fn card(&self) -> String {
        if self.ex.is_empty() {
            format!("{} = {}", self.en, self.vi)
        } else {
            format!("{} = {}\n{}", self.en, self.vi, self.ex)
        }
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
        let mut it = line.splitn(3, '|').map(str::trim);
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
        assert!(w.len() >= 100, "{}", w.len());
        assert_eq!(w[0].en, "goal");
        assert_eq!(w[0].vi, "mục tiêu");
        assert!(w.iter().all(|x| !x.en.is_empty() && !x.vi.is_empty()));
    }

    #[test]
    fn parse_variants() {
        let w = parse(
            "\u{feff}# x\nhello | xin chào\nbad line\n hi|chào|Hi there! | extra \nHello | trùng\n",
        );
        assert_eq!(w.len(), 2);
        assert_eq!(w[0].ex, "");
        assert_eq!(w[1].ex, "Hi there! | extra");
        assert_eq!(w[1].card(), "hi = chào\nHi there! | extra");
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
