//! Native vector maps and a movable 3D compass. Coordinates are east-positive
//! longitude and north-positive latitude, like the Natural Earth source.
use macroquad::prelude::*;
use serde_json::Value;
use std::{cell::RefCell, sync::OnceLock};

type Bounds = [f32; 4];
type Poly = (Vec<[f32; 2]>, Vec<[usize; 3]>);
type Part = (bool, [u8; 3], Vec<[f32; 3]>, Vec<[usize; 3]>);
static COAST: OnceLock<Vec<Poly>> = OnceLock::new();
static SCULTA: OnceLock<Vec<Part>> = OnceLock::new();
const COUNTRY: Bounds = [94.65, -11.25, 141.5, 6.25];
const JAVA: Bounds = [105.0, -9.18, 115.78, -5.62];
const NAVY: Color = Color::new(0.239, 0.310, 0.486, 1.0);
const PIN: [Color; 4] = [
    Color::new(0.227, 0.604, 0.439, 1.0),
    Color::new(0.878, 0.400, 0.478, 1.0),
    Color::new(0.290, 0.561, 0.839, 1.0),
    Color::new(0.741, 0.502, 0.125, 1.0),
];

fn single(i: u64) -> Bounds {
    match i {
        0..=9 => [94.7, -6.2, 108.6, 5.95],
        10..=16 => JAVA,
        17..=18 => [114.1, -11.15, 125.4, -7.52],
        19..=23 => [108.5, -4.45, 119.15, 4.55],
        24..=29 => [118.4, -6.25, 125.55, 2.05],
        30..=31 => [124.0, -8.6, 135.0, 2.8],
        32..=37 => [129.6, -9.3, 141.55, 0.42],
        _ => COUNTRY,
    }
}

#[derive(Copy, Clone)]
struct Frame {
    bounds: Bounds,
    rect: Rect,
    base: Vec2,
    scale: f32,
    zoom: f32,
}
impl Frame {
    fn new(rect: Rect, bounds: Bounds) -> Self {
        let [w, s, e, n] = bounds;
        let scale = (rect.w / 1000.).min(rect.h / 560.);
        let base = vec2(
            rect.x + (rect.w - 1000. * scale) * 0.5,
            rect.y + (rect.h - 560. * scale) * 0.5,
        );
        Self {
            bounds,
            rect,
            base,
            scale,
            zoom: (770. / (e - w)).min(410. / (n - s)),
        }
    }
    fn project(&self, x: f32, y: f32) -> Vec2 {
        let [w, s, e, n] = self.bounds;
        vec2(
            459. + (x - (w + e) * 0.5) * self.zoom,
            305. - (y - (n + s) * 0.5) * self.zoom,
        )
    }
    fn pixel(&self, point: Vec2) -> Vec2 {
        self.base + point * self.scale
    }
}

// Clip crossing coastline triangles to this player's panel. Nothing touches the
// shared camera, render target or scissor state when the other player draws.
fn push_polygon(batches: &mut Vec<Mesh>, bounds: Rect, points: &[Vec2], color: Color) {
    let mut tmp = [Vec2::ZERO; 12];
    let mut a = [Vec2::ZERO; 12];
    let mut count = points.len();
    a[..count].copy_from_slice(points);
    for (axis, side, sign) in [
        (0, bounds.x, 1.),
        (0, bounds.x + bounds.w, -1.),
        (1, bounds.y, 1.),
        (1, bounds.y + bounds.h, -1.),
    ] {
        let mut last = a[count - 1];
        let mut was = (last[axis] - side) * sign >= 0.;
        let mut n = 0;
        for &next in &a[..count] {
            let inside = (next[axis] - side) * sign >= 0.;
            if inside != was {
                let fraction = (side - last[axis]) / (next[axis] - last[axis]);
                tmp[n] = last.lerp(next, fraction);
                n += 1;
            }
            if inside {
                tmp[n] = next;
                n += 1
            }
            last = next;
            was = inside;
        }
        if n < 3 {
            return;
        }
        std::mem::swap(&mut a, &mut tmp);
        count = n;
    }
    if batches
        .last()
        .is_none_or(|b| b.vertices.len() > 3000 || b.indices.len() > 4700)
    {
        batches.push(Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: None,
        })
    }
    let mesh = batches.last_mut().unwrap();
    let first = mesh.vertices.len() as u16;
    for v in &a[..count] {
        mesh.vertices.push(Vertex::new(v.x, v.y, 0., 0., 0., color))
    }
    for j in 2..count as u16 {
        mesh.indices
            .extend_from_slice(&[first, first + j - 1, first + j])
    }
}

/// Every island as a ring of longitude and latitude, with its triangles.
pub fn shapes() -> &'static [Poly] {
    COAST.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/nusantara-atlas.json")).expect("Natural Earth")
    })
}
fn coast_mesh(f: Frame) -> Vec<Mesh> {
    let mut batches = Vec::new();
    let [w, s, e, n] = f.bounds;
    for (ring, tris) in shapes() {
        if ring.iter().all(|p| p[0] < w)
            || ring.iter().all(|p| p[0] > e)
            || ring.iter().all(|p| p[1] < s)
            || ring.iter().all(|p| p[1] > n)
        {
            continue;
        }
        if f.bounds == JAVA && ring.iter().any(|p| p[0] < 104. || p[0] > 116.) {
            continue;
        }
        let points = ring
            .iter()
            .map(|p| f.pixel(f.project(p[0], p[1])))
            .collect::<Vec<_>>();
        let edge = if f.bounds == COUNTRY { 1.7 } else { 3.5 };
        for (&a, &b) in points.iter().zip(points.iter().cycle().skip(1)) {
            let normal = (a - b).normalize_or_zero().perp() * edge * f.scale;
            push_polygon(
                &mut batches,
                f.rect,
                &[a + normal, b + normal, b - normal, a - normal],
                Color::from_rgba(255, 251, 224, 255),
            )
        }
        for &[i, j, k] in tris {
            push_polygon(
                &mut batches,
                f.rect,
                &[points[i], points[j], points[k]],
                Color::from_rgba(189, 232, 164, 255),
            )
        }
    }
    batches
}

thread_local! {
 static PANELS:RefCell<Vec<(Frame,Vec<Mesh>)>>=const{RefCell::new(Vec::new())};
 static SPINS:RefCell<Vec<(Vec2,f32)>>=const{RefCell::new(Vec::new())};
}

fn ocean(f: Frame) {
    let r = f.rect;
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(194, 234, 252, 255));
    let gap = (69. * f.scale).max(8.);
    let grid = Color::from_rgba(254, 255, 255, 63);
    for j in 1..(r.w / gap).ceil() as usize {
        draw_line(
            r.x + j as f32 * gap,
            r.y,
            r.x + j as f32 * gap,
            r.y + r.h,
            1.,
            grid,
        )
    }
    for j in 1..(r.h / gap).ceil() as usize {
        draw_line(
            r.x,
            r.y + j as f32 * gap,
            r.x + r.w,
            r.y + j as f32 * gap,
            1.,
            grid,
        )
    }
    PANELS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let idx = cache
            .iter()
            .position(|(frame, _)| frame.bounds == f.bounds && frame.rect == f.rect)
            .unwrap_or_else(|| {
                if cache.len() == 4 {
                    cache.remove(0);
                }
                cache.push((f, coast_mesh(f)));
                cache.len() - 1
            });
        for batch in &cache[idx].1 {
            draw_mesh(batch)
        }
    })
}

fn segment(q: Vec2, a: Vec2, b: Vec2) -> f32 {
    let dir = b - a;
    let t = ((q - a).dot(dir) / dir.length_squared().max(0.001)).clamp(0., 1.);
    q.distance(a + dir * t)
}
fn arrange(dots: &[Vec2], labels: &mut Vec<Vec2>) -> bool {
    let i = labels.len();
    if i == dots.len() {
        return true;
    }
    let p = dots[i];
    let angles = if p.y > 354. {
        [180., -135., 135., -90., 90., 0., -45., 45.]
    } else if p.y < 170. {
        [-90., 90., -45., 45., 0., 180., -135., 135.]
    } else {
        [0., 180., -45., 45., -90., 90., -135., 135.]
    };
    for length in [71., 100., 132., 155., 190.] {
        for a in angles
            .into_iter()
            .chain([22., -22., 157., -157., 67., -67., 112., -112.])
        {
            let (sn, cs) = f32::to_radians(a).sin_cos();
            let b = p + vec2(sn, -cs) * length;
            if !(55.0..=852.).contains(&b.x)
                || !(108.0..=503.).contains(&b.y)
                || (b.x > 765. && b.y < 215.)
            {
                continue;
            }
            if dots
                .iter()
                .enumerate()
                .any(|(j, &d)| b.distance(d) < 64. || (j != i && segment(d, p, b) < 16.))
            {
                continue;
            }
            if labels.iter().enumerate().any(|(j, &q)| {
                q.distance(b) < 101. || segment(q, p, b) < 56. || segment(b, dots[j], q) < 56.
            }) {
                continue;
            }
            labels.push(b);
            if arrange(dots, labels) {
                return true;
            }
            labels.pop();
        }
    }
    false
}

fn text(font: &Font, label: &str, at: Vec2, size: f32, color: Color) {
    let factor = size / 42.;
    let dims = measure_text(label, Some(font), 42, factor);
    draw_text_ex(
        label,
        at.x - dims.width * 0.5,
        at.y + dims.offset_y - dims.height * 0.5,
        TextParams {
            font: Some(font),
            font_size: 42,
            font_scale: factor,
            color,
            ..Default::default()
        },
    );
}

fn compass_mesh(center: Vec2, scale: f32, spin: f32, tilt: f32) -> Mesh {
    let model = SCULTA.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/kompas-3d.json")).expect("Sculta compass")
    });
    let (sr, cr) = spin.sin_cos();
    let (st, ct) = tilt.sin_cos();
    let mut mesh = Mesh {
        vertices: Vec::with_capacity(2100),
        indices: Vec::with_capacity(2100),
        texture: None,
    };
    let mut rotated = Vec::with_capacity(128);
    let mut faces = Vec::with_capacity(256);
    for (needle, rgb, vertices, indices) in model {
        rotated.clear();
        faces.clear();
        for &[x, y, z] in vertices {
            let (x, y) = if *needle {
                (x * cr - y * sr, x * sr + y * cr)
            } else {
                (x, y)
            };
            rotated.push(vec3(x, y * ct + z * st, z * ct - y * st))
        }
        for &[a, b, c] in indices {
            let [p, q, r] = [rotated[a], rotated[b], rotated[c]];
            let normal = (q - p).cross(r - p);
            if normal.z <= 0. {
                continue;
            }
            let light = 0.73 + 0.35 * normal.normalize().dot(vec3(-0.51, 0.28, 0.81)).max(0.);
            let [red, green, blue] = rgb.map(|n| (n as f32 * light) as u8);
            faces.push((
                p.z + q.z + r.z,
                [p, q, r],
                Color::from_rgba(red, green, blue, 255),
            ));
        }
        faces.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        for (_, tri, color) in &faces {
            for p in tri {
                let pos = center + vec2(p.x, -p.y) * scale;
                mesh.indices.push(mesh.vertices.len() as u16);
                mesh.vertices
                    .push(Vertex::new(pos.x, pos.y, 0., 0., 0., *color));
            }
        }
    }
    mesh
}

fn compass(f: Frame, font: &Font, time: f32, mouse: Option<Vec2>) {
    let center = f.pixel(vec2(906., 106.));
    let elapsed = SPINS.with(|state| {
        let mut spins = state.borrow_mut();
        spins.retain(|&(_, t)| time >= t && time - t < 1.05);
        if mouse.is_some_and(|p| p.distance(center) < 69. * f.scale) {
            spins.retain(|&(pos, _)| pos != center);
            spins.push((center, time));
        }
        spins
            .iter()
            .find(|&&(pos, _)| pos == center)
            .map(|&(_, t)| (time - t) / 1.05)
            .unwrap_or(1.)
    });
    let settle = (1. - elapsed).powi(3);
    let tilt = 0.28 + 0.55 * settle + 0.04 * (time * 2.3).sin();
    let mesh = compass_mesh(center, 2.32 * f.scale, std::f32::consts::TAU * settle, tilt);
    draw_circle(
        center.x,
        center.y + 6. * f.scale,
        59. * f.scale,
        Color::from_rgba(61, 79, 124, 45),
    );
    draw_mesh(&mesh);
    for (letter, dx, dy) in [
        ("U", 0., -78.),
        ("T", 78., 0.),
        ("S", 0., 78.),
        ("B", -78., 0.),
    ] {
        text(
            font,
            letter,
            center + vec2(dx, dy) * f.scale,
            32. * f.scale,
            if letter == "U" { MAROON } else { NAVY },
        )
    }
}

fn dashed(a: Vec2, b: Vec2, scale: f32, color: Color) {
    let len = a.distance(b);
    let direction = (b - a).normalize_or_zero();
    let mut d = 0.;
    while d < len {
        let p = a + direction * d;
        let q = a + direction * (d + 19. * scale).min(len);
        draw_line(p.x, p.y, q.x, q.y, 6. * scale, color);
        d += 31. * scale;
    }
}

fn heading(rect: Rect, name: &str, font: &Font) {
    let size = (rect.h * 0.068).min(rect.w * 0.04);
    let m = measure_text(name, Some(font), 42, size / 42.);
    let x = rect.x + rect.w * 0.023 + size * 0.72;
    let y = rect.y + rect.h * 0.027 + size * 0.76;
    let w = m.width + size * 0.28;
    draw_rectangle(x, y - size * 0.72, w, size * 1.44, NAVY);
    for cx in [x, x + w] {
        draw_circle(cx, y, size * 0.72, NAVY)
    }
    text(font, name, vec2(x + w * 0.5, y), size, WHITE);
}

fn point(f: Frame, c: &Value) -> Option<Vec2> {
    let (x, y) = (c["x"].as_f64()? as f32, c["y"].as_f64()? as f32);
    Some(f.project(x, y))
}
fn index_of(town: &Value, options: &[String]) -> Option<usize> {
    options
        .iter()
        .take(4)
        .position(|s| town["name"].as_str() == Some(s.as_str()))
}

fn zone(v: &Value) -> (Bounds, &str) {
    if let Some(c) = v.get("pin") {
        // Avoid giving away the answer for the single-pin "Pulau Indonesia" task.
        return (single(c["i"].as_u64().unwrap_or(100)), "Peta buta");
    }
    if v["route"].is_array() {
        return (COUNTRY, "Biru = awal     Merah = tujuan");
    }
    if let Some(z) = v["zone"].as_array() {
        if let Some(b) = z.get(2).and_then(Value::as_array).filter(|p| p.len() == 4) {
            let bounds: Bounds = std::array::from_fn(|i| b[i].as_f64().unwrap_or_default() as f32);
            if bounds[2] > bounds[0] && bounds[3] > bounds[1] {
                return (bounds, z[0].as_str().unwrap_or("Peta buta"));
            }
        }
    }
    (COUNTRY, "Kepulauan Indonesia")
}

/// All positions and the optional press are in macroquad screen coordinates.
/// Time is monotonic in seconds. Return a letter index in the supplied order.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    rect: Rect,
    visual: &Value,
    options: &[String],
    selected: Option<usize>,
    correct: Option<usize>,
    hidden: &[usize],
    font: &Font,
    time: f32,
    mouse: Option<Vec2>,
) -> Option<usize> {
    if rect.w <= 1. || rect.h <= 1. {
        return None;
    }
    let (bounds, title) = zone(visual);
    let f = Frame::new(rect, bounds);
    ocean(f);
    let route = visual["route"].is_array();
    let towns = if let Some(pin) = visual.get("pin") {
        std::slice::from_ref(pin)
    } else {
        visual[if route { "route" } else { "trio" }]
            .as_array()
            .map_or(&[][..], Vec::as_slice)
    };
    let dots = towns
        .iter()
        .take(4)
        .filter_map(|c| point(f, c))
        .collect::<Vec<_>>();
    let mut labels = Vec::with_capacity(dots.len());
    if dots.len() != towns.len() || !arrange(&dots, &mut labels) {
        return None;
    }
    if visual["equator"] == true {
        let y = f.pixel(f.project(0., 0.)).y;
        if y > rect.y && y < rect.y + rect.h {
            dashed(vec2(rect.x, y), vec2(rect.x + rect.w, y), f.scale, WHITE)
        }
    }
    if route && dots.len() == 2 {
        dashed(f.pixel(dots[0]), f.pixel(dots[1]), f.scale, NAVY)
    }
    heading(rect, title, font);
    compass(f, font, time, mouse);
    let mut hit = None;
    for (i, town) in towns.iter().enumerate() {
        let dot = f.pixel(dots[i]);
        let label = f.pixel(labels[i]);
        let idx = if visual["trio"].is_array() {
            index_of(town, options)
        } else {
            None
        };
        let muted = idx.is_some_and(|j| hidden.contains(&j));
        let marked = idx.is_some() && selected == idx && correct.is_none() && !muted;
        let right = idx.is_some() && correct == idx;
        let edge = if marked {
            Color::from_rgba(255, 217, 125, 255)
        } else if right {
            Color::from_rgba(200, 247, 212, 255)
        } else {
            WHITE
        };
        let color = if muted {
            GRAY
        } else if right {
            Color::from_rgba(58, 154, 112, 255)
        } else if let Some(j) = idx {
            PIN[j]
        } else if route && i == 0 {
            // Blue, as the heading and every route question say.
            PIN[2]
        } else {
            Color::from_rgba(224, 102, 122, 255)
        };
        let radius = if idx.is_some() { 43. } else { 34. } * f.scale;
        draw_line(dot.x, dot.y, label.x, label.y, 9. * f.scale, NAVY);
        draw_circle(dot.x, dot.y, 12. * f.scale, WHITE);
        draw_circle(dot.x, dot.y, 8.5 * f.scale, NAVY);
        draw_circle(label.x, label.y + 2. * f.scale, radius + 5. * f.scale, NAVY);
        draw_circle(label.x, label.y, radius + f.scale, edge);
        draw_circle(
            label.x,
            label.y,
            radius - if marked || right { 7. } else { 4. } * f.scale,
            color,
        );
        if let Some(j) = idx {
            text(font, ["A", "B", "C", "D"][j], label, 55. * f.scale, edge);
            if !muted
                && correct.is_none()
                && mouse.is_some_and(|p| {
                    p.distance(label) < radius + 5. * f.scale
                        || segment(p, dot, label) < 13. * f.scale
                })
            {
                hit = Some(j)
            }
        } else {
            draw_circle(label.x, label.y, 12. * f.scale, WHITE)
        }
    }
    hit
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jawa_bali_and_wrong_letter_order() {
        let v = serde_json::json!({"zone":["Jawa dan Bali",[],JAVA]});
        let (bounds, _) = zone(&v);
        assert_eq!(bounds, single(15));
        for (x, w, h) in [(10., 530., 390.), (650., 530., 175.), (12., 345., 415.)] {
            let f = Frame::new(Rect::new(x, 10., w, h), bounds);
            let points = [
                [106.15, -6.12],
                [106.83, -6.18],
                [112.74, -7.26],
                [115.22, -8.65],
            ];
            let dots = points.map(|[x, y]| f.project(x, y));
            let mut labels = Vec::new();
            assert!(arrange(&dots, &mut labels));
            assert!(dots[2].x > dots[1].x && dots[2].x < dots[3].x);
            for (i, &p) in labels.iter().enumerate() {
                assert!(f.rect.contains(f.pixel(p)));
                for &q in &labels[..i] {
                    assert!(p.distance(q) > 100.)
                }
                let name = ["Serang", "Jakarta", "Surabaya", "Denpasar"][i];
                let j = index_of(
                    &serde_json::json!({"name":name}),
                    &[
                        "Denpasar".to_string(),
                        "Surabaya".into(),
                        "Jakarta".into(),
                        "Serang".into(),
                    ],
                );
                assert_eq!(j, Some(3 - i))
            }
        }
    }
    #[test]
    fn mesh_and_coasts_stay_inside_one_panel() {
        let r = Rect::new(701., 120., 512., 225.);
        for bounds in [
            COUNTRY,
            JAVA,
            single(0),
            single(17),
            single(24),
            single(30),
            single(33),
        ] {
            let land = coast_mesh(Frame::new(r, bounds));
            assert!(!land.is_empty());
            for mesh in land {
                assert!(mesh.indices.len() <= 4800 && mesh.vertices.len() <= 3100);
                for v in &mesh.vertices {
                    assert!(v.position.x >= r.x - 0.01 && v.position.x <= r.x + r.w + 0.01);
                    assert!(v.position.y >= r.y - 0.01 && v.position.y <= r.y + r.h + 0.01);
                }
            }
        }
        for t in [0., 0.4, 1.2, 3.4, 5.] {
            let mesh = compass_mesh(vec2(120., 120.), 2.32, t, 0.8);
            assert!(mesh.vertices.len() > 300);
            assert!(mesh.vertices.iter().all(|v| v.position.is_finite()));
        }
    }
}
