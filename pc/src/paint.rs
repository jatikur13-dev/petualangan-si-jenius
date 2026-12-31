use crate::bank::{valid_name, COURSES};
use macroquad::prelude::*;
use serde_json::Value;
use std::{cell::RefCell, collections::HashMap, fs, path::PathBuf};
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
pub const INK: u32 = 0x13355c;
pub const BLUE: u32 = 0x164880;
pub const SUN: u32 = 0xffdd57;
pub const MINT: u32 = 0x6cebc1;
pub const PAPER: u32 = 0xfffcf0;
pub const ICE: u32 = 0xe2f6ff;
pub const ROSE: u32 = 0xff8791;
pub const PINK: u32 = 0xffadcc;
pub const SKY: u32 = 0x99e1ff;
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
    round(grow(mv(r, 0., 5.), 3.), a + 3., col(INK));
    round(grow(r, 3.), a + 3., col(INK));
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
pub const KEYS: [u32; 4] = [0x4fdc9a, 0xff7f8c, 0x62c4ff, 0xffd23f];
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
const WORLDS: [World; 12] = [
    world(0x1f8fe0, 0xd8f4ff, 0x86cfa0, 0x2a8f55, "<path d='M4 28A8 8 0 0 1 9 14 11 11 0 0 1 30 13 8 8 0 0 1 35 28Z'/>"),
    world(0x5a3ed4, 0xd3c6ff, 0x9a84f0, 0x43309f, "<path d='M15 4H25V15H36V25H25V36H15V25H4V15H15Z'/>"),
    world(0x0f9a74, 0xdcf8ba, 0x74d28e, 0x12694a, "<path d='M5 36Q2 8 35 4 38 34 13 32L26 17 5 36Z'/>"),
    world(0x0a86b4, 0xb4f3e8, 0x45c4cc, 0x0a6289, "<path d='M20 2L25 15 38 20 25 25 20 38 15 25 2 20 15 15Z'/>"),
    world(0xe9573a, 0xffe6ad, 0xffa674, 0xa83426, "<path d='M2 19L38 3 28 36 18 25 33 9 13 22Z'/>"),
    world(0x2a4cb8, 0xffcbbb, 0x7f93e0, 0x22377d, "<path d='M4 4H36V27H19L10 37V27H4Z'/>"),
    world(0xa9308f, 0xffcbe4, 0xe486c4, 0x6b2272, "<path d='M14 6L35 2V27A6 5 0 1 1 30 22V10L19 12V32A6 5 0 1 1 14 27Z'/>"),
    world(0x7a3f1a, 0xf7cd7a, 0xbd7a36, 0x4c240e, "<path d='M19 19Q4 17 6 6 17 4 19 19ZM21 19Q36 17 34 6 23 4 21 19ZM19 21Q4 23 6 34 17 36 19 21ZM21 21Q36 23 34 34 23 36 21 21Z'/>"),
    world(0x7d3f74, 0xffc592, 0xc67c8c, 0x54294f, "<path d='M19 2H21V10Q33 14 33 29H7Q7 14 19 10ZM3 31H37V37H3Z'/>"),
    world(0x141850, 0x7a62d6, 0x40399c, 0x100f3d, "<path d='M20 1Q21 19 39 20 21 21 20 39 19 21 1 20 19 19 20 1Z'/>"),
    world(0x27acdd, 0xfff3c4, 0xa6dc72, 0x4f8c2a, "<path d='M20 1L34 15 20 31 6 15ZM19 31H21Q27 35 22 40L19 39Q23 35 19 31Z'/>"),
    world(0xe8397a, 0xffdc75, 0xff9468, 0x9a2257, "<path d='M20 2A13 14 0 0 1 24 30L27 35H13L16 30A13 14 0 0 1 20 2Z'/>"),
];
/// Morning keeps a world's own colours. Later stages lay these skies over it.
const HOURS: [(u32, u32); 3] = [
    (0x5942b3, 0xff98be),
    (0x9c244b, 0xffad61),
    (0x141d55, 0xa464db),
];
const ISLANDS: &str = include_str!("../assets/pulau.txt");
pub const ICONS: [&str; 8] = [
    "jam", "kilat", "hati", "kura", "kelinci", "roket", "stik", "ketik",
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
    let deep = mix(near, INK, 0.3);
    let sun = if stage == 3 || i == 9 {
        0xfff6d8
    } else {
        mix(low, SNOW, 0.6)
    };
    format!("<circle cx='610' cy='345' r='92' fill='#{sun:06x}' opacity='.55'/><circle cx='610' cy='345' r='66' fill='#{sun:06x}' opacity='.8'/><path fill='#{haze:06x}' d='M0 430Q90 340 190 400T400 390 610 400 900 360V600H0Z'/><path fill='#{far:06x}' d='M0 480Q150 410 330 465T640 450 900 440V600H0Z'/><g transform='translate(18 322) scale(1.02)'><g id={mark}</g><g transform='translate(640 300) scale(1.22)'><g id={mark}</g><path fill='#{near:06x}' d='M0 470Q120 452 260 494T560 520 900 474V600H0Z'/><path fill='#{deep:06x}' d='M0 552Q220 520 460 556T900 540V600H0Z'/>")
}
const FLAME: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 56"><path d="M25 3Q28 14 37 22Q45 30 44 38Q42 53 24 53Q6 53 4 38Q3 29 11 21Q12 28 17 29Q15 14 25 3Z" fill="#ff6b35" stroke="#13355c" stroke-width="4" stroke-linejoin="round"/><path d="M25 27Q34 35 33 41Q32 49 24 49Q15 49 15 41Q15 37 19 34Q21 38 23 37Q22 32 25 27Z" fill="#ffdd57"/></svg>"##;
const CROWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 48"><path d="M8 42L4 14L18 25L30 5L42 25L56 14L52 42Z" fill="#ffdd57" stroke="#13355c" stroke-width="4" stroke-linejoin="round"/><circle cx="30" cy="32" r="5" fill="#ff6b8e"/></svg>"##;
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
}
fn javanese(s: &str) -> bool {
    s.chars().any(|x| ('\u{a980}'..='\u{a9df}').contains(&x))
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
        // Screen projection in macroquad already flips Y for the window target.
        set_camera(&Camera2D {
            target: self.bounds.center(),
            zoom: vec2(2. / self.bounds.w, 2. / self.bounds.h),
            ..Default::default()
        });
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
            self.svg(&format!("{name}-{key}"), s, 900, 540, r, false)
        }
    }
    /// Crib for the Javanese script chapter: letters, stacked letters and marks.
    pub fn crib(&self, r: Rect) {
        let mut s = String::from("<svg xmlns='http://www.w3.org/2000/svg' width='1224' height='216' text-anchor='middle' font-family='Noto Sans Javanese' fill='#17375e'>");
        // One tint per five letters, the way hanacaraka is recited.
        for (k, c) in ["dff1ff", "ffeec4", "d9f6e6", "ffe1e6"].iter().enumerate() {
            let x = 124 + k * 273;
            s += &format!("<rect x='{x}' y='7' width='267' height='127' rx='14' fill='#{c}'/>")
        }
        let mut put = |x: f32, y: f32, size: f32, latin: bool, text: &str| {
            let font = if latin {
                "font-family='Lilita One'"
            } else {
                "stroke='#17375e' stroke-width='.5'"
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
        let src = format!("<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 240 210'><ellipse cx='120' cy='180' rx='118' ry='27' fill='#fff' opacity='.38'/><path fill='#e8bd72' d='M18 170Q20 200 120 200T222 170Z'/><ellipse cx='120' cy='171' rx='102' ry='22' fill='#ffe3a3'/><ellipse cx='120' cy='166' rx='88' ry='16' fill='#{grass:06x}'/><g transform='translate(30 34) scale(.9)'><g id={}</g></svg>", group(ISLANDS, i));
        self.svg(&format!("@pulau{i}"), &src, 480, 420, r, false)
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
        let base = 200.;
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
    /// The dark colour of a world, for bars that carry text.
    pub fn deep(i: usize) -> u32 {
        mix(WORLDS[i].near, INK, 0.5)
    }
    /// Falling strips for the result page. `t` counts from the end of the round.
    pub fn confetti(&self, t: f32) {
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
                        color: col([0xffd92b, 0x04dac8, 0xff593d, 0xe68aff][n % 4]),
                    },
                )
            }
        }
    }
    pub fn buddy(&self, r: Rect) {
        // Wings beat in five steps. The eyes close briefly every four seconds.
        let wing = 4 + 5 * ((self.t * 5.).sin() * 2.).round() as i32;
        let blink = self.t % 4. > 3.86;
        let mut art = include_str!("../assets/buddy.svg")
            .replace(
                "class=\"wing leftwing\"",
                &format!("transform=\"rotate({wing} 73 117)\""),
            )
            .replace(
                "class=\"wing rightwing\"",
                &format!("transform=\"rotate({} 167 117)\"", -wing),
            );
        if blink {
            art = art.replace(
                "class=\"eyes\"",
                "transform=\"translate(0 77) scale(1 .06)\"",
            )
        }
        self.svg(
            &format!("@buddy{wing}{blink}"),
            &art,
            600,
            510,
            mv(r, 0., (self.t * 2.6).sin() * 5.),
            false,
        )
    }
    /// `None` is the beach of the title page, `Some(12)` the sea with all islands.
    pub fn bg(&self, place: Option<usize>, stage: usize) {
        let b = self.bounds;
        let world = place.and_then(|i| WORLDS.get(i));
        let (top, low) = match (world, place) {
            (Some(w), _) => {
                let c = w.colours(stage);
                (c[0], c[1])
            }
            (_, Some(_)) => (0x35cfe0, 0x0a78b4),
            _ => (0x087cc8, 0x89edf1),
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
                Color::new(1., 1., 1., 0.2 + 0.12 * (self.t * 0.9 + f).sin()),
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
            measure_text(s.replace('→', "—"), Some(font), size as u16, 1.).width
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
            let w = (self.metrics(s, font, 76.) + 42.).ceil().min(3600.) as u16;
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
