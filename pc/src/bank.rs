use serde_json::Value;
use std::{
    collections::{HashMap, HashSet},
    fs,
    hash::{Hash, Hasher},
    path::{Path, PathBuf},
};

pub const COURSES: [(&str, &str); 12] = [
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
];
pub const MIX: usize = 11;
pub const LISTEN: usize = 6;
pub const JAWA: usize = 7;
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
    split: u64,
}
impl Question {
    pub fn audio(&self) -> Option<&str> {
        self.visual["audio"].as_str()
    }
    pub fn pins(&self) -> bool {
        self.visual["trio"].is_array()
    }
    fn from_line(line: &str, course: usize) -> Result<Self, String> {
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
        Ok(Self {
            id: s("id")?,
            topic: s("topik")?,
            text,
            options,
            correct,
            hints: list("petunjuk")?,
            explain: s("bahasan")?,
            visual,
            chapter: chapter as u8,
            course,
            split: h.finish(),
        })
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
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    if cfg!(test) || source.join("Cargo.toml").exists() && app.join("../.rustc_info.json").exists()
    {
        source
    } else {
        app
    }
}
pub fn audio_path(root: &Path, word: &str) -> PathBuf {
    root.join("audio").join(format!("{word}.wav"))
}
#[derive(Default)]
pub struct Library {
    pub root: PathBuf,
    books: HashMap<(usize, u8), Vec<Question>>,
    bags: HashMap<(usize, u8, u8, u8), Vec<(usize, usize)>>,
    parity: u64,
    recent: std::collections::VecDeque<(String, String)>,
}
fn shuffle<T>(items: &mut [T]) {
    for i in (1..items.len()).rev() {
        let j = macroquad::rand::gen_range(0, i + 1);
        items.swap(i, j)
    }
}
impl Library {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            parity: macroquad::rand::gen_range(0, 2),
            ..Self::default()
        }
    }
    pub fn load(&mut self, c: usize, g: u8) -> Result<(), String> {
        if self.books.contains_key(&(c, g)) {
            return Ok(());
        }
        let file = if c == LISTEN {
            "kata.jsonl".to_string()
        } else {
            format!("kelas-{g}.jsonl")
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
            let q = Question::from_line(line, c).map_err(label)?;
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
        self.books.insert((c, g), rows);
        Ok(())
    }
    pub fn validate(&mut self) -> Result<String, String> {
        let mut report = String::new();
        let mut count = 0;
        for c in 0..MIX {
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
    pub fn next(&mut self, c: usize, g: u8, chapter: u8, seat: u8) -> Result<Question, String> {
        let g = if c == LISTEN { 4 } else { g };
        let key = (c, g, chapter, seat);
        if self.bags.get(&key).is_none_or(|x| x.is_empty()) {
            let mut bag = vec![];
            let books = if c == MIX {
                vec![0, 1, 2, 3, 4, 5, 7, 8, 9, 10]
            } else {
                vec![c]
            };
            for book in books {
                self.load(book, g)?;
                for (i, q) in self.books[&(book, g)].iter().enumerate() {
                    if chapter != 0 && chapter != q.chapter {
                        continue;
                    }
                    if seat != 0 && (q.split & 1) ^ self.parity != u64::from(seat - 1) {
                        continue;
                    }
                    bag.push((book, i));
                }
            }
            if bag.is_empty() {
                return Err("Soal dalam bank ini belum cukup untuk mode yang dipilih.".into());
            }
            shuffle(&mut bag);
            self.bags.insert(key, bag);
        }
        let bag = self.bags.get_mut(&key).unwrap();
        // Keep the two live prompts distinct and space out common question stems.
        let mut best = bag.len() - 1;
        let mut penalty = usize::MAX;
        for (j, &(b, k)) in bag.iter().enumerate().rev().take(80) {
            let row = &self.books[&(b, g)][k];
            let cost = self
                .recent
                .iter()
                .enumerate()
                .map(|(n, (id, s))| {
                    if id == &row.id {
                        1000 + n
                    } else if s == &row.text {
                        1 + n
                    } else {
                        0
                    }
                })
                .sum();
            if cost < penalty {
                best = j;
                penalty = cost;
                if cost == 0 {
                    break;
                }
            }
        }
        let (book, i) = bag.swap_remove(best);
        let mut q = self.books[&(book, g)][i].clone();
        if self.recent.len() >= 10 {
            self.recent.pop_front();
        }
        self.recent.push_back((q.id.clone(), q.text.clone()));
        let answer = q.options[q.correct].clone();
        shuffle(&mut q.options);
        q.correct = q.options.iter().position(|s| s == &answer).unwrap();
        Ok(q)
    }
}
