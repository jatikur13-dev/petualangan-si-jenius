use crate::{
    app::Look,
    bank::{valid_name, COURSES},
};
use macroquad::prelude::*;
use serde_json::Value;
use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    fs,
    path::PathBuf,
};
pub fn col(n: u32) -> Color {
    Color::from_hex(n)
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::new(x, y, w, h)
}
pub fn center(x: f32, y: f32, w: f32, h: f32) -> Rect {
    rect(x - w * 0.5, y - h * 0.5, w, h)
}
pub fn grow(r: Rect, d: f32) -> Rect {
    rect(r.x - d, r.y - d, r.w + d * 2., r.h + d * 2.)
}
pub fn mv(r: Rect, x: f32, y: f32) -> Rect {
    rect(r.x + x, r.y + y, r.w, r.h)
}
pub const INK: u32 = 0x3d4f7c;
pub const BLUE: u32 = 0x4a74b5;
pub const SUN: u32 = 0xffd97d;
pub const MINT: u32 = 0x9fe6c6;
pub const PAPER: u32 = 0xfffdf7;
pub const ICE: u32 = 0xe8f6ff;
pub const ROSE: u32 = 0xffa9a6;
pub const PINK: u32 = 0xffc4d8;
pub const SKY: u32 = 0xaee0fc;
pub const SNOW: u32 = 0xffffff;
pub fn round(r: Rect, a: f32, c: Color) {
    if r.w <= 0. || r.h <= 0. {
        return;
    }
    let a = a.min(r.w * 0.5).min(r.h * 0.5);
    draw_rectangle(r.x + a, r.y, r.w - 2. * a, r.h, c);
    draw_rectangle(r.x, r.y + a, a, r.h - 2. * a, c);
    draw_rectangle(r.x + r.w - a, r.y + a, a, r.h - 2. * a, c);
    for x in [r.x + a, r.x + r.w - a] {
        for y in [r.y + a, r.y + r.h - a] {
            draw_circle(x, y, a, c)
        }
    }
}
/// See-through panel. Its corners are cut row by row, so nothing overlaps.
pub fn veil(r: Rect, a: f32, c: Color) {
    let a = a.min(r.h * 0.5);
    draw_rectangle(r.x, r.y + a, r.w, r.h - 2. * a, c);
    let n = a.ceil();
    for k in 0..n as usize {
        let d = (k as f32 + 0.5) * a / n;
        let cut = a - (a * a - (a - d) * (a - d)).sqrt();
        for y in [r.y + k as f32 * a / n, r.y + r.h - (k + 1) as f32 * a / n] {
            draw_rectangle(r.x + cut, y, r.w - 2. * cut, a / n, c)
        }
    }
}
pub fn panel(r: Rect, c: u32) {
    let a = (r.h * 0.4).min(25.);
    let edge = col(mix(c, INK, 0.3));
    round(grow(mv(r, 0., 3.), 2.), a + 2., edge);
    round(grow(r, 2.), a + 2., edge);
    round(r, a, col(c));
}
pub fn star(x: f32, y: f32, s: f32, rot: f32, color: Color) {
    let mut prev = vec2(x + rot.cos() * s, y + rot.sin() * s);
    for i in 1..=10 {
        let d = if i % 2 == 0 { s } else { s * 0.53 };
        let angle = rot + i as f32 * 0.62831855;
        let to = vec2(x + d * angle.cos(), y + d * angle.sin());
        draw_triangle(vec2(x, y), prev, to, color);
        prev = to;
    }
}
/// A, B, C and D wear the colours of the buttons that answer them.
pub const KEYS: [u32; 4] = [0x92e2b3, 0xffabab, 0x9ad5ff, 0xffdf87];
/// These four letters stand for the face buttons in any text on screen.
pub const PADS: [char; 4] = ['Ⓐ', 'Ⓑ', 'Ⓧ', 'Ⓨ'];
/// Every subject has its own island, sky, far hills, near hills and floating shape.
struct World {
    top: u32,
    low: u32,
    far: u32,
    near: u32,
    shape: &'static str,
}
const fn world(top: u32, low: u32, far: u32, near: u32, shape: &'static str) -> World {
    World {
        top,
        low,
        far,
        near,
        shape,
    }
}
const WORLDS: [World; COURSES.len()] = [
    world(0x8fd3ff, 0xeaf9ff, 0xc4f0c8, 0x8fdba2, "<path d='M4 28A8 8 0 0 1 9 14 11 11 0 0 1 30 13 8 8 0 0 1 35 28Z'/>"),
    world(0xc6bcff, 0xf5f1ff, 0xddd5ff, 0xb9adf7, "<path d='M15 4H25V15H36V25H25V36H15V25H4V15H15Z'/>"),
    world(0xa2ead2, 0xf2fee8, 0xc2f3c6, 0x8adcab, "<path d='M5 36Q2 8 35 4 38 34 13 32L26 17 5 36Z'/>"),
    world(0x93e4ee, 0xedfdfc, 0xb0eee2, 0x78d3d6, "<path d='M20 2L25 15 38 20 25 25 20 38 15 25 2 20 15 15Z'/>"),
    world(0xffc6a6, 0xfff5de, 0xffdab4, 0xffb592, "<path d='M2 19L38 3 28 36 18 25 33 9 13 22Z'/>"),
    world(0xaec8ff, 0xfff1ea, 0xccd9ff, 0x9db3f5, "<path d='M4 4H36V27H19L10 37V27H4Z'/>"),
    world(0xffbfde, 0xfff1f8, 0xffd6e9, 0xf5a9cd, "<path d='M14 6L35 2V27A6 5 0 1 1 30 22V10L19 12V32A6 5 0 1 1 14 27Z'/>"),
    world(0xffdc9f, 0xfff8de, 0xfae0a8, 0xe8bd80, "<path d='M19 19Q4 17 6 6 17 4 19 19ZM21 19Q36 17 34 6 23 4 21 19ZM19 21Q4 23 6 34 17 36 19 21ZM21 21Q36 23 34 34 23 36 21 21Z'/>"),
    world(0xf8c1cd, 0xfff0d9, 0xfad6c0, 0xe6abb8, "<path d='M19 2H21V10Q33 14 33 29H7Q7 14 19 10ZM3 31H37V37H3Z'/>"),
    world(0xa9b2f5, 0xebe2ff, 0xc6c1f8, 0x9b9ee8, "<path d='M20 1Q21 19 39 20 21 21 20 39 19 21 1 20 19 19 20 1Z'/>"),
    world(0xa5e3f9, 0xfffae0, 0xd4f2ac, 0xa7dd89, "<path d='M20 1L34 15 20 31 6 15ZM19 31H21Q27 35 22 40L19 39Q23 35 19 31Z'/>"),
    world(0xffb8c6, 0xfff3cb, 0xffd6b0, 0xfba6b9, "<path d='M20 2A13 14 0 0 1 24 30L27 35H13L16 30A13 14 0 0 1 20 2Z'/>"),
    world(0x8fe0ff, 0xfff0ec, 0xffd0c4, 0xffa084, "<path d='M4 2H9V39H4ZM11 5Q19 1 26 5T38 5V24Q32 28 25 24T11 24Z'/>"),
    world(0xc6f0a2, 0xfcffe4, 0xfcefa0, 0xf2d464, "<path d='M20 13Q25 6 20 0 14 6 17 14 8 16 4 25 13 26 19 18L18 40H22L21 18Q27 26 36 25 32 16 23 14Z'/>"),
    world(0xd2b4ff, 0xeefbff, 0xc2eaff, 0x7cc8f6, "<path d='M11 9L15 13 8 20 15 27 11 31 0 20ZM29 9L40 20 29 31 25 27 32 20 25 13ZM21 6H26L19 34H14Z'/>"),
    world(0xffe680, 0xfffbe4, 0xc6efa0, 0x7ed77a, "<path fill-rule='evenodd' d='M20 2A18 18 0 0 1 20 38 18 18 0 0 1 20 2ZM20 12L28 18 25 27H15L12 18ZM16 4L20 8 24 4ZM37 15L32 18 37 25ZM30 35L28 30 23 37ZM10 35L12 30 17 37ZM3 15L8 18 3 25Z'/>"),
    world(0xffb3ea, 0xfff6e4, 0xb4f0e4, 0x66d6c6, "<path fill-rule='evenodd' d='M2 5Q20 0 38 5V10H35V38H31V10H9V38H5V10H2ZM20 13A10 10 0 0 1 20 33 10 10 0 0 1 20 13ZM20 18A5 5 0 0 0 20 28 5 5 0 0 0 20 18Z'/>"),
    world(0xffbf94, 0xfff6d2, 0xeedaff, 0xcfa6fa, "<path d='M20 37C6 26 2 19 2 13A9 9 0 0 1 20 10 9 9 0 0 1 38 13C38 19 34 26 20 37Z'/>"),
];
/// Morning keeps a world's own colours. Later stages lay these skies over it.
const HOURS: [(u32, u32); 3] = [
    (0xcfc0ff, 0xffe3ee),
    (0xffbfa3, 0xffedc4),
    (0x9aa8f0, 0xe2d8ff),
];
const ISLANDS: &str = include_str!("../assets/pulau.txt");
pub const ICONS: [&str; 11] = [
    "jam", "kilat", "hati", "kura", "kelinci", "roket", "stik", "ketik", "tarung", "bel", "balap",
];
/// One drawing out of a file that lists them as `<g id="...">` groups.
fn group(all: &str, i: usize) -> &str {
    all.split("<g id=").nth(i + 1).unwrap_or("''/>")
}
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    (0..3).fold(0, |all, k| {
        let part = |c: u32| (c >> (16 - 8 * k) & 255) as f32;
        all << 8 | (part(a) + (part(b) - part(a)) * t).round() as u32
    })
}
pub fn clear(n: u32, a: f32) -> Color {
    Color { a, ..col(n) }
}
/// A solid arrow. `turn` counts quarter turns from right: down, left, up.
pub fn arrow(x: f32, y: f32, s: f32, turn: u8, c: Color) {
    let at = |a: f32| {
        let a = (a + turn as f32 * 90.).to_radians();
        vec2(x + s * a.cos(), y + s * a.sin())
    };
    draw_triangle(at(0.), at(120.), at(240.), c)
}
impl World {
    /// Sky top, sky bottom, far hills and near hills at this time of day.
    fn colours(&self, stage: usize) -> [u32; 4] {
        match stage {
            0 => [self.top, self.low, self.far, self.near],
            _ => {
                let (top, low) = HOURS[stage - 1];
                [
                    mix(self.top, top, 0.72),
                    mix(self.low, low, 0.72),
                    mix(self.far, top, 0.55),
                    mix(self.near, top, 0.6),
                ]
            }
        }
    }
}
/// Hills with the landmark of the subject, for a 900 x 600 sky.
fn land(i: usize, stage: usize) -> String {
    let [_, low, far, near] = WORLDS[i].colours(stage);
    let mark = group(ISLANDS, i);
    let haze = mix(far, low, 0.45);
    let deep = mix(near, INK, 0.1);
    let sun = if stage == 3 || i == 9 {
        0xfff6d8
    } else {
        mix(low, SNOW, 0.6)
    };
    format!("<circle cx='610' cy='345' r='92' fill='#{sun:06x}' opacity='.55'/><circle cx='610' cy='345' r='66' fill='#{sun:06x}' opacity='.8'/><path fill='#{haze:06x}' d='M0 430Q90 340 190 400T400 390 610 400 900 360V600H0Z'/><path fill='#{far:06x}' d='M0 480Q150 410 330 465T640 450 900 440V600H0Z'/><g transform='translate(18 322) scale(1.02)'><g id={mark}</g><g transform='translate(640 300) scale(1.22)'><g id={mark}</g><path fill='#{near:06x}' d='M0 470Q120 452 260 494T560 520 900 474V600H0Z'/><path fill='#{deep:06x}' d='M0 552Q220 520 460 556T900 540V600H0Z'/>")
}
const WING: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-12 0 264 204"><path d="M73 117Q19 97 10 67Q-4 121 51 153Z" fill="#4f93c4" stroke="#3d4f7c" stroke-width="6" stroke-linejoin="round"/></svg>"##;
const FLAME: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 56"><path d="M25 3Q28 14 37 22Q45 30 44 38Q42 53 24 53Q6 53 4 38Q3 29 11 21Q12 28 17 29Q15 14 25 3Z" fill="#ffa37a" stroke="#3d4f7c" stroke-width="4" stroke-linejoin="round"/><path d="M25 27Q34 35 33 41Q32 49 24 49Q15 49 15 41Q15 37 19 34Q21 38 23 37Q22 32 25 27Z" fill="#ffe08a"/></svg>"##;
const CROWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 48"><path d="M8 42L4 14L18 25L30 5L42 25L56 14L52 42Z" fill="#ffe08a" stroke="#3d4f7c" stroke-width="4" stroke-linejoin="round"/><circle cx="30" cy="32" r="5" fill="#ff9db4"/></svg>"##;
/// Chess pieces in a 40 x 40 box: pawn, rook, knight, bishop, queen, king.
const MEN: [&str; 6] = [
    "<path d='M15 17H25L27 32H13Z'/><circle cx='20' cy='12' r='7'/>",
    "<path d='M10 5H15V9H18V5H22V9H25V5H30V15L26 18V32H14V18L10 15Z'/>",
    "<path d='M13 32Q12 24 20 18L13 21 8 17Q11 9 18 8L19 3 24 7Q33 13 29 32Z'/><circle cx='18' cy='13' r='1' stroke-width='1.6'/>",
    "<circle cx='20' cy='5' r='2.6'/><path d='M20 8Q30 16 25 25L26 32H14L15 25Q10 16 20 8ZM20 13V20M16.5 16.5H23.5'/>",
    "<path d='M8 11L14 18 16 8 20 16 24 8 26 18 32 11 27 32H13Z'/><circle cx='8' cy='10' r='2'/><circle cx='16' cy='7' r='2'/><circle cx='24' cy='7' r='2'/><circle cx='32' cy='10' r='2'/>",
    "<path d='M20 2V10M16.5 5H23.5M20 10Q24 8 29 12 32 18 26 32H14Q8 18 11 12 16 8 20 10Z'/>",
];
/// Hanacaraka order, as children recite it.
const LETTERS: [(char, &str); 20] = [
    ('ꦲ', "ha"),
    ('ꦤ', "na"),
    ('ꦕ', "ca"),
    ('ꦫ', "ra"),
    ('ꦏ', "ka"),
    ('ꦢ', "da"),
    ('ꦠ', "ta"),
    ('ꦱ', "sa"),
    ('ꦮ', "wa"),
    ('ꦭ', "la"),
    ('ꦥ', "pa"),
    ('ꦝ', "dha"),
    ('ꦗ', "ja"),
    ('ꦪ', "ya"),
    ('ꦚ', "nya"),
    ('ꦩ', "ma"),
    ('ꦒ', "ga"),
    ('ꦧ', "ba"),
    ('ꦛ', "tha"),
    ('ꦔ', "nga"),
];
pub struct Art {
    pub font: Font,
    title: Font,
    opts: resvg::usvg::Options<'static>,
    cache: RefCell<HashMap<String, Texture2D>>,
    pub pepak: Value,
    root: PathBuf,
    diagrams: RefCell<HashMap<String, Value>>,
    pub mouse: Vec2,
    pub down: bool,
    pub t: f32,
    pub bounds: Rect,
    /// Whose buttons the face button letters turn into.
    pub look: Cell<Look>,
    /// The owl over the map: where it is, and the last pins with the time of leaving.
    pub bird: Cell<Vec2>,
    hop: Cell<(usize, usize, Vec2, f32)>,
    ages: Cell<[(usize, f32); 4]>,
}
/// Pixels of the subject map for one degree.
pub const MAP: f32 = 25.6;
fn javanese(s: &str) -> bool {
    s.chars().any(|x| ('\u{a980}'..='\u{a9df}').contains(&x))
}
/// Cuts the empty margin off a 600 x 360 diagram, so small cards draw it as large as they can.
/// Returns the picture and its pixel size.
pub fn trim(s: &str, opts: &resvg::usvg::Options) -> (String, u16, u16) {
    let b = resvg::usvg::Tree::from_str(s, opts).map(|t| t.root().abs_stroke_bounding_box());
    let (x, y, r, d) = b.map_or((0., 0., 600., 360.), |b| {
        let (x, y) = ((b.left() - 8.).max(0.), (b.top() - 8.).max(0.));
        (x, y, (b.right() + 8.).min(600.), (b.bottom() + 8.).min(360.))
    });
    // At most twice as large: one short number should not fill the card.
    let (w, h) = ((r - x).max(300.), (d - y).max(180.));
    let (x, y) = ((x + r - w) / 2., (y + d - h) / 2.);
    let k = (900. / w).min(540. / h);
    let s = s.replacen("viewBox=\"0 0 600 360\"", &format!("viewBox=\"{x} {y} {w} {h}\""), 1);
    (s, (w * k).round() as u16, (h * k).round() as u16)
}
impl Art {
    pub fn new(root: PathBuf) -> Self {
        let mut opts = resvg::usvg::Options::default();
        let bold = include_bytes!("../assets/LilitaOne0.ttf");
        let body = include_bytes!("../assets/Nunito0.ttf");
        for f in [
            include_bytes!("../assets/NotoSansJavanese.ttf").as_slice(),
            bold.as_slice(),
            body.as_slice(),
        ] {
            opts.fontdb_mut().load_font_data(f.to_vec())
        }
        opts.font_family = "Nunito".into();
        Self {
            title: load_ttf_font_from_bytes(bold).unwrap(),
            font: load_ttf_font_from_bytes(body).unwrap(),
            opts,
            cache: RefCell::new(HashMap::new()),
            pepak: serde_json::from_str(include_str!("../assets/pepak.json")).unwrap(),
            root,
            diagrams: RefCell::new(HashMap::new()),
            mouse: Vec2::ZERO,
            down: false,
            t: 0.,
            bounds: rect(0., 0., 1280., 720.),
            look: Cell::new(Look::Xbox),
            bird: Cell::default(),
            hop: Cell::new((0, usize::MAX, Vec2::ZERO, 0.)),
            ages: Cell::new([(usize::MAX, 0.); 4]),
        }
    }
    pub fn frame(&mut self) {
        let scale = (screen_width() / 1280.)
            .min(screen_height() / 720.)
            .max(0.01);
        self.bounds = center(640., 360., screen_width() / scale, screen_height() / scale);
        self.mouse = vec2(
            self.bounds.x + mouse_position().0 / scale,
            self.bounds.y + mouse_position().1 / scale,
        );
        self.down = is_mouse_button_pressed(MouseButton::Left);
        self.t = get_time() as f32;
        self.flat()
    }
    /// The usual flat camera, also after a 3D model.
    pub fn flat(&self) {
        // Screen projection in macroquad already flips Y for the window target.
        set_camera(&Camera2D {
            target: self.bounds.center(),
            zoom: vec2(2. / self.bounds.w, 2. / self.bounds.h),
            ..Default::default()
        });
    }
    /// Seconds since `key` changed in this slot.
    pub fn age(&self, slot: usize, key: usize) -> f32 {
        let mut all = self.ages.get();
        if all[slot].0 != key {
            all[slot] = (key, self.t);
            self.ages.set(all)
        }
        self.t - all[slot].1
    }
    /// A square drawing that may lean and fade. It is rendered once.
    pub fn sprite(&self, key: &str, src: impl Fn() -> String, r: Rect, turn: f32, seen: f32) {
        if !self.cache.borrow().contains_key(key) {
            self.svg(key, &src(), 360, 360, center(-999., 0., 1., 1.), false)
        }
        if let Some(t) = self.cache.borrow().get(key) {
            draw_texture_ex(
                t,
                r.x,
                r.y,
                Color::new(1., 1., 1., seen),
                DrawTextureParams {
                    dest_size: Some(r.size()),
                    rotation: turn,
                    pivot: Some(vec2(r.center().x, r.bottom())),
                    ..Default::default()
                },
            )
        }
    }
    pub fn texture(&self, r: Rect, t: &Texture2D, stretch: bool) {
        let s = (r.w / t.width()).min(r.h / t.height());
        let b = if stretch {
            r
        } else {
            center(r.center().x, r.center().y, t.width() * s, t.height() * s)
        };
        draw_texture_ex(
            t,
            b.x,
            b.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(b.w, b.h)),
                ..Default::default()
            },
        );
    }
    fn svg(&self, key: &str, s: &str, w: u16, h: u16, r: Rect, fill: bool) {
        if !self.cache.borrow().contains_key(key) {
            let Ok(tree) = resvg::usvg::Tree::from_str(s, &self.opts) else {
                return;
            };
            let mut pix = resvg::tiny_skia::Pixmap::new(w.into(), h.into()).unwrap();
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(
                    w as f32 / tree.size().width(),
                    h as f32 / tree.size().height(),
                ),
                &mut pix.as_mut(),
            );
            let mut data = pix.take();
            for px in data.chunks_exact_mut(4) {
                let a = px[3] as u16;
                if a > 0 && a < 255 {
                    for v in &mut px[..3] {
                        *v = (*v as u16 * 255 / a) as u8
                    }
                }
            }
            let mut cache = self.cache.borrow_mut();
            // Full screen pictures are large, so only the current world stays.
            if key.starts_with("latar") {
                cache.retain(|key, _| !key.starts_with("latar") && !key.starts_with("dunia"))
            }
            if cache.len() > 100 {
                cache.retain(|key, _| key.starts_with('@'))
            }
            cache.insert(key.to_string(), Texture2D::from_rgba8(w, h, &data));
        }
        self.texture(r, &self.cache.borrow()[key], fill);
    }
    pub fn picture(&self, key: &str, r: Rect) {
        if !valid_name(key) {
            return;
        }
        if !self.cache.borrow().contains_key(key) {
            if let Ok(data) = fs::read(self.root.join(format!("assets/foto/{key}.jpg"))) {
                if let Ok(img) = Image::from_file_with_format(&data, None) {
                    self.cache
                        .borrow_mut()
                        .insert(key.into(), Texture2D::from_image(&img));
                }
            }
        }
        if let Some(tex) = self.cache.borrow().get(key) {
            self.texture(r, tex, false)
        }
    }
    pub fn diagram(&self, key: &str, course: usize, grade: u8, r: Rect) {
        let name = format!("{}{grade}", COURSES[course].0);
        let mut db = self.diagrams.borrow_mut();
        let set = db.entry(name.clone()).or_insert_with(|| {
            fs::read_to_string(self.root.join(format!("assets/{name}.json")))
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
                .unwrap_or(Value::Null)
        });
        if let Some(s) = set[key].as_str() {
            let id = format!("{name}-{key}");
            if self.cache.borrow().contains_key(&id) {
                return self.svg(&id, s, 0, 0, r, false);
            }
            let (s, w, h) = trim(s, &self.opts);
            self.svg(&id, &s, w, h, r, false)
        }
    }
    /// Crib for the Javanese script chapter: letters, stacked letters and marks.
    pub fn crib(&self, r: Rect) {
        let mut s = String::from("<svg xmlns='http://www.w3.org/2000/svg' width='1224' height='216' text-anchor='middle' font-family='Noto Sans Javanese' fill='#3d4f7c'>");
        // One tint per five letters, the way hanacaraka is recited.
        for (k, c) in ["dff1ff", "ffeec4", "d9f6e6", "ffe1e6"].iter().enumerate() {
            let x = 124 + k * 273;
            s += &format!("<rect x='{x}' y='7' width='267' height='127' rx='14' fill='#{c}'/>")
        }
        let mut put = |x: f32, y: f32, size: f32, latin: bool, text: &str| {
            let font = if latin {
                "font-family='Lilita One'"
            } else {
                "stroke='#3d4f7c' stroke-width='.5'"
            };
            s += &format!("<text x='{x}' y='{y}' font-size='{size}' {font}>{text}</text>")
        };
        for (y, name) in [(58., "Aksara"), (108., "Pasangan"), (179., "Sandhangan")] {
            put(64., y, 19., true, name)
        }
        for (k, (c, name)) in LETTERS.iter().enumerate() {
            let x = 155. + k as f32 * 53. + (k / 5) as f32 * 8.;
            put(x, 25., 19., true, name);
            put(x, 62., 32., false, &c.to_string());
            put(x, 107., 32., false, &format!("◌꧀{c}"))
        }
        let marks = [0, 1].map(|p| self.pepak[p][2].as_array().unwrap());
        // Drawn widths at this size. The first row, a plain letter, is skipped.
        let wide = [34., 41., 54., 35., 67., 35., 35., 48., 47., 43., 36., 44.];
        let mut x = 123.;
        for (row, w) in marks.into_iter().flatten().skip(1).zip(wide) {
            let t = |i: usize| row[i].as_str().unwrap();
            put(x + w / 2., 180., 29., false, t(0));
            put(x + w + 24., 172., 19., true, t(1));
            for (k, word) in t(2).split(' ').enumerate() {
                put(x + w + 24., 187. + 13. * k as f32, 13., true, word)
            }
            x += w + 48.
        }
        s += "</svg>";
        panel(r, PAPER);
        self.svg("@contekan", &s, 2448, 432, r, true)
    }
    pub fn flame(&self, r: Rect) {
        self.svg("@api", FLAME, 96, 112, r, false)
    }
    /// The same flame in any colour, stretched to `r`.
    pub fn fire(&self, r: Rect, c: u32, core: u32) {
        let (key, mut src) = (format!("@api{c:06x}"), String::new());
        if !self.cache.borrow().contains_key(&key) {
            src = FLAME.replace("ffa37a", &format!("{c:06x}"));
            src = src.replace("ffe08a", &format!("{core:06x}"))
        }
        self.svg(&key, &src, 240, 280, r, true)
    }
    /// A flame that nobody has lit yet.
    pub fn ember(&self, r: Rect) {
        let grey = FLAME
            .replace("#ffa37a", "#c3cfea")
            .replace("#ffe08a", "#e4eaf8")
            .replace("#3d4f7c", "#8fa0c8");
        self.svg("@abu", &grey, 96, 112, r, false)
    }
    pub fn chessman(&self, k: usize, white: bool, r: Rect) {
        let fill = if white { "fffdf5" } else { "6f86c4" };
        let src = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 40'><g fill='#{fill}' stroke='#3d4f7c' stroke-width='2.4' stroke-linejoin='round' stroke-linecap='round'>{}<path d='M10 37Q10 31 14 31H26Q30 31 30 37Z'/></g></svg>", MEN[k]);
        self.svg(&format!("@catur{k}{white}"), &src, 120, 120, r, false)
    }
    pub fn crown(&self, r: Rect) {
        self.svg("@mahkota", CROWN, 120, 96, r, false)
    }
    /// A world as a rounded picture behind a question.
    pub fn scene(&self, r: Rect, i: usize, stage: usize) {
        let [top, low, ..] = WORLDS[i].colours(stage);
        let (w, h) = (r.w * 2., r.h * 2.);
        let full = w * 2. / 3.;
        let art = land(i, stage);
        let src = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><defs><linearGradient id='kartu' x2='0' y2='1'><stop stop-color='#{top:06x}'/><stop offset='1' stop-color='#{low:06x}'/></linearGradient><clipPath id='tepi'><rect width='{w}' height='{h}' rx='34'/></clipPath></defs><g clip-path='url(#tepi)'><rect width='{w}' height='{h}' fill='url(#kartu)'/><svg y='{}' width='{w}' height='{full}' viewBox='0 0 900 600'>{art}</svg></g></svg>", (h - full) * 0.8);
        self.svg(
            &format!("dunia{i}-{stage}-{w}"),
            &src,
            w as u16,
            h as u16,
            r,
            true,
        )
    }
    pub fn island(&self, i: usize, r: Rect) {
        let near = WORLDS[i].near;
        let grass = mix(near, KEYS[0], 0.45);
        let src = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 240 210'><ellipse cx='120' cy='180' rx='118' ry='27' fill='#fff' opacity='.38'/><path fill='#f5dcae' d='M18 170Q20 200 120 200T222 170Z'/><ellipse cx='120' cy='171' rx='102' ry='22' fill='#fff2d2'/><ellipse cx='120' cy='166' rx='88' ry='16' fill='#{grass:06x}'/><g transform='translate(30 34) scale(.9)'><g id={}</g></svg>", group(ISLANDS, i));
        self.svg(&format!("@pulau{i}"), &src, 480, 420, r, false)
    }
    /// Indonesia as soft green islands with a beach. `at` is 94.65 E, 6.25 N.
    pub fn nusantara(&self, at: Vec2) {
        let mut path = [String::new(), String::new(), String::new()];
        for (k, (ring, _)) in crate::atlas::shapes().iter().enumerate() {
            let path = &mut path[k % 3];
            for (n, p) in ring.iter().enumerate() {
                let (x, y) = ((p[0] - 94.65) * MAP + 30., (6.25 - p[1]) * MAP + 30.);
                *path += &format!("{}{x:.1} {y:.1}", if n == 0 { 'M' } else { 'L' })
            }
            path.push('Z')
        }
        let all = path.concat();
        let coat = |c: &str, w: f32, dy: f32, o: f32| {
            format!("<path d='{all}' transform='translate(0 {dy})' fill='{c}' stroke='{c}' stroke-width='{w}' stroke-linejoin='round' opacity='{o}'/>")
        };
        let mut src = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 1260 520'>".to_string();
        src += &coat("#fff", 30., 4., 0.25);
        src += &coat("#fff", 17., 4., 0.35);
        src += &coat("#e2c08a", 7., 7., 1.);
        src += &coat("#fff0cc", 7., 0., 1.);
        for (path, c) in path.iter().zip(["#a6e6a4", "#bdeb9f", "#94dfb6"]) {
            src += &format!("<path d='{path}' fill='{c}'/>")
        }
        src += "</svg>";
        let r = rect(at.x - 30., at.y - 30., 1260., 520.);
        self.svg("@nusantara", &src, 2520, 1040, r, false)
    }
    /// The pin that was left, where the owl took off, and when.
    pub fn hop(&self, sel: usize, at: Vec2) -> (usize, Vec2, f32) {
        let (from, to, start, since) = self.hop.get();
        if to == sel {
            return (from, start, since);
        }
        // The first look at the map shows the owl already there.
        let new = if to == usize::MAX {
            (sel, sel, at, -9.)
        } else {
            (to, sel, self.bird.get(), self.t)
        };
        self.hop.set(new);
        (new.0, new.2, new.3)
    }
    /// Only the landmark, for headings.
    pub fn mark(&self, i: usize, r: Rect) {
        let src = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-4 -12 208 164'><g id={}</svg>",
            group(ISLANDS, i)
        );
        self.svg(&format!("@khas{i}"), &src, 208, 164, r, false)
    }
    pub fn icon(&self, name: &str, r: Rect) {
        let i = ICONS.iter().position(|s| *s == name).unwrap();
        let src = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='-6 -8 132 120'><g id={}</svg>",
            group(include_str!("../assets/ikon.txt"), i)
        );
        self.svg(&format!("@ikon{i}"), &src, 264, 240, r, false)
    }
    /// One huge figure. It is drawn once and scaled, so it can grow smoothly.
    pub fn figure(&self, s: &str, x: f32, y: f32, size: f32, c: u32) {
        // Small ones get a smaller master, or shrinking it frays the edges.
        let base = if size < 48. { 48. } else { 200. };
        let m = measure_text(s, Some(&self.title), base as u16, size / base);
        draw_text_ex(
            s,
            x - m.width * 0.5,
            y + m.offset_y * 0.5,
            TextParams {
                font_scale: size / base,
                ..safe_params(&self.title, base, c)
            },
        );
    }
    /// Falling strips for the result page. `t` counts from the end of the round.
    pub fn confetti(&self, t: f32) {
        self.shower(t, [SUN, MINT, ROSE, SKY])
    }
    /// Confetti in the colours of whoever it is for.
    pub fn shower(&self, t: f32, c: [u32; 4]) {
        let b = self.bounds;
        for n in 0..42 {
            let f = n as f32;
            let chance = |k: f32| ((f + 1.) * k).sin().abs() * 437.5 % 1.;
            let s = (t - chance(78.2)) / 2.6;
            if (0. ..1.).contains(&s) {
                draw_rectangle_ex(
                    b.x + b.w * chance(12.9) + 48. * s,
                    b.y - 20. + (b.h + 40.) * s * s,
                    11.,
                    18.,
                    DrawRectangleParams {
                        offset: vec2(0.5, 0.5),
                        rotation: s * 11.3,
                        color: col(c[n % 4]),
                    },
                )
            }
        }
    }
    /// The owl picks a new act every few seconds. Two owls on a screen differ.
    pub fn buddy(&self, r: Rect) {
        let t = self.t / 3.2 + r.x * 0.0137;
        let act = (t.floor() * 12.9898 + r.x).sin().abs() * 4375.;
        self.pose(r, act as usize % 6, t.fract())
    }
    /// Rest, wave, hop, look around, dance or nap. `s` runs from 0 to 1.
    pub fn pose(&self, r: Rect, act: usize, s: f32) {
        use std::f32::consts::{PI, TAU};
        let ease = (s * PI).sin();
        let beat = (s * TAU * 3.).sin();
        let calm = 9. + 9. * (self.t * 2.).sin();
        let mut eyes = if self.t % 4. > 3.86 { 3 } else { 0 };
        // How far each wing is up, turn of the body, height above the ground and stretch.
        let (left, right, turn, lift, tall) = match act {
            1 => (calm, (58. + 20. * beat) * ease, 0.07 * ease, 0., 1.),
            2 => {
                let k = (s * 2.).fract();
                let up = 4. * k * (1. - k);
                let flat = 0.12 * (1. - up).powi(4);
                (76. * up, 76. * up, 0., 0.12 * up, 1. - flat)
            }
            3 => {
                if eyes == 0 {
                    eyes = [0, 1, 1, 0, 2, 2, 0][(s * 7.) as usize % 7]
                }
                (calm, calm, 0.06 * (s * TAU).sin() * ease, 0., 1.)
            }
            4 => (
                (38. + 38. * beat) * ease,
                (38. - 38. * beat) * ease,
                0.15 * beat * ease,
                0.05 * (beat * ease).abs(),
                1.,
            ),
            5 => {
                if (0.12..0.86).contains(&s) {
                    eyes = 3
                }
                (
                    0.,
                    0.,
                    0.05 * ease,
                    0.,
                    1. - 0.05 * ease * (1. + 0.4 * beat),
                )
            }
            _ => (calm, calm, 0., 0., 1. + 0.015 * (self.t * 2.4).sin()),
        };
        // One wing serves both sides, so the whole owl needs five pictures.
        let look = ["", "translate(-8 2)", "translate(8 2)", "scale(0)"][eyes];
        let lids = if eyes == 3 {
            "<path d='M64 80Q84 100 104 80M136 80Q156 100 176 80' fill='none' stroke='#3d4f7c' stroke-width='7' stroke-linecap='round'/></svg>"
        } else {
            "</svg>"
        };
        let body = include_str!("../assets/buddy.svg")
            .replace("class=\"eyes\"", &format!("transform=\"{look}\""))
            .replace("</svg>", lids);
        let key = format!("@buddy{eyes}");
        for (key, art) in [(key.as_str(), body.as_str()), ("@sayap", WING)] {
            if !self.cache.borrow().contains_key(key) {
                self.svg(key, art, 660, 510, center(-999., 0., 1., 1.), false)
            }
        }
        // The feet stay on the edge of `r`, and even the top of a hop stays below its upper one.
        let room = r.w.min(r.h * 600. / 510.);
        let w = room * 0.92;
        let size = vec2(w * (2. - tall), w * 0.773 * tall);
        let at = vec2(
            r.center().x - size.x * 0.5,
            r.center().y + room * 0.425 - size.y - w * lift,
        );
        let mid = at + size * 0.5;
        let part = |key: &str, at: Vec2, rotation: f32, pivot: Vec2, flip_x: bool| {
            draw_texture_ex(
                &self.cache.borrow()[key],
                at.x,
                at.y,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(size),
                    rotation,
                    pivot: Some(pivot),
                    flip_x,
                    ..Default::default()
                },
            )
        };
        for (side, up) in [(-1., left), (1., right)] {
            // The shoulder follows the body before the wing swings around it.
            let arm = vec2(size.x * 0.178 * side, size.y * 0.0735);
            let shoulder = Vec2::from_angle(turn).rotate(arm);
            let swing = turn + side * (70. - up).to_radians();
            part(
                "@sayap",
                at + shoulder - arm,
                swing,
                mid + shoulder,
                side > 0.,
            )
        }
        part(&key, at, turn, mid, false)
    }
    /// `None` is the beach of the title page, a number past the last subject the sea with all islands.
    pub fn bg(&self, place: Option<usize>, stage: usize) {
        let b = self.bounds;
        let world = place.and_then(|i| WORLDS.get(i));
        let (top, low) = match (world, place) {
            (Some(w), _) => {
                let c = w.colours(stage);
                (c[0], c[1])
            }
            (_, Some(_)) => (0xb6f0f4, 0x86cdf0),
            _ => (0x86cff8, 0xe6f9ff),
        };
        clear_background(col(top));
        for n in 0..96 {
            let t = n as f32 / 96.;
            draw_rectangle(
                b.x,
                b.y + b.h * t,
                b.w,
                b.h / 96. + 1.,
                col(mix(top, low, t)),
            )
        }
        match (world, place) {
            (Some(_), Some(i)) => {
                let src = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 900 600' preserveAspectRatio='none'>{}</svg>", land(i, stage));
                self.svg(&format!("latar{i}-{stage}"), &src, 1800, 1200, b, true)
            }
            (_, Some(_)) => {
                for n in 0..46 {
                    let f = n as f32;
                    let y = b.y + (f * 97.3) % b.h;
                    let x = b.x + (f * 211.7 + self.t * (5. + f % 4.)) % (b.w + 60.) - 30.;
                    let c = clear(SNOW, 0.2 + 0.14 * (self.t + f).sin());
                    for k in [-1., 1.] {
                        draw_line(x, y, x + 13. * k, y - 6., 3.5, c)
                    }
                }
                return;
            }
            _ => self.svg(
                "latar",
                include_str!("../assets/sky0.svg"),
                1800,
                1200,
                b,
                true,
            ),
        }
        for n in 0..19 {
            let f = n as f32;
            let x = b.x + ((f * 183.5 + self.t * (3. + f % 3. * 2.)) % (b.w + 60.)) - 30.;
            let y = b.y + ((f * 71.) % (b.h * 0.62)) + 9. * (f + self.t).sin();
            let Some(w) = world else {
                star(
                    x,
                    y,
                    4. + 3. * (self.t * 1.8 + f).cos(),
                    self.t * 0.4,
                    clear(0xffffcc, 0.8),
                );
                continue;
            };
            // The shapes of a subject drift through its sky.
            let i = place.unwrap();
            let key = format!("@hias{i}");
            let s = 15. + 9. * (f * 1.7).sin().abs() * 2.;
            if !self.cache.borrow().contains_key(&key) {
                let src = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 41' fill='#fff'>{}</svg>", w.shape);
                self.svg(&key, &src, 96, 98, center(-999., 0., 1., 1.), true)
            }
            draw_texture_ex(
                &self.cache.borrow()[&key],
                x - s * 0.5,
                y - s * 0.5,
                Color::new(1., 1., 1., 0.5 + 0.2 * (self.t * 0.9 + f).sin()),
                DrawTextureParams {
                    dest_size: Some(vec2(s, s)),
                    rotation: 0.35 * (self.t * 0.5 + f).sin(),
                    ..Default::default()
                },
            )
        }
    }
    fn metrics(&self, s: &str, font: &Font, size: f32) -> f32 {
        if javanese(s) {
            s.chars()
                .map(|x| {
                    if x >= '\u{a980}' || x == '→' {
                        0.88
                    } else {
                        0.53
                    }
                })
                .sum::<f32>()
                * size
        } else {
            let pads = s.chars().filter(|c| PADS.contains(c)).count() as f32;
            let s = s.replace('→', "—").replace(PADS, "");
            measure_text(s, Some(font), size as u16, 1.).width + pads * size * 1.2
        }
    }
    /// Face button A, B, X or Y the way it looks on the stick being talked about.
    pub fn pad(&self, k: usize, x: f32, y: f32, s: f32) {
        let r = s * 0.5;
        draw_circle(x, y, r, col(INK));
        if self.look.get() == Look::Ps {
            let c = col([0x9cc8ff, 0xff9a9a, 0xffb0de, 0x86e8c4][k]);
            let (d, w) = (r * 0.5, r * 0.2);
            match k {
                0 => {
                    draw_line(x - d, y - d, x + d, y + d, w, c);
                    draw_line(x - d, y + d, x + d, y - d, w, c)
                }
                1 => draw_poly_lines(x, y, 32, r * 0.5, 0., w, c),
                2 => draw_rectangle_lines(x - d, y - d, d * 2., d * 2., w * 2., c),
                _ => draw_poly_lines(x, y + r * 0.1, 3, r * 0.56, -90., w, c),
            }
        } else {
            let c = [0x9cf0b4, 0xffa3a0, 0x9cd4ff, 0xffe58f][k];
            self.figure(["A", "B", "X", "Y"][k], x, y, s * 0.7, c)
        }
    }
    fn line(&self, s: &str, x: f32, y: f32, size: f32, c: u32, font: &Font) {
        if s.is_empty() {
            return;
        }
        if javanese(s) {
            let text = s
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('→', "—<tspan dx='-22'>›</tspan>");
            let w = (self.metrics(s, font, 76.) + 90.).ceil().min(3600.) as u16;
            let src=format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='168'><text x='50%' y='100' font-size='76' text-anchor='middle' font-family='Noto Sans Javanese,Nunito' fill='#{c:06x}'>{text}</text></svg>");
            self.svg(
                &format!("j{c}{s}"),
                &src,
                w,
                168,
                center(x, y, w as f32 * size / 76., 168. * size / 76.),
                false,
            );
            return;
        }
        if let Some(at) = s.find(PADS) {
            // Words and button pictures share one line.
            let mark = s[at..].chars().next().unwrap();
            let (before, after) = (&s[..at], &s[at + mark.len_utf8()..]);
            let part = |s: &str| {
                if s.is_empty() {
                    0.
                } else {
                    self.metrics(s, font, size)
                }
            };
            let left = x - self.metrics(s, font, size) * 0.5;
            let (one, two) = (part(before), size * 1.2);
            self.line(before, left + one * 0.5, y, size, c, font);
            let k = PADS.iter().position(|&p| p == mark).unwrap();
            self.pad(k, left + one + two * 0.5, y, size * 1.1);
            self.line(
                after,
                left + one + two + part(after) * 0.5,
                y,
                size,
                c,
                font,
            );
            return;
        }
        // No font here has an arrow, so a dash gets a drawn head.
        let text = s.replace('→', "—");
        let measure = |s: &str| measure_text(s, Some(font), size as u16, 1.);
        let m = measure(&text);
        let left = x - m.width * 0.5;
        let base = y + m.offset_y * 0.5;
        draw_text_ex(&text, left, base, safe_params(font, size, c));
        for (k, _) in s.match_indices('→') {
            let dash = measure("—");
            let tip = left + measure(&s[..k].replace('→', "—")).width + dash.width * 0.8;
            let mid = base - dash.offset_y + dash.height * 0.5;
            arrow(tip, mid, size * 0.24, 0, col(c))
        }
    }
    pub fn text(&self, s: &str, r: Rect, max: f32, c: u32, bold: bool) {
        let font = if bold { &self.title } else { &self.font };
        let keys = self.look.get() == Look::Keys && s.contains(PADS);
        let typed = keys.then(|| {
            s.replace("ⒶⒷⓍⓎ", "A B X Y")
                .replace("Ⓐ", "Enter")
                .replace('Ⓑ', "Esc")
        });
        let s = typed.as_deref().unwrap_or(s);
        let top = (self.look.get() == Look::Ps).then(|| s.replace("ⒶⒷⓍⓎ", "ⓎⓍⒷⒶ"));
        let s = top.as_deref().unwrap_or(s);
        let mut size = max.floor();
        let is_j = javanese(s);
        let (lines, step) = loop {
            let mut lines = vec![];
            let mut too_wide = false;
            for paragraph in s.lines() {
                let mut line = String::new();
                for word in paragraph.split_whitespace() {
                    let test = if line.is_empty() {
                        word.to_string()
                    } else {
                        format!("{line} {word}")
                    };
                    if !line.is_empty() && self.metrics(&test, font, size) > r.w {
                        lines.push(line);
                        line = word.to_string()
                    } else {
                        line = test
                    }
                    if self.metrics(&line, font, size) > r.w {
                        too_wide = true
                    }
                }
                lines.push(line)
            }
            let step = size * if is_j { 1.8 } else { 1.13 };
            if size <= 10. || (!too_wide && lines.len() as f32 * step <= r.h + 1.) {
                break (lines, step);
            }
            size -= 1.;
        };
        let y = r.center().y - (lines.len() as f32 - 1.) * step * 0.5;
        for (i, line) in lines.iter().enumerate() {
            self.line(line, r.center().x, y + i as f32 * step, size, c, font)
        }
    }
    pub fn label(&self, s: &str, x: f32, y: f32, w: f32, size: f32, c: u32) {
        self.text(s, center(x, y, w, size * 1.27), size, c, true)
    }
    pub fn button(&self, r: Rect, s: &str, fill: u32, sel: bool, size: f32) -> bool {
        let over = r.contains(self.mouse);
        let r = if over { mv(r, 0., -2.) } else { r };
        if sel {
            round(grow(mv(r, 0., 2.), 8.), 27., col(SUN))
        }
        panel(r, if sel && fill == PAPER { SUN } else { fill });
        self.text(s, grow(r, -5.), size, INK, true);
        over && self.down
    }
}
fn safe_params(font: &Font, size: f32, c: u32) -> TextParams<'_> {
    TextParams {
        font: Some(font),
        font_size: size as u16,
        color: col(c),
        ..Default::default()
    }
}
