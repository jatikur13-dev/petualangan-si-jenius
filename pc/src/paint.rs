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
pub const LILAC: u32 = 0xcbb6ff;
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
const SKIES: [(u32, u32, &str); 4] = [
    (0x087cc8, 0x89edf1, include_str!("../assets/sky0.svg")),
    (0x5942b3, 0xff98be, include_str!("../assets/sky1.svg")),
    (0x9c244b, 0xffad61, include_str!("../assets/sky2.svg")),
    (0x141d55, 0xa464db, include_str!("../assets/sky3.svg")),
];
const FLAME: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 48 56"><path d="M25 3Q28 14 37 22Q45 30 44 38Q42 53 24 53Q6 53 4 38Q3 29 11 21Q12 28 17 29Q15 14 25 3Z" fill="#ff6b35" stroke="#13355c" stroke-width="4" stroke-linejoin="round"/><path d="M25 27Q34 35 33 41Q32 49 24 49Q15 49 15 41Q15 37 19 34Q21 38 23 37Q22 32 25 27Z" fill="#ffdd57"/></svg>"##;
const CROWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 60 48"><path d="M8 42L4 14L18 25L30 5L42 25L56 14L52 42Z" fill="#ffdd57" stroke="#13355c" stroke-width="4" stroke-linejoin="round"/><circle cx="30" cy="32" r="5" fill="#ff6b8e"/></svg>"##;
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
    pub fn flame(&self, r: Rect) {
        self.svg("@api", FLAME, 96, 112, r, false)
    }
    pub fn crown(&self, r: Rect) {
        self.svg("@mahkota", CROWN, 120, 96, r, false)
    }
    /// The current sky as a rounded picture behind a question.
    pub fn scene(&self, r: Rect, i: usize) {
        let (top, low, art) = SKIES[i];
        let (w, h) = (r.w * 2., r.h * 2.);
        let full = w * 2. / 3.;
        let art = art.replacen(
            "<svg ",
            &format!("<svg y='{}' width='{w}' height='{full}' ", (h - full) * 0.8),
            1,
        );
        let src = format!("<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}'><defs><linearGradient id='kartu' x2='0' y2='1'><stop stop-color='#{top:06x}'/><stop offset='1' stop-color='#{low:06x}'/></linearGradient><clipPath id='tepi'><rect width='{w}' height='{h}' rx='34'/></clipPath></defs><g clip-path='url(#tepi)'><rect width='{w}' height='{h}' fill='url(#kartu)'/>{art}</g></svg>");
        self.svg(&format!("@kartu{i}-{w}"), &src, w as u16, h as u16, r, true)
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
    pub fn bg(&self, i: usize) {
        let b = self.bounds;
        let (top, low, src) = SKIES[i];
        clear_background(col(top));
        let a = col(top);
        let z = col(low);
        for n in 0..96 {
            let t = n as f32 / 96.;
            draw_rectangle(
                b.x,
                b.y + b.h * t,
                b.w,
                b.h / 96. + 1.,
                Color::new(
                    a.r + (z.r - a.r) * t,
                    a.g + (z.g - a.g) * t,
                    a.b + (z.b - a.b) * t,
                    1.,
                ),
            )
        }
        self.svg(&format!("@sky{i}"), src, 1800, 1200, b, true);
        for n in 0..23 {
            let f = n as f32;
            let x = b.x + ((f * 183.5 + self.t * 3.) % b.w);
            let y = b.y + ((f * 71.) % (b.h * 0.7)) + 9. * (f + self.t).sin();
            star(
                x,
                y,
                4. + 3. * (self.t * 1.8 + f).cos(),
                self.t * 0.4,
                Color::new(1., 1., 0.8, 0.8),
            )
        }
    }
    fn metrics(&self, s: &str, font: &Font, size: f32) -> f32 {
        if javanese(s) {
            s.chars()
                .map(|x| if x >= '\u{a980}' { 0.88 } else { 0.53 })
                .sum::<f32>()
                * size
        } else {
            measure_text(s, Some(font), size as u16, 1.).width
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
                .replace('>', "&gt;");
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
        let m = measure_text(s, Some(font), size as u16, 1.);
        draw_text_ex(
            s,
            x - m.width * 0.5,
            y + m.offset_y * 0.5,
            safe_params(font, size, c),
        );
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
