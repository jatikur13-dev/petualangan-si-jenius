use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    hash::{Hash, Hasher},
    io::Write,
    path::{Path, PathBuf},
};

pub const COURSES: [(&str, &str); 18] = [
    ("geo", "Geografi"),
    ("math", "Matematika"),
    ("ipa", "IPA"),
    ("map", "Peta Buta"),
    ("id", "Bahasa Indonesia"),
    ("en", "Bahasa Inggris"),
    ("listening", "Listening"),
    ("jawa", "Bahasa Jawa"),
    ("sejarah", "Sejarah"),
    ("umum", "Pengetahuan Umum"),
    ("daily", "Sehari-hari"),
    ("mix", "Campuran"),
    ("pancasila", "Pancasila"),
    ("ipas", "IPAS"),
    ("koding", "Koding"),
    ("pjok", "PJOK"),
    ("musik", "Seni Musik"),
    ("religiusitas", "Religiusitas"),
];
pub const MIX: usize = 11;
pub const LISTEN: usize = 6;
pub const JAWA: usize = 7;
/// Schools teach it from the fifth class on, so the fourth starts with those questions.
const KODING: usize = 14;
/// Most letters of a Tarung question, and how many questions one chapter needs at least.
pub const BRIEF: usize = 60;
/// The same while a kart waits. Its answers are short too.
pub const GLANCE: usize = 44;
const ENOUGH: usize = 60;
/// Questions weighed against each other for every pick. More would cost a frame.
const SAMPLE: usize = 500;
/// Added to the age of a question that was already asked, so every other one goes first.
const AGAIN: u32 = 1 << 30;
/// "b6" as column and row, both from 0.
pub fn square(s: &str) -> Option<[usize; 2]> {
    match s.as_bytes() {
        [x @ b'a'..=b'h', y @ b'1'..=b'8'] => Some([(x - b'a') as usize, (y - b'1') as usize]),
        _ => None,
    }
}
#[derive(Clone, Debug, Default)]
pub struct Question {
    pub id: String,
    pub topic: String,
    pub text: String,
    pub options: Vec<String>,
    pub correct: usize,
    pub hints: Vec<String>,
    pub explain: String,
    pub visual: Value,
    pub chapter: u8,
    pub course: usize,
    /// Whose file it came from. Its diagram has the same key in every grade.
    pub grade: u8,
    /// What the question teaches. Two questions that share one of these feel the same.
    pub facts: Vec<String>,
    /// Kind of question, or the first three words. Same kind sounds alike.
    kind: String,
    split: u64,
}
impl Question {
    pub fn audio(&self) -> Option<&str> {
        self.visual["audio"].as_str()
    }
    pub fn pins(&self) -> bool {
        self.visual["trio"].is_array()
    }
    /// The chess piece in the question and where it stands: column and row from 0.
    pub fn board(&self) -> Option<(usize, [usize; 2])> {
        if self.topic != "Catur" {
            return None;
        }
        let low = self.text.to_lowercase();
        let men = [
            "bidak", "benteng", "kuda", "gajah", "ratu", "raja", "pion",
        ];
        let man = men.iter().position(|m| low.contains(m))? % 6;
        let at = low.split(|c: char| !c.is_alphanumeric()).find_map(square)?;
        Some((man, at))
    }
    /// Letters to read before the answers. Long answers, several lines and models count as too much.
    pub fn size(&self, most: usize) -> usize {
        let more = self.visual["prompt"].as_str().unwrap_or("");
        let heavy = more.contains('\n')
            || self.visual["peraga"].is_object()
            || self.options.iter().any(|s| s.chars().count() > 15)
            // Nobody studies a picture at full speed.
            || most == GLANCE
                && (self.board().is_some()
                    || ["photo", "diagram", "pin", "trio", "route", "shop"]
                        .iter()
                        .any(|k| !self.visual[k].is_null()));
        self.text.chars().count() + more.chars().count() + if heavy { BRIEF } else { 0 }
    }
    fn from_line(line: &str, course: usize, grade: u8) -> Result<Self, String> {
        let v: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
        let s = |key: &str| {
            v[key]
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(String::from)
                .ok_or(format!("{key} kosong"))
        };
        let list = |key: &str| -> Result<Vec<String>, String> {
            v[key]
                .as_array()
                .ok_or(format!("{key} harus berupa daftar"))?
                .iter()
                .map(|x| {
                    x.as_str()
                        .filter(|s| !s.trim().is_empty())
                        .map(String::from)
                        .ok_or(format!("{key} kosong"))
                })
                .collect()
        };
        let options = list("pilihan")?;
        if options.len() != 4
            || options
                .iter()
                .map(|s| s.trim().to_lowercase())
                .collect::<HashSet<_>>()
                .len()
                != 4
        {
            return Err("Harus ada 4 pilihan berbeda".into());
        }
        let ans = s("jawaban")?;
        let correct = options
            .iter()
            .position(|o| o == &ans)
            .ok_or("Jawaban tidak ada di pilihan")?;
        let visual = v["visual"].clone();
        if course == LISTEN && !visual["audio"].as_str().is_some_and(valid_name) {
            return Err("Nama audio tidak valid".into());
        }
        if !visual["peraga"].is_null() {
            crate::peraga::check(&visual["peraga"])?
        }
        let chapter = v["bab"].as_u64().unwrap_or_default();
        if course == JAWA && !(1..=5).contains(&chapter) {
            return Err("Bab Jawa 1 sampai 5".into());
        }
        let text = s("soal")?;
        let mut h = std::collections::hash_map::DefaultHasher::new();
        text.trim().hash(&mut h);
        // The same task keeps its side even if choices or hints differ across grades.
        if course == LISTEN || visual["trio"].is_array() {
            ans.hash(&mut h);
        } else if let Some(p) = visual["pin"]["name"].as_str() {
            p.hash(&mut h)
        } else {
            visual.hash(&mut h)
        }
        let (id, topic) = (s("id")?, s("topik")?);
        Ok(Self {
            facts: facts(&v, &id, &topic, &text, &ans),
            kind: v["jenis"].as_str().map(String::from).unwrap_or_else(|| {
                text.split_whitespace()
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" ")
            }),
            id,
            topic,
            text,
            options,
            correct,
            hints: list("petunjuk")?,
            explain: s("bahasan")?,
            visual,
            chapter: chapter as u8,
            course,
            grade,
            split: h.finish(),
        })
    }
}
/// Lower case words joined by dashes, without the remark in brackets.
fn slug(s: &str) -> String {
    s.split('(')
        .next()
        .unwrap_or(s)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_lowercase()
}
/// Newer rows name their fact. In older ones each numbered line of the prompt is a fact,
/// and sums or stories that only swap numbers or names count as one.
fn facts(v: &Value, id: &str, topic: &str, text: &str, answer: &str) -> Vec<String> {
    let mut part = id.splitn(3, '/');
    let course = part.next().unwrap_or("");
    let (set, rest) = (part.next().unwrap_or(""), part.next().unwrap_or(""));
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let visual = &v["visual"];
    let prompt = visual["prompt"].as_str().unwrap_or("");
    let lines: Vec<_> = prompt
        .lines()
        .filter_map(|l| l.split_once(". ").filter(|(n, _)| digits(n)))
        .map(|(_, s)| format!("{course}/{}", slug(s)))
        .collect();
    if let Some(f) = v["fakta"].as_str() {
        vec![format!("{course}/{f}")]
    } else if visual["trio"].is_array() || visual["pin"].is_object() {
        vec![format!("{topic}={answer}")]
    } else if !lines.is_empty() {
        lines
    } else if digits(set) && !prompt.is_empty() {
        vec![format!("{course}/{}", slug(prompt))]
    } else if digits(rest) {
        let extra = ["photo", "audio"].map(|k| visual[k].as_str().unwrap_or(""));
        vec![format!("{course}/{}{}", slug(text), extra.concat())]
    } else {
        vec![id.into()]
    }
}
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}
pub fn root() -> PathBuf {
    let app = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf();
    if app.join("bank").is_dir() {
        return app;
    }
    if cfg!(test) {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    }
    // Set by `cargo run`. Read at run time so the released exe holds no build path.
    std::env::var_os("CARGO_MANIFEST_DIR").map_or(app, PathBuf::from)
}
pub fn audio_path(root: &Path, word: &str) -> PathBuf {
    root.join("audio").join(format!("{word}.wav"))
}
#[derive(Default)]
pub struct Library {
    pub root: PathBuf,
    books: HashMap<(usize, u8), Vec<Question>>,
    bags: HashMap<(usize, u8, u8, u8, usize), Vec<(usize, usize)>>,
    parity: u64,
    /// Course, topic and kind of the last forty questions.
    recent: std::collections::VecDeque<(usize, String, String)>,
    /// When each question and each fact was last asked.
    seen: HashMap<String, u32>,
    turn: u32,
    /// The subject that was picked last, in an earlier launch too.
    pub last: Option<usize>,
    /// Questions since the last moving 3D model.
    flat: u32,
    log: Option<fs::File>,
}
pub fn shuffle<T>(items: &mut [T]) {
    for i in (1..items.len()).rev() {
        let j = macroquad::rand::gen_range(0, i + 1);
        items.swap(i, j)
    }
}
impl Library {
    /// Keep the list of asked questions in a file, so the next launch goes on from here.
    /// shortcut: one list per computer, split it when players get their own profiles.
    pub fn remember(&mut self, path: &Path) {
        // One broken letter, as after a dead battery, may not cost the whole list.
        let list = fs::read(path).unwrap_or_default();
        for line in String::from_utf8_lossy(&list).lines() {
            if let Some(key) = line.strip_prefix("pelajaran\t") {
                self.last = COURSES.iter().position(|c| c.0 == key);
                continue;
            }
            self.turn += 1;
            let turn = self.turn;
            self.seen.extend(line.split('\t').map(|k| (k.into(), turn)));
        }
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        self.log = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok();
    }
    pub fn pick(&mut self, course: usize) {
        self.last = Some(course);
        if let Some(f) = &mut self.log {
            let _ = writeln!(f, "pelajaran\t{}", COURSES[course].0);
        }
    }
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            parity: macroquad::rand::gen_range(0, 2),
            ..Self::default()
        }
    }
    pub fn load(&mut self, c: usize, g: u8) -> Result<(), String> {
        self.load_all(&[c], g)
    }
    /// All at once, since the mix would freeze the screen while it opens every subject.
    fn load_all(&mut self, list: &[usize], g: u8) -> Result<(), String> {
        let new = |c: &&usize| !self.books.contains_key(&(**c, g));
        let list: Vec<usize> = list.iter().filter(new).copied().collect();
        let this = &*self;
        let read: Vec<_> = std::thread::scope(|s| {
            let jobs: Vec<_> = list
                .iter()
                .map(|&c| s.spawn(move || this.read(c, g)))
                .collect();
            jobs.into_iter().map(|j| j.join().unwrap()).collect()
        });
        for (c, rows) in list.into_iter().zip(read) {
            self.books.insert((c, g), rows?);
        }
        Ok(())
    }
    fn read(&self, c: usize, g: u8) -> Result<Vec<Question>, String> {
        if !self.root.join("bank").is_dir() {
            return Err("Berkas game belum lengkap. Kalau game dibuka dari dalam ZIP, ekstrak dulu semuanya, lalu buka lagi dari folder hasilnya.".into());
        }
        let file = if c == LISTEN {
            "kata.jsonl".to_string()
        } else {
            format!("kelas-{}.jsonl", if c == KODING { g.max(5) } else { g })
        };
        let rel = format!("bank/{}/{file}", COURSES[c].0);
        let raw = fs::read_to_string(self.root.join(&rel)).map_err(|e| format!("{rel} • {e}"))?;
        let mut rows = vec![];
        let mut ids = HashSet::new();
        for (i, line) in raw.trim_start_matches('\u{feff}').lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let label = |e: String| format!("{rel} baris {} • {e}", i + 1);
            let q = Question::from_line(line, c, g).map_err(label)?;
            if !ids.insert(q.id.clone()) {
                return Err(label(format!("ID ganda {}", q.id)));
            }
            if let Some(word) = q.audio() {
                if !valid_name(word) || !audio_path(&self.root, word).exists() {
                    return Err(label(format!("Audio {word} tidak ditemukan")));
                }
            }
            if let Some(photo) = q.visual["photo"].as_str() {
                if !valid_name(photo)
                    || !self.root.join(format!("assets/foto/{photo}.jpg")).exists()
                {
                    return Err(label(format!("Foto {photo} tidak ditemukan")));
                }
            }
            rows.push(q);
        }
        if rows.is_empty() {
            return Err(format!("Bank {rel} kosong"));
        }
        Ok(rows)
    }
    #[cfg(test)]
    pub fn models(&mut self, c: usize, g: u8) -> Result<Vec<(String, String)>, String> {
        self.load(c, g)?;
        let name = |q: &Question| q.visual["peraga"]["model"].as_str().map(String::from);
        let rows = self.books[&(c, g)].iter();
        Ok(rows
            .filter_map(|q| Some((q.id.clone(), name(q)?)))
            .collect())
    }
    /// A question of the bank that comes with this model.
    pub fn with_model(&mut self, model: &str) -> Option<Question> {
        for g in [5, 4, 6] {
            for c in (0..COURSES.len()).filter(|&c| c != MIX) {
                self.load(c, g).ok()?;
                let mut rows = self.books[&(c, g)].iter();
                if let Some(q) = rows.find(|q| q.visual["peraga"]["model"] == model) {
                    return Some(q.clone());
                }
            }
        }
        None
    }
    pub fn validate(&mut self) -> Result<String, String> {
        let mut report = String::new();
        let mut count = 0;
        for c in (0..COURSES.len()).filter(|&c| c != MIX) {
            for g in 4..=if c == LISTEN { 4 } else { 6 } {
                self.load(c, g)?;
                let rows = &self.books[&(c, g)];
                let diagrams = if [1, 10].contains(&c) {
                    Some(
                        serde_json::from_str::<Value>(
                            &fs::read_to_string(
                                self.root.join(format!("assets/{}{g}.json", COURSES[c].0)),
                            )
                            .map_err(|e| e.to_string())?,
                        )
                        .map_err(|e| e.to_string())?,
                    )
                } else {
                    None
                };
                for q in rows {
                    if let Some(key) = q.visual["diagram"].as_str() {
                        if !diagrams.as_ref().is_some_and(|d| d[key].is_string()) {
                            return Err(format!("Diagram hilang {key}"));
                        }
                    }
                    if let Some(word) = q.audio() {
                        let b =
                            fs::read(audio_path(&self.root, word)).map_err(|e| e.to_string())?;
                        if b.len() < 2048
                            || &b[..4] != b"RIFF"
                            || &b[8..12] != b"WAVE"
                            || b[20..28] != [1, 0, 1, 0, 34, 86, 0, 0]
                            || b[34] != 16
                        {
                            return Err(format!("WAV salah {word}"));
                        }
                    }
                }
                count += rows.len();
                report.push_str(&format!("{c} {} {g} = {}\n", COURSES[c].1, rows.len()));
                self.books.remove(&(c, g));
            }
        }
        Ok(format!("{report}Total {count}"))
    }
    /// `brief` is the most letters of a question, 0 for any. Where a chapter has few of
    /// those it gives the shortest.
    pub fn next(
        &mut self,
        c: usize,
        g: u8,
        chapter: u8,
        seat: u8,
        brief: usize,
    ) -> Result<Question, String> {
        let g = if c == LISTEN { 4 } else { g };
        let key = (c, g, chapter, seat, brief);
        if self.bags.get(&key).is_none_or(|x| x.is_empty()) {
            let mut bag = vec![];
            let books = if c == MIX {
                (0..COURSES.len())
                    .filter(|&c| c != MIX && c != LISTEN)
                    .collect()
            } else {
                vec![c]
            };
            self.load_all(&books, g)?;
            for book in books {
                let mut part = vec![];
                for (i, q) in self.books[&(book, g)].iter().enumerate() {
                    if chapter != 0 && chapter != q.chapter {
                        continue;
                    }
                    if seat != 0 && (q.split & 1) ^ self.parity != u64::from(seat - 1) {
                        continue;
                    }
                    part.push((q.size(brief).max(brief), i));
                }
                if brief > 0 {
                    // The short ones tie, so they stay shuffled.
                    shuffle(&mut part);
                    part.sort_by_key(|p| p.0);
                    let short = part.iter().filter(|p| p.0 == brief).count();
                    // The mix takes the same number from every subject.
                    part.truncate(if c == MIX { ENOUGH } else { short.max(ENOUGH) })
                }
                bag.extend(part.into_iter().map(|p| (book, p.1)));
            }
            if bag.is_empty() {
                return Err("Soal dalam bank ini belum cukup untuk mode yang dipilih.".into());
            }
            shuffle(&mut bag);
            self.bags.insert(key, bag);
        }
        let bag = self.bags.get_mut(&key).unwrap();
        // The mix takes turns between subjects, else the ones with endless sums win.
        let mut turns: Vec<usize> = bag.iter().map(|r| r.0).collect();
        turns.dedup();
        turns.sort_unstable();
        turns.dedup();
        let rested = |b: &usize| !self.recent.iter().rev().take(5).any(|r| r.0 == *b);
        if turns.iter().any(rested) {
            turns.retain(rested)
        }
        let book = turns[macroquad::rand::gen_range(0, turns.len())];
        let rows = &self.books[&(book, g)];
        let age = |s: &String| self.seen.get(s).copied().unwrap_or(0);
        // The bag is shuffled, so any stretch of it is a fair sample of a huge book. From a
        // new place each time, or the ones passed over would fill the stretch.
        let start = macroquad::rand::gen_range(0, bag.len());
        let mut pool: Vec<(u32, usize)> = bag
            .iter()
            .enumerate()
            .cycle()
            .skip(start)
            .take(bag.len())
            .filter(|(_, r)| r.0 == book)
            .take(SAMPLE)
            .map(|(j, r)| {
                let q = &rows[r.1];
                let (old, own) = (q.facts.iter().map(age).max().unwrap_or(0), age(&q.id));
                (if own > 0 { AGAIN + old + own } else { old }, j)
            })
            .collect();
        // Facts nobody met yet come first. After that, the ones left alone the longest.
        shuffle(&mut pool);
        pool.sort_by_key(|p| p.0);
        // One question in four is a moving model while there are unasked ones left.
        let model = |p: &(u32, usize)| rows[bag[p.1].1].visual["peraga"].is_object();
        let new = |p: &(u32, usize)| p.0 < AGAIN && model(p);
        if self.flat >= 3 && pool.iter().any(new) {
            pool.retain(new)
        }
        let fresh = pool.iter().filter(|p| p.0 == 0).count();
        let oldest = (pool.len() / 20).max(1);
        pool.truncate(if fresh > 0 { fresh } else { oldest });
        shuffle(&mut pool);
        // Then space out topics and kinds.
        let best = pool
            .iter()
            .min_by_key(|p| {
                let q = &rows[bag[p.1].1];
                self.recent
                    .iter()
                    .enumerate()
                    .map(|(n, r)| {
                        (n + 1) * (usize::from(r.1 == q.topic) + 2 * usize::from(r.2 == q.kind))
                    })
                    .sum::<usize>()
            })
            .unwrap()
            .1;
        let (book, i) = bag.swap_remove(best);
        let mut q = self.books[&(book, g)][i].clone();
        if self.recent.len() >= 40 {
            self.recent.pop_front();
        }
        self.recent
            .push_back((book, q.topic.clone(), q.kind.clone()));
        self.flat = if q.visual["peraga"].is_object() {
            0
        } else {
            self.flat + 1
        };
        self.turn += 1;
        let keys: Vec<_> = [&q.id].into_iter().chain(&q.facts).cloned().collect();
        if let Some(f) = &mut self.log {
            // A full or locked disk only costs the memory, never the game.
            let _ = writeln!(f, "{}", keys.join("\t"));
        }
        self.seen.extend(keys.into_iter().map(|k| (k, self.turn)));
        let answer = q.options[q.correct].clone();
        shuffle(&mut q.options);
        q.correct = q.options.iter().position(|s| s == &answer).unwrap();
        Ok(q)
    }
}
