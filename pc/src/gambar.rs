//! Pictures for questions that bring none, chosen by the words on the card. They hop with the
//! cursor. `assets/gambar.txt` lists them: words of the question first, then its topic.
use crate::{app::Game, bank::*, paint::*, tokoh::HEROES};
use macroquad::prelude::*;
use std::{collections::HashMap, f32::consts::PI, sync::LazyLock};

struct Album {
    art: Vec<(&'static str, &'static str)>,
    /// A phrase without a picture hides the words in it: "gajah mada" is no elephant.
    words: HashMap<&'static str, Option<usize>>,
    topics: HashMap<&'static str, usize>,
}
static ALBUM: LazyLock<Album> = LazyLock::new(|| {
    let mut album = Album {
        art: vec![],
        words: HashMap::new(),
        topics: HashMap::new(),
    };
    for part in include_str!("../assets/gambar.txt").split("<g id=").skip(1) {
        let (head, body) = part.split_once('>').unwrap();
        let field = |name: &str| {
            let all = head.split_once(name).map_or("", |s| s.1);
            let all = all.split('"').nth(1).unwrap_or("");
            all.split(',').map(str::trim).filter(|s| !s.is_empty())
        };
        let id = head.split('"').nth(1).unwrap();
        let k = (id != "-").then_some(album.art.len());
        album.words.extend(field("kata=").map(|w| (w, k)));
        if let Some(k) = k {
            album.topics.extend(field("topik=").map(|w| (w, k)));
            album.art.push((id, body.rsplit_once("</g>").unwrap().0))
        }
    }
    album
});
/// What to show: one picture for each answer, up to three that the question speaks of, or the
/// one of its topic.
#[derive(Debug, PartialEq)]
pub enum Find {
    Each([usize; 4]),
    Some(Vec<usize>),
    Topic(Vec<usize>),
}
/// These teach words, so the words they quote are the question itself.
const LANGUAGES: [&str; 3] = ["en", "jawa", "id"];
fn words(s: &str) -> Vec<String> {
    let low = s.to_lowercase();
    low.split(|c: char| !c.is_alphanumeric() && c != '-')
        .map(|w| w.trim_matches('-').to_string())
        .filter(|w| !w.is_empty())
        .collect()
}
fn unquoted(s: &str) -> String {
    let mut inside = false;
    s.chars()
        .filter(|c| match c {
            '“' | '‘' => {
                inside = true;
                false
            }
            '”' | '’' => {
                inside = false;
                false
            }
            '"' => {
                inside = !inside;
                false
            }
            _ => !inside,
        })
        .collect()
}
/// The pictures a text speaks of, each once.
fn spot(s: &str) -> Vec<usize> {
    let (text, mut seen, mut at) = (words(s), vec![], 0);
    while at < text.len() {
        let long = (1..=4.min(text.len() - at)).rev();
        let hit = long
            .map(|n| (n, ALBUM.words.get(text[at..at + n].join(" ").as_str())))
            .find(|h| h.1.is_some());
        let (n, k) = hit.map_or((1, None), |(n, k)| (n, k.copied().flatten()));
        seen.extend(k.filter(|k| !seen.contains(k)));
        at += n
    }
    seen
}
pub fn find(q: &Question) -> Option<Find> {
    let album = &*ALBUM;
    let teaches = LANGUAGES.contains(&COURSES[q.course].0);
    if !teaches && q.options.len() == 4 {
        let one = |s: &String| *album.words.get(words(s).join(" ").as_str())?;
        let all: Option<Vec<usize>> = q.options.iter().map(one).collect();
        if let Some(each) = all.and_then(|v| <[usize; 4]>::try_from(v).ok()) {
            return Some(Find::Each(each));
        }
    }
    // A picture that only one answer speaks of would give that answer away.
    let told: Vec<usize> = q.options.iter().flat_map(|o| spot(o)).collect();
    let fair = |k: &usize| told.iter().filter(|t| *t == k).count() != 1;
    let mut seen = spot(&if teaches {
        unquoted(&q.text)
    } else {
        q.text.clone()
    });
    seen.retain(fair);
    seen.truncate(3);
    if seen.is_empty() {
        // Commas part the topics in the album, so it writes them without.
        let topic = q.topic.to_lowercase().replace(',', "");
        let mut all = album.topics.iter();
        let one = all.find(|t| t.0.to_lowercase() == topic)?.1;
        return fair(one).then(|| Find::Topic(vec![*one]));
    }
    Some(Find::Some(seen))
}
/// A friendly animal next to these would look like a hint, or like a joke about a faith.
pub fn wild(q: &Question) -> bool {
    if COURSES[q.course].0 == "religiusitas" {
        return true;
    }
    let all = format!("{} {}", q.text, q.options.join(" ")).to_lowercase();
    let kinds = HEROES.iter().map(|h| h.kind.to_lowercase());
    let any = [
        "hewan", "binatang", "satwa", "burung", "animal", "bird", "gajah", "badak", "harimau",
        "monyet", "elang", "tiger", "monkey", "eagle",
    ];
    kinds.chain(any.map(String::from)).any(|w| all.contains(&w))
}
/// One picture that stands on `foot`, `s` pixels high.
pub fn stamp(a: &Art, k: usize, foot: Vec2, s: f32, flat: f32, turn: f32, seen: f32) {
    let (id, body) = ALBUM.art[k];
    let src =
        || format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>{body}</svg>");
    let size = vec2(s * (2. - flat), s * flat);
    let at = foot - vec2(size.x * 0.5, size.y);
    a.sprite(
        &format!("@gambar-{id}"),
        src,
        rect(at.x, at.y, size.x, size.y),
        turn,
        seen,
    )
}
/// How a picture feels: it pops up, breathes, hops when the cursor moves and cheers or shakes.
fn mood(a: &Art, g: &Game, i: usize, k: usize) -> (f32, f32, f32, f32) {
    let p = &g.player[i];
    let new = ((a.age(2 * i, p.card()) - 0.08 * k as f32) / 0.35).clamp(0., 1.);
    let grow = (new * PI * 0.62).sin() / (PI * 0.62).sin();
    let moved = (a.age(2 * i + 1, p.cursor) - 0.05 * k as f32) / 0.3;
    let mut hop = if (0. ..1.).contains(&moved) && p.moved {
        (moved * PI).sin()
    } else {
        0.
    };
    let mut turn = 0.05 * (a.t * 1.7 + 1.9 * k as f32).sin();
    if p.feedback > 0. {
        if p.chosen == Some(p.q.correct) {
            hop = (a.t * 11. + k as f32).sin().abs()
        } else {
            turn = 0.13 * (a.t * 24.).sin()
        }
    }
    (
        grow,
        hop,
        turn,
        1. + 0.02 * (a.t * 2.6 + k as f32).sin() - 0.05 * hop,
    )
}
/// Everything stays inside `r`: the question above must never be covered.
pub fn draw(a: &Art, g: &Game, i: usize, r: Rect, find: &Find) {
    let p = &g.player[i];
    let glow = |c: Vec2, s: f32, c2: u32| draw_poly(c.x, c.y, 64, s, 0., clear(c2, 0.55));
    match find {
        Find::Some(list) | Find::Topic(list) => {
            let n = list.len() as f32;
            let s = (r.h * 0.72).min(r.w / n * 0.74);
            for (k, &pic) in list.iter().enumerate() {
                let x = r.center().x + (k as f32 - (n - 1.) / 2.) * (r.w / n).min(s * 1.25);
                let foot = vec2(x, r.center().y + s * 0.52);
                glow(vec2(x, r.center().y), s * 0.62, SNOW);
                let (big, hop, turn, flat) = mood(a, g, i, k);
                draw_ellipse(foot.x, foot.y, s * 0.3, s * 0.05, 0., clear(INK, 0.16));
                stamp(
                    a,
                    pic,
                    foot - vec2(0., hop * s * 0.1),
                    s * big,
                    flat,
                    turn,
                    1.,
                )
            }
        }
        Find::Each(each) => {
            let wide = if r.w > r.h * 2. { 4 } else { 2 };
            let cell = vec2(r.w / wide as f32, r.h / (4 / wide) as f32);
            for (k, &pic) in each.iter().enumerate() {
                let c = r.point() + cell * vec2((k % wide) as f32 + 0.5, (k / wide) as f32 + 0.5);
                let s = cell.x.min(cell.y) * 0.72;
                let fb = p.feedback > 0.;
                let on = match fb {
                    true => p.q.correct == k,
                    false => p.cursor == k && (p.moved || !g.direct(i)),
                };
                let gone = p.hidden.contains(&k) || fb && !on;
                let (big, hop, turn, flat) = mood(a, g, i, k);
                let (hop, turn) = if on { (hop, turn * 1.6) } else { (0., 0.) };
                glow(c, s * 0.64, if on { SUN } else { SNOW });
                let size = s * big * if on { 1.06 } else { 0.86 };
                let foot = c + vec2(0., size * 0.5 - hop * s * 0.06);
                stamp(a, pic, foot, size, flat, turn, if gone { 0.3 } else { 1. });
                let tag = c + vec2(-s * 0.62, -s * 0.44);
                let t = (cell.y * 0.2).clamp(20., 30.);
                round(center(tag.x, tag.y, t, t), t * 0.3, col(KEYS[k]));
                a.label(["A", "B", "C", "D"][k], tag.x, tag.y - 1., t, t * 0.76, INK)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ask(course: &str, topic: &str, text: &str, options: [&str; 4]) -> Option<Find> {
        let mut q = Question::default();
        q.course = COURSES.iter().position(|c| c.0 == course).unwrap();
        (q.topic, q.text) = (topic.into(), text.into());
        q.options = options.map(String::from).into();
        find(&q)
    }
    /// The picture follows the words that are on the card, and a name is not the thing.
    #[test]
    fn gambar_ikut_kata_soal() {
        let id = |s: &str| ALBUM.art.iter().position(|a| a.0 == s).unwrap();
        let none = ["a", "b", "c", "d"];
        let sun = Some(Find::Some(vec![id("matahari")]));
        assert_eq!(ask("ipa", "x", "Matahari terbit dari mana?", none), sun);
        assert_eq!(ask("sejarah", "x", "Siapa Gajah Mada itu?", none), None);
        let told = ["Bulan", "Matahari", "Meja", "Awan putih"];
        assert_eq!(ask("ipa", "x", "Apa itu matahari?", told), None);
        let hero = Some(Find::Topic(vec![id("pahlawan")]));
        assert_eq!(
            ask("sejarah", "Pahlawan Nasional", "Siapa beliau?", none),
            hero
        );
        assert_eq!(ask("en", "x", "Apa arti “matahari” di sini?", none), None);
        let root = ask("math", "x", "Berapa akar pangkat dua dari 49?", none);
        assert_eq!(root, None, "akar tanaman di soal hitungan");
    }
    /// Without its margin a diagram is larger, and nothing of the drawing is cut off.
    #[test]
    fn soal_diagram_dipotong_rapi() {
        use resvg::usvg::{Options, Tree};
        let art = |body: &str| {
            let head = "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 600 360\">";
            let (s, w, h) = crate::paint::trim(&format!("{head}{body}</svg>"), &Options::default());
            let t = Tree::from_str(&s, &Options::default()).unwrap();
            (w, h, t.size(), t.root().abs_stroke_bounding_box())
        };
        let (w, h, size, b) = art("<rect x=\"100\" y=\"90\" width=\"400\" height=\"184\"/>");
        assert_eq!((w, h), (900, 433));
        assert!(b.left() == 8. && b.top() == 8.);
        assert!(b.right() == size.width() - 8. && b.bottom() == size.height() - 8.);
        // A small mark stays at most twice as large, a full picture stays as it was.
        let mark = art("<rect x=\"290\" y=\"170\" width=\"20\" height=\"20\"/>");
        assert_eq!(mark.2.to_int_size().dimensions(), (300, 180));
        let full = art("<rect width=\"600\" height=\"360\"/>");
        assert_eq!(full.2.to_int_size().dimensions(), (600, 360));
    }
    #[test]
    fn semua_gambar_sah() {
        let opts = resvg::usvg::Options::default();
        let mut ids = std::collections::HashSet::new();
        for (id, body) in &ALBUM.art {
            assert!(ids.insert(id), "{id} dua kali");
            let src = format!(
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100'>{body}</svg>"
            );
            assert!(
                resvg::usvg::Tree::from_str(&src, &opts).is_ok(),
                "{id} rusak"
            )
        }
        for w in ALBUM.words.keys() {
            assert_eq!(*w, words(w).join(" "), "kata ini tidak akan pernah cocok")
        }
    }
}
