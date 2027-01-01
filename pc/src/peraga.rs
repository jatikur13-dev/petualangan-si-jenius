//! Small moving 3D models that belong to a question. `visual.peraga` picks one.
//! Until the answer they show the puzzle. After it, `open` runs from 0 to 1 and shows why.
use crate::paint::*;
use macroquad::{
    models::{Mesh, Vertex},
    prelude::*,
};
use serde_json::Value;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Seconds the proof stays up after an answer. The clock waits meanwhile.
pub const SHOW: f32 = 2.4;
const HUES: [u32; 6] = [0xff8f8f, 0x7cc4ff, 0xffd166, 0x86dba6, 0xc3a3f5, 0xffb27a];
const DARK: u32 = 0x4a5a86;
/// Colour, size and distance of the planets. Not to scale.
const PLANETS: [(&str, u32, f32); 8] = [
    ("Merkurius", 0xb9a99a, 0.13),
    ("Venus", 0xf2cf8d, 0.19),
    ("Bumi", 0x5fb0f2, 0.2),
    ("Mars", 0xe8795a, 0.16),
    ("Jupiter", 0xe3b587, 0.38),
    ("Saturnus", 0xf0d79a, 0.32),
    ("Uranus", 0x9fe3e6, 0.26),
    ("Neptunus", 0x5b7fe8, 0.26),
];

/// Triangles waiting for the painter, and the words that float over them.
struct Scene {
    v: Vec<Vertex>,
    i: Vec<u16>,
    at: Mat4,
    sun: Vec3,
    /// Light left on the side away from the sun.
    dim: f32,
    /// Pixels in one unit, for words that must fit on a model.
    px: f32,
    words: Vec<(Vec3, String, f32)>,
}
impl Scene {
    fn flush(&mut self) {
        if !self.i.is_empty() {
            draw_mesh(&Mesh {
                vertices: std::mem::take(&mut self.v),
                indices: std::mem::take(&mut self.i),
                texture: None,
            })
        }
    }
    fn shade(&self, n: Vec3, c: u32, alpha: f32) -> Color {
        let n = self.at.transform_vector3(n).normalize_or_zero();
        let light = self.dim + (1. - self.dim) * (0.5 + 0.5 * n.dot(self.sun));
        let c = col(c);
        Color::new(c.r * light, c.g * light, c.b * light, alpha)
    }
    /// A flat convex face, counter-clockwise seen from outside.
    fn face(&mut self, p: &[Vec3], c: u32, alpha: f32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]);
        let c = self.shade(n, c, alpha);
        self.fan(p, &vec![c; p.len()])
    }
    fn fan(&mut self, p: &[Vec3], c: &[Color]) {
        if self.i.len() + p.len() * 3 > 4500 {
            self.flush()
        }
        let first = self.v.len() as u16;
        for (p, c) in p.iter().zip(c) {
            self.v
                .push(Vertex::new2(self.at.transform_point3(*p), Vec2::ZERO, *c))
        }
        for k in 1..p.len() as u16 - 1 {
            self.i.extend([first, first + k, first + k + 1])
        }
    }
    fn cuboid(&mut self, o: Vec3, half: Vec3, c: u32) {
        for (n, u) in [
            (Vec3::X, Vec3::Y),
            (Vec3::Y, Vec3::Z),
            (Vec3::Z, Vec3::X),
            (-Vec3::X, Vec3::Z),
            (-Vec3::Y, Vec3::X),
            (-Vec3::Z, Vec3::Y),
        ] {
            let w = n.cross(u);
            let p = |a: f32, b: f32| o + (n + u * a + w * b) * half;
            self.face(&[p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], c, 1.)
        }
    }
    /// A cube with darker borders, so neighbours can be told apart.
    fn block(&mut self, o: Vec3, size: f32, c: u32) {
        self.cuboid(o, Vec3::splat(size / 2.), mix(c, INK, 0.35));
        for n in [Vec3::X, Vec3::Y, Vec3::Z, -Vec3::X, -Vec3::Y, -Vec3::Z] {
            let (u, w) = across(n);
            let p = |a: f32, b: f32| o + (n * 1.012 + (u * a + w * b) * 0.88) * size / 2.;
            self.face(&[p(-1., -1.), p(1., -1.), p(1., 1.), p(-1., 1.)], c, 1.)
        }
    }
    /// Prism, pyramid, tube or cone between two rings. `n` over 12 looks round.
    fn turned(&mut self, n: usize, o: Vec3, axis: Vec3, r: (f32, f32), h: f32, c: u32) {
        let (u, w) = across(axis);
        let dir = |k: f32| {
            let a = k / n as f32 * TAU;
            u * a.cos() + w * a.sin()
        };
        let low = |k: f32| o + dir(k) * r.0;
        let top = |k: f32| o + axis * h + dir(k) * r.1;
        for k in 0..n {
            let k = k as f32;
            let p = [low(k), low(k + 1.), top(k + 1.), top(k)];
            if n > 12 {
                let lean = axis * (r.0 - r.1) / h;
                let (a, b) = (dir(k) + lean, dir(k + 1.) + lean);
                let (a, b) = (self.shade(a, c, 1.), self.shade(b, c, 1.));
                self.fan(&p, &[a, b, b, a])
            } else {
                self.face(&p, c, 1.)
            }
        }
        let ring = |at: &dyn Fn(f32) -> Vec3| (0..n).map(|k| at(k as f32)).collect::<Vec<_>>();
        if r.1 > 0. {
            self.face(&ring(&top), c, 1.)
        }
        let mut p = ring(&low);
        p.reverse();
        self.face(&p, c, 1.)
    }
    fn ball(&mut self, o: Vec3, r: f32, c: u32) {
        let (rows, cols) = if r > 0.7 { (18, 30) } else { (9, 14) };
        let dir = |i: usize, j: usize| {
            let (a, b) = (i as f32 / rows as f32 * PI, j as f32 / cols as f32 * TAU);
            vec3(a.sin() * b.cos(), a.cos(), -a.sin() * b.sin())
        };
        for i in 0..rows {
            for j in 0..cols {
                let n = [dir(i, j), dir(i + 1, j), dir(i + 1, j + 1), dir(i, j + 1)];
                self.fan(&n.map(|n| o + n * r), &n.map(|n| self.shade(n, c, 1.)))
            }
        }
    }
    /// A round bar from `a` to `b`.
    fn bar(&mut self, a: Vec3, b: Vec3, w: f32, c: u32) {
        let d = b - a;
        self.turned(6, a, d.normalize_or_zero(), (w, w), d.length(), c)
    }
    /// Soft disc on the floor.
    fn floor(&mut self, y: f32, r: f32) {
        let p: Vec<_> = (0..40)
            .map(|k| {
                let a = -k as f32 / 40. * TAU;
                vec3(a.cos() * r, y, a.sin() * r)
            })
            .collect();
        self.fan(&p, &[clear(SNOW, 0.62); 40])
    }
    fn say(&mut self, at: Vec3, s: &str, size: f32) {
        self.words
            .push((self.at.transform_point3(at), s.into(), size))
    }
}
/// Two directions that stand on `n`, with u × w = n.
fn across(n: Vec3) -> (Vec3, Vec3) {
    let u = if n.y.abs() > 0.9 {
        Vec3::Z
    } else {
        Vec3::Y.cross(n).normalize()
    };
    (u, n.cross(u))
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn num(v: &Value) -> f32 {
    v.as_f64().unwrap_or(0.) as f32
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}
fn cell(v: &Value) -> (i64, i64) {
    (v[0].as_i64().unwrap_or(-1), v[1].as_i64().unwrap_or(-1))
}
fn heading(s: &str) -> Option<usize> {
    ["kanan", "bawah", "kiri", "atas"]
        .iter()
        .position(|x| *x == s)
}
const STEPS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// One example of every model, for the preview and the tests.
pub const SAMPLES: [&str; 26] = [
    r#"{"model":"tumpukan","tinggi":[[3,1,2],[1,0,1],[2,1,1]]}"#,
    r#"{"model":"tumpukan","tinggi":[[3,1,2],[1,2,1]],"depan":true}"#,
    r#"{"model":"tumpukan","tinggi":[[3,1,2],[0,2,1]],"atas":true}"#,
    r#"{"model":"bangun","bangun":"limas-4","sorot":"rusuk"}"#,
    r#"{"model":"bangun","bangun":"tabung"}"#,
    r#"{"model":"jaring","petak":[[1,0],[0,1],[1,1],[2,1],[3,1],[1,2]],"huruf":["A","B","C","D","E","F"],"sorot":[1,3]}"#,
    r#"{"model":"roda","gigi":[20,10,14],"arah":"kanan"}"#,
    r#"{"model":"timbangan","kiri":[["kubus",3]],"kanan":[["kg",6]],"miring":0}"#,
    r#"{"model":"tuas","kiri":[4,3],"kanan":[6,2]}"#,
    r#"{"model":"planet","sorot":5}"#,
    r#"{"model":"bulan","fase":3}"#,
    r#"{"model":"zat","dari":"padat","ke":"gas","ulang":true}"#,
    r#"{"model":"jam","jam":8,"menit":20,"tambah":50}"#,
    r#"{"model":"robot","petak":[6,4],"awal":[0,3,"kanan"],"halang":[[2,2]],"titik":{"A":[3,1],"B":[5,0],"C":[2,3]},"program":"MMMKMMKM"}"#,
    r#"{"model":"pecahan","potong":8,"ambil":3,"hasil":"3/8"}"#,
    r#"{"model":"dadu","dadu":[[5,3,1],[2,4,1]]}"#,
    r#"{"model":"dadu","dadu":[[5,3,1]],"samping":true}"#,
    r#"{"model":"rangkaian","cabang":[["A","tutup"],["B","buka","C"]],"hasil":"Hanya A menyala"}"#,
    r#"{"model":"kartu","kartu":["ha","ma","ta","ri"],"urut":[1,2,0,3],"hasil":"matahari"}"#,
    r#"{"model":"kartu","kartu":["membeli","di pasar","Ibu","sayur","biru"],"urut":[2,0,3,1]}"#,
    r#"{"model":"batang","nilai":[15,25,10,30],"nama":["Senin","Selasa","Rabu","Kamis"],"skala":5,"sorot":[1,3]}"#,
    r#"{"model":"balap","mobil":[["A",4,0],["B",6,0],["C",3,3]],"jarak":12,"lama":2,"satuan":"m"}"#,
    r#"{"model":"gelas","isi":[120,70],"penuh":200,"garis":10,"angka":50,"gabung":true}"#,
    r#"{"model":"apung","benda":[["A",0.6],["B",2.7],["C",1]]}"#,
    r#"{"model":"pulau","pulau":[25],"kota":[["?","Palu",119.87,-0.9]],"hasil":"Sulawesi"}"#,
    r#"{"model":"pulau","pulau":[3,2]}"#,
];
/// One question's model must be complete, or the child gets a riddle without its picture.
pub fn check(v: &Value) -> Result<(), String> {
    let all = |key: &str, from: f32, to: f32| {
        let l = list(&v[key]);
        !l.is_empty()
            && l.iter()
                .all(|n| n.is_number() && (from..=to).contains(&num(n)))
    };
    if !v["hasil"].is_null() && !v["hasil"].as_str().is_some_and(|s| s.chars().count() <= 26) {
        return Err("Hasil peraga terlalu panjang".into());
    }
    let ok = match v["model"].as_str().unwrap_or("") {
        "tumpukan" => {
            let rows = list(&v["tinggi"]);
            let w = rows.first().map_or(0, |r| list(r).len());
            (1..=5).contains(&w)
                && rows.len() <= 5
                && rows.iter().all(|r| {
                    list(r).len() == w && list(r).iter().all(|n| n.as_u64().is_some_and(|n| n < 6))
                })
        }
        "bangun" => solid(v["bangun"].as_str().unwrap_or("")).is_some(),
        "jaring" => list(&v["petak"]).len() == 6 && list(&v["huruf"]).len() == 6,
        "roda" => all("gigi", 6., 40.) && list(&v["gigi"]).len() <= 5,
        "timbangan" => list(&v["kiri"]).len() + list(&v["kanan"]).len() > 0,
        "tuas" => list(&v["kiri"]).len() == 2 && list(&v["kanan"]).len() == 2,
        "planet" => v["sorot"].as_u64().is_some_and(|n| n < 8),
        "bulan" => v["fase"].as_u64().is_some_and(|n| n < 8),
        "zat" => ["dari", "ke"]
            .iter()
            .all(|k| ["padat", "cair", "gas"].contains(&v[*k].as_str().unwrap_or(""))),
        "jam" => num(&v["jam"]) < 24. && num(&v["menit"]) < 60. && v["tambah"].is_number(),
        "robot" => {
            let (w, h) = cell(&v["petak"]);
            let inside = |p: &Value| (0..w).contains(&cell(p).0) && (0..h).contains(&cell(p).1);
            w <= 7
                && h <= 5
                && inside(&v["awal"])
                && heading(v["awal"][2].as_str().unwrap_or("")).is_some()
                && list(&v["halang"]).iter().all(inside)
                && v["titik"]
                    .as_object()
                    .is_some_and(|t| t.values().all(inside))
                && v["program"]
                    .as_str()
                    .is_some_and(|s| s.chars().all(|c| "MKL".contains(c)))
        }
        "dadu" => {
            let all = list(&v["dadu"]);
            let good = |d: &Value| {
                let d: Vec<f32> = list(d).iter().map(num).collect();
                // Neighbouring faces are never equal and never add up to seven.
                d.len() == 3
                    && d.iter().all(|n| (1. ..=6.).contains(n))
                    && [(0, 1), (0, 2), (1, 2)]
                        .iter()
                        .all(|&(a, b)| d[a] != d[b] && d[a] + d[b] != 7.)
            };
            (1..=3).contains(&all.len()) && all.iter().all(good)
        }
        "rangkaian" => {
            let rows = list(&v["cabang"]);
            (1..=3).contains(&rows.len())
                && rows.iter().all(|r| {
                    (1..=4).contains(&list(r).len()) && list(r).iter().all(Value::is_string)
                })
        }
        "pecahan" => {
            let n = num(&v["potong"]);
            (2. ..=12.).contains(&n) && (0. ..=n).contains(&num(&v["ambil"]))
        }
        "kartu" => {
            let words = list(&v["kartu"]);
            let turns = list(&v["urut"]);
            let mut once: Vec<_> = turns.iter().filter_map(Value::as_u64).collect();
            once.sort();
            once.dedup();
            (2..=7).contains(&words.len())
                && words
                    .iter()
                    .all(|w| w.as_str().is_some_and(|w| !w.is_empty()))
                && words.iter().map(|w| card(w) + 0.14).sum::<f32>() <= 7.6
                && !turns.is_empty()
                && once.len() == turns.len()
                && once.iter().all(|k| *k < words.len() as u64)
        }
        "batang" => {
            let most = 8.01 * num(&v["skala"]);
            all("nilai", 0., most)
                && (2..=6).contains(&list(&v["nilai"]).len())
                && list(&v["nama"]).len() == list(&v["nilai"]).len()
        }
        "balap" => {
            let far = num(&v["jarak"]);
            let good = |c: &Value| {
                c[0].is_string() && c[1].is_number() && (0. ..=far).contains(&num(&c[2]))
            };
            let cars = list(&v["mobil"]);
            (2..=4).contains(&cars.len())
                && cars.iter().all(good)
                && far > 0.
                && num(&v["lama"]) > 0.
        }
        "gelas" => {
            let full = num(&v["penuh"]);
            let step = num(&v["garis"]);
            let sum: f32 = list(&v["isi"]).iter().map(num).sum();
            all("isi", 0., full)
                && list(&v["isi"]).len() <= 3
                && step > 0.
                && full / step < 40.1
                && num(&v["angka"]) >= step
                && (v["gabung"] != true || sum <= full)
        }
        "apung" => {
            let goods = list(&v["benda"]);
            (1..=4).contains(&goods.len())
                && goods.iter().all(|b| b[0].is_string() && num(&b[1]) > 0.)
        }
        "pulau" => {
            let many = crate::atlas::shapes().len() as f32 - 1.;
            all("pulau", 0., many)
                && list(&v["kota"]).iter().all(|c| {
                    c[0].is_string() && c[1].is_string() && c[2].is_number() && c[3].is_number()
                })
        }
        other => return Err(format!("Peraga {other} tidak dikenal")),
    };
    if ok {
        Ok(())
    } else {
        Err(format!("Peraga {} tidak lengkap", v["model"]))
    }
}

/// Corners at the bottom, then whether it ends in a point.
fn solid(s: &str) -> Option<(usize, bool)> {
    Some(match s {
        "kubus" | "balok" => (4, false),
        "prisma-3" => (3, false),
        "prisma-5" => (5, false),
        "prisma-6" => (6, false),
        "limas-3" => (3, true),
        "limas-4" => (4, true),
        "limas-5" => (5, true),
        "limas-6" => (6, true),
        "tabung" => (32, false),
        "kerucut" => (32, true),
        "bola" => (0, false),
        _ => return None,
    })
}

fn stack(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let rows = list(&v["tinggi"]);
    let (d, w) = (rows.len() as f32, list(&rows[0]).len() as f32);
    let front = v["depan"] == true;
    let above = v["atas"] == true;
    // A question about the front view only sways, so the front stays in front.
    let turn = if front {
        0.45 * (t * 0.7).sin() * (1. - ease(open * 1.6))
    } else {
        t * 0.8
    };
    s.at = Mat4::from_rotation_y(turn);
    let high = rows
        .iter()
        .flat_map(|r| list(r))
        .map(num)
        .fold(1., f32::max);
    s.floor(-0.02, w.hypot(d) * 0.62);
    // The views from the front and from above are proven by the camera, not by the layers.
    let gap = if front || above {
        1.
    } else {
        1. + 0.55 * ease(open * 1.6)
    };
    let mut count = [0; 6];
    for (z, row) in rows.iter().enumerate() {
        for (x, n) in list(row).iter().enumerate() {
            for (y, count) in count.iter_mut().enumerate().take(num(n) as usize) {
                *count += 1;
                let o = vec3(
                    x as f32 - (w - 1.) / 2.,
                    y as f32 * gap + 0.5,
                    z as f32 - (d - 1.) / 2.,
                );
                s.block(o, 1., HUES[y % 6])
            }
        }
    }
    if front {
        s.say(vec3(0., 0.05, d / 2. + 0.75), "DEPAN", 21.)
    } else if open > 0.55 && !above {
        s.at = Mat4::IDENTITY;
        for (y, n) in count.iter().enumerate().take(high as usize) {
            s.say(
                vec3(w.hypot(d) * 0.5 + 0.35, y as f32 * gap + 0.5, 0.),
                &n.to_string(),
                27.,
            )
        }
    }
}
fn body(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let name = v["bangun"].as_str().unwrap_or("");
    let (n, point) = solid(name).unwrap_or((4, false));
    s.at = Mat4::from_rotation_y(t * 0.6) * Mat4::from_rotation_x(0.12 * (t * 0.8).sin());
    s.floor(-0.03, 1.7);
    if n == 0 {
        s.ball(vec3(0., 1.2, 0.), 1.2, HUES[1]);
        return;
    }
    let (h, r) = match name {
        "kubus" => (1.7, 1.7 / 2f32.sqrt()),
        "balok" => (1.2, 1.35),
        "tabung" | "kerucut" => (2.2, 1.1),
        _ => (2.1, 1.3),
    };
    if n > 12 {
        s.turned(
            n,
            Vec3::ZERO,
            Vec3::Y,
            (r, if point { 0. } else { r }),
            h,
            HUES[2],
        );
        return;
    }
    let wide = if name == "balok" { 1.45 } else { 1. };
    let ring = |y: f32| -> Vec<Vec3> {
        (0..n)
            .map(|k| {
                let a = (k as f32 + 0.5) / n as f32 * TAU;
                vec3(a.sin() * r * wide, y, a.cos() * r)
            })
            .collect()
    };
    let low = ring(0.);
    let top = if point {
        vec![vec3(0., h, 0.)]
    } else {
        ring(h)
    };
    let up = |k: usize| top[k % top.len()];
    let mut faces: Vec<Vec<Vec3>> = (0..n)
        .map(|k| {
            let j = (k + 1) % n;
            let mut f = vec![low[k], low[j], up(j)];
            if !point {
                f.push(up(k))
            }
            f
        })
        .collect();
    faces.push(low.iter().rev().copied().collect());
    if !point {
        faces.push(top.clone())
    }
    let mut edges = vec![];
    for k in 0..n {
        edges.push((low[k], low[(k + 1) % n]));
        edges.push((low[k], up(k)));
        if !point {
            edges.push((up(k), up(k + 1)))
        }
    }
    let corners: Vec<Vec3> = low.iter().chain(&top).copied().collect();
    let sort = v["sorot"].as_str().unwrap_or("");
    // The proof counts one part after another.
    let seen = |all: usize| (all as f32 * (open * 1.35).min(1.)).ceil() as usize;
    let (ne, nc, nf) = (seen(edges.len()), seen(corners.len()), seen(faces.len()));
    for (k, (a, b)) in edges.iter().enumerate() {
        let lit = sort == "rusuk" && k < ne;
        s.bar(
            *a,
            *b,
            if lit { 0.062 } else { 0.034 },
            if lit { 0xff6b6b } else { DARK },
        )
    }
    for (k, &p) in corners.iter().enumerate() {
        if sort == "sudut" && k < nc {
            s.ball(p, 0.14, 0xff6b6b)
        }
    }
    // See-through faces go from far to near.
    let eye = vec3(0., 2., 6.);
    let mut order: Vec<usize> = (0..faces.len()).collect();
    let far = |f: &Vec<Vec3>| {
        let mid = f.iter().sum::<Vec3>() / f.len() as f32;
        (s.at.transform_point3(mid) - eye).length()
    };
    order.sort_by(|&a, &b| far(&faces[b]).total_cmp(&far(&faces[a])));
    for k in order {
        let lit = sort == "sisi" && k < nf;
        s.face(
            &faces[k],
            if lit { HUES[k % 6] } else { HUES[1] },
            if lit { 0.85 } else { 0.5 },
        )
    }
    let count = match sort {
        "sisi" => nf,
        "rusuk" => ne,
        "sudut" => nc,
        _ => 0,
    };
    if open > 0. && count > 0 {
        s.at = Mat4::IDENTITY;
        s.say(vec3(2.35, h * 0.6, 0.), &count.to_string(), 40.)
    }
}
/// Where each cell of a cube net hangs: its parent and the side it folds along.
fn tree(cells: &[(i64, i64)]) -> Vec<(usize, usize)> {
    let mut hang = vec![(usize::MAX, 0); cells.len()];
    let mut todo = vec![0];
    hang[0].0 = 0;
    while let Some(k) = todo.pop() {
        for (side, d) in STEPS.iter().enumerate() {
            let at = (cells[k].0 + d.0, cells[k].1 + d.1);
            if let Some(j) = cells.iter().position(|c| *c == at) {
                if hang[j].0 == usize::MAX {
                    hang[j] = (k, side);
                    todo.push(j)
                }
            }
        }
    }
    hang
}
fn net(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let cells: Vec<_> = list(&v["petak"]).iter().map(cell).collect();
    let hang = tree(&cells);
    let fold = FRAC_PI_2 * ease(open * 1.5);
    let wide = |f: fn(&(i64, i64)) -> i64| {
        let (a, b) = (cells.iter().map(f).min(), cells.iter().map(f).max());
        (a.unwrap_or(0) as f32, b.unwrap_or(0) as f32)
    };
    let (x, y) = (wide(|c| c.0), wide(|c| c.1));
    let mid = vec3((x.0 + x.1) / 2., 0., (y.0 + y.1) / 2.) * (1. - ease(open * 1.5));
    let shut = ease(open * 1.5);
    let base = Mat4::from_rotation_y(0.25 * (t * 0.6).sin() + open * open * 2.2)
        * Mat4::from_scale(Vec3::splat(1. + 0.35 * shut))
        * Mat4::from_translation(
            vec3(cells[0].0 as f32, 0., cells[0].1 as f32) * (1. - shut) - mid
                + Vec3::Y * (0.12 + 0.95 * shut),
        );
    let letters = list(&v["huruf"]);
    let pair: Vec<usize> = list(&v["sorot"]).iter().map(|k| num(k) as usize).collect();
    // The asked pair is drawn first, then the other faces turn to glass.
    let glass = open > 0.55 && !pair.is_empty();
    let mut order: Vec<usize> = (0..cells.len()).collect();
    order.sort_by_key(|k| !pair.contains(k));
    for k in order {
        // Walk up to the root and fold every hinge on the way.
        let (mut m, mut j) = (Mat4::IDENTITY, k);
        while j != 0 && hang[j].0 != usize::MAX {
            let d = STEPS[hang[j].1];
            let d = vec3(d.0 as f32, 0., d.1 as f32);
            m = Mat4::from_translation(d / 2.)
                * Mat4::from_axis_angle(d.cross(Vec3::Y), -fold)
                * Mat4::from_translation(d / 2.)
                * m;
            j = hang[j].0
        }
        s.at = base * m;
        if glass && !pair.contains(&k) {
            let p = |x: f32, z: f32| vec3(x, 0., z) * 0.48;
            s.face(
                &[p(-1., -1.), p(-1., 1.), p(1., 1.), p(1., -1.)],
                HUES[k % 6],
                0.3,
            );
            continue;
        }
        s.cuboid(Vec3::ZERO, vec3(0.48, 0.03, 0.48), HUES[k % 6]);
        // A letter on the far side stays hidden, but the asked pair always shows.
        let word = letters[k].as_str().unwrap_or("");
        let near = s.at.transform_vector3(Vec3::Y).dot(vec3(0., 0.81, 0.58)) > 0.15;
        if !word.is_empty() && (glass || near) {
            s.say(vec3(0., 0.05, 0.), word, 25.)
        }
    }
}
fn gears(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let teeth: Vec<f32> = list(&v["gigi"]).iter().map(num).collect();
    let unit = 0.055;
    let total: f32 = teeth.iter().sum::<f32>() * 2. * unit;
    let way = if v["arah"] == "kiri" { 1. } else { -1. };
    // Before the answer only the first gear trembles.
    let mut turn = way * (open * TAU * 0.75 + (1. - open) * 0.03 * (t * 9.).sin());
    let mut x = -total / 2.;
    let high = teeth.iter().fold(0f32, |a, b| a.max(*b)) * unit;
    let tilt = Mat4::from_rotation_y(0.22 * (t * 0.5).sin());
    for (k, &n) in teeth.iter().enumerate() {
        let r = n * unit;
        x += r;
        let c = HUES[k % 6];
        s.at = tilt * Mat4::from_translation(vec3(x, high, 0.)) * Mat4::from_rotation_z(turn);
        s.turned(
            28,
            vec3(0., 0., -0.13),
            Vec3::Z,
            (r - 0.07, r - 0.07),
            0.26,
            c,
        );
        for j in 0..n as usize {
            let a = j as f32 / n * TAU;
            let m = s.at;
            s.at = m * Mat4::from_rotation_z(a);
            s.cuboid(vec3(r, 0., 0.), vec3(0.1, PI * unit * 0.42, 0.12), c);
            s.at = m
        }
        // A bright spot makes slow turns visible.
        s.ball(vec3(0., r * 0.62, 0.15), 0.07, INK);
        s.turned(14, vec3(0., 0., 0.13), Vec3::Z, (0.12, 0.12), 0.06, DARK);
        s.at = tilt * Mat4::from_translation(vec3(x, high, 0.2));
        s.say(Vec3::ZERO, ["A", "B", "C", "D", "E"][k], 24.);
        if k == 0 {
            // A curved arrow for the given direction.
            let at = |d: f32| {
                let a = FRAC_PI_2 - way * 0.75 + way * d;
                vec3(a.cos(), a.sin(), 0.) * (r + 0.3)
            };
            for q in 0..9 {
                s.bar(at(q as f32 / 6.), at((q + 1) as f32 / 6.), 0.045, 0xff6b6b)
            }
            let (a, b) = (at(1.5), at(1.75));
            s.turned(12, a, (b - a).normalize(), (0.13, 0.), 0.24, 0xff6b6b)
        }
        // The next gear starts with a gap where this one has a tooth.
        if let Some(m) = teeth.get(k + 1) {
            turn = PI + PI / m - turn * n / m
        }
        x += r
    }
}
fn goods(s: &mut Scene, v: &Value, o: Vec3) {
    let all: Vec<&str> = list(v)
        .iter()
        .flat_map(|g| {
            let kind = g[0].as_str().unwrap_or("");
            vec![kind; if kind == "kg" { 1 } else { num(&g[1]) as usize }]
        })
        .collect();
    for (k, kind) in all.iter().enumerate() {
        let per = 3;
        let row = (all.len() - k / per * per).min(per) as f32;
        let p = o + vec3(
            ((k % per) as f32 - (row - 1.) / 2.) * 0.52,
            (k / per) as f32 * 0.5,
            0.,
        );
        match *kind {
            "kubus" => s.cuboid(p + Vec3::Y * 0.22, Vec3::splat(0.22), HUES[1]),
            "bola" => s.ball(p + Vec3::Y * 0.23, 0.23, HUES[0]),
            "tabung" => s.turned(20, p, Vec3::Y, (0.21, 0.21), 0.44, HUES[3]),
            "kerucut" => s.turned(20, p, Vec3::Y, (0.24, 0.), 0.46, HUES[4]),
            _ => {
                s.turned(20, p, Vec3::Y, (0.27, 0.22), 0.4, 0x8592b8);
                let n = list(v)
                    .iter()
                    .find(|g| g[0] == "kg")
                    .map_or(0., |g| num(&g[1]));
                s.say(p + vec3(0., 0.2, 0.3), &format!("{n} kg"), 19.)
            }
        }
    }
}
fn scale(s: &mut Scene, v: &Value, t: f32, open: f32) {
    // Positive tilts to the right. A question about an unknown side stays level until the answer.
    let lean = num(&v["miring"]).clamp(-1., 1.);
    let lean = if v["tebak"] == true {
        lean * ease(open * 1.8)
    } else {
        lean
    };
    let a = -lean * 0.2 + 0.004 * (t * 2.2).sin();
    // A wider turn makes the near pan look lower.
    let sway = Mat4::from_rotation_y(0.02 * (t * 0.5).sin());
    s.at = sway;
    s.floor(-0.02, 1.9);
    s.turned(24, Vec3::ZERO, Vec3::Y, (0.6, 0.5), 0.14, DARK);
    s.turned(12, Vec3::ZERO, Vec3::Y, (0.1, 0.07), 1.75, DARK);
    s.ball(vec3(0., 1.78, 0.), 0.13, SUN);
    s.at = sway * Mat4::from_translation(vec3(0., 1.78, 0.)) * Mat4::from_rotation_z(a);
    s.cuboid(Vec3::ZERO, vec3(1.45, 0.05, 0.07), 0xd9a45b);
    for (side, key) in [(-1., "kiri"), (1., "kanan")] {
        let end = vec3(side * 1.45 * a.cos(), 1.78 + side * 1.45 * a.sin(), 0.);
        s.at = sway;
        let pan = end - Vec3::Y * 1.35;
        for k in 0..3 {
            let d = k as f32 / 3. * TAU + 0.5;
            s.bar(end, pan + vec3(d.cos(), 0., d.sin()) * 0.82, 0.014, DARK)
        }
        s.turned(28, pan, Vec3::Y, (0.6, 0.88), 0.09, 0xf0d9a8);
        goods(s, &v[key], pan + Vec3::Y * 0.09)
    }
}
fn lever(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let side = |k: &str| (num(&v[k][0]), num(&v[k][1]));
    let (l, r) = (side("kiri"), side("kanan"));
    let push = r.0 * r.1 - l.0 * l.1;
    let a =
        -push.signum() * f32::from(push != 0.) * 0.2 * ease(open * 1.8) + 0.004 * (t * 2.).sin();
    s.at = Mat4::from_rotation_y(0.02 * (t * 0.5).sin());
    s.floor(-0.02, 2.3);
    s.turned(4, Vec3::ZERO, Vec3::Y, (0.5, 0.), 0.72, DARK);
    s.at *= Mat4::from_translation(vec3(0., 0.74, 0.)) * Mat4::from_rotation_z(a);
    s.cuboid(Vec3::ZERO, vec3(2.35, 0.05, 0.28), 0xe0b06b);
    let step = 0.5;
    for k in -4i32..=4 {
        s.cuboid(
            vec3(k as f32 * step, 0.055, 0.),
            vec3(0.015, 0.01, 0.28),
            DARK,
        )
    }
    for (way, (m, d), c) in [(-1., l, HUES[0]), (1., r, HUES[1])] {
        let size = 0.2 + 0.025 * m;
        let o = vec3(way * d * step, 0.05 + size, 0.);
        s.cuboid(o, vec3(size.min(0.24), size, size), c);
        let kg = if way > 0. && v["tanya"] == true && open <= 0. {
            "? kg".into()
        } else {
            format!("{m} kg")
        };
        s.say(o + vec3(0., size + 0.2, 0.), &kg, 21.);
        s.say(vec3(way * d * step, -0.12, 0.34), &format!("{d} m"), 17.)
    }
}
fn planets(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let mark = v["sorot"].as_u64().unwrap_or(0) as usize;
    s.sun = Vec3::Y;
    s.dim = 0.55;
    s.ball(Vec3::ZERO, 0.6, 0xffc83d);
    for (k, &(name, c, r)) in PLANETS.iter().enumerate() {
        let far = 1.05 + k as f32 * 0.62;
        let ring = |j: usize| {
            let a = j as f32 / 48. * TAU;
            vec3(a.cos() * far, 0., a.sin() * far)
        };
        for j in 0..48 {
            let out = 1. + if k == mark { 0.11 } else { 0.03 } / far;
            let c = if k == mark {
                col(SUN)
            } else {
                clear(SNOW, 0.75)
            };
            s.fan(
                &[ring(j), ring(j + 1), ring(j + 1) * out, ring(j) * out],
                &[c; 4],
            )
        }
        let a = k as f32 * 2.4 + t * 0.9 / far;
        let o = vec3(a.cos(), 0., a.sin()) * far;
        s.ball(o, r, c);
        if k == 5 {
            s.turned(
                28,
                o - Vec3::Y * 0.01,
                vec3(0.3, 0.95, 0.).normalize(),
                (0.58, 0.58),
                0.02,
                0xcfae72,
            )
        }
        if k == mark {
            // A plate under the planet too: seen from the side the arrow may point past it.
            s.turned(
                28,
                o - Vec3::Y * r,
                Vec3::Y,
                (r + 0.24, r + 0.24),
                0.02,
                0xff6b6b,
            );
            let y = r + 0.14 + 0.09 * (t * 5.).sin().abs();
            s.turned(
                12,
                o + Vec3::Y * (y + 0.6),
                -Vec3::Y,
                (0.2, 0.),
                0.6,
                0xff6b6b,
            );
            if open > 0. {
                s.say(o + Vec3::Y * (y + 1.2), name, 25.)
            }
        }
    }
}
fn moon(s: &mut Scene, v: &Value, t: f32) {
    // Phase 0 is new, 4 is full. The right side lights up first, as seen from Indonesia's north.
    let a = num(&v["fase"]) / 8. * TAU;
    s.sun = vec3(a.sin(), 0., -a.cos());
    s.dim = 0.;
    let o = vec3(0., 1.3, 0.);
    let (rows, cols) = (36, 72);
    let dir = |i: usize, j: usize| {
        let (a, b) = (i as f32 / rows as f32 * PI, j as f32 / cols as f32 * TAU);
        vec3(a.sin() * b.cos(), a.cos(), -a.sin() * b.sin())
    };
    for i in 0..rows {
        for j in 0..cols {
            let n = [dir(i, j), dir(i + 1, j), dir(i + 1, j + 1), dir(i, j + 1)];
            let lit = n.map(|n| {
                let k = (n.dot(s.sun) * 9. + 0.5).clamp(0., 1.);
                let spot = 0.06 * (n.x * 7. + 1.).sin() * (n.y * 9.).sin();
                let (d, l) = (col(0x39456b), col(0xfff4cf));
                let l = l.r + spot - 0.03;
                Color::new(
                    d.r + (l - d.r) * k,
                    d.g + (l - 0.04 - d.g) * k,
                    d.b + (l - 0.2 - d.b) * k,
                    1.,
                )
            });
            s.fan(&n.map(|n| o + n * 1.25), &lit)
        }
    }
    for k in 0..14 {
        let f = k as f32;
        let p = vec3((f * 2.4).sin() * 3.4, 1.3 + (f * 1.7).cos() * 1.3, -2.);
        s.dim = 1.;
        s.ball(p, 0.03 + 0.02 * (t * 2. + f).sin().abs(), 0xffffff)
    }
}
fn matter(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let place = |k: usize, state: &str| -> Vec3 {
        let f = k as f32;
        let (x, y, z) = ((k % 4) as f32, (k / 16) as f32, (k / 4 % 4) as f32);
        let grid = vec3(x - 1.5, y, z - 1.5) * 0.36 + Vec3::Y * 0.2;
        // Triangle waves bounce between the walls.
        let wave = |a: f32, w: f32| ((a / w).rem_euclid(2.) - 1.).abs() * 2. * w - w;
        match state {
            "padat" => {
                grid + vec3(
                    (t * 23. + f).sin(),
                    (t * 19. + f * 2.).sin(),
                    (t * 21. + f * 3.).sin(),
                ) * 0.018
            }
            "cair" => vec3(
                wave(f * 0.53 + t * (0.25 + 0.11 * (f * 1.3).sin()), 0.98),
                0.19 + (k / 16) as f32 * 0.29 + 0.06 * (t * 1.6 + f).sin(),
                wave(f * 0.91 + t * (0.22 + 0.1 * (f * 2.1).cos()), 0.98),
            ),
            _ => vec3(
                wave(f * 0.77 + t * (1.3 + 0.5 * (f * 1.9).sin()), 1.),
                1.1 + wave(f * 0.61 + t * (1.5 + 0.5 * (f * 2.7).cos()), 0.92),
                wave(f * 1.31 + t * (1.2 + 0.4 * (f * 0.7).sin()), 1.),
            ),
        }
    };
    s.at = Mat4::from_rotation_y(0.25 + 0.15 * (t * 0.4).sin());
    s.floor(-0.03, 1.9);
    // "ulang" plays the change again and again while the child thinks. It never runs
    // backwards: melting played backwards is freezing.
    let part = if v["ulang"] == true && open == 0. {
        ease((t % 5.5 - 1.3) / 1.6)
    } else {
        ease(open * 1.4)
    };
    if v["dari"] != v["ke"] && (part == 0. || part == 1.) {
        let word = if part == 0. { "AWAL" } else { "AKHIR" };
        s.say(vec3(0., 2.5, 0.), word, 21.)
    }
    let (a, b) = (
        v["dari"].as_str().unwrap_or(""),
        v["ke"].as_str().unwrap_or(""),
    );
    for k in 0..48 {
        let p = place(k, a).lerp(place(k, b), part);
        s.ball(p, 0.14, HUES[1])
    }
    let c = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)].map(|(x, z)| vec3(x, 0., z) * 1.18);
    let up = Vec3::Y * 2.2;
    for k in 0..4 {
        let j = (k + 1) % 4;
        s.bar(c[k], c[j], 0.025, DARK);
        s.bar(c[k] + up, c[j] + up, 0.025, DARK);
        s.bar(c[k], c[k] + up, 0.025, DARK)
    }
}
fn clock(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let now = num(&v["jam"]) * 60. + num(&v["menit"]) + num(&v["tambah"]) * ease(open * 1.4);
    s.at = Mat4::from_translation(vec3(0., 1.35, 0.))
        * Mat4::from_rotation_y(0.28 * (t * 0.7).sin())
        * Mat4::from_rotation_x(-0.06);
    s.turned(40, vec3(0., 0., -0.2), Vec3::Z, (1.38, 1.38), 0.26, HUES[1]);
    s.turned(40, vec3(0., 0., 0.06), Vec3::Z, (1.2, 1.2), 0.03, 0xffffff);
    let dir = |a: f32| vec3(a.sin(), a.cos(), 0.);
    for k in 0..60 {
        let d = dir(k as f32 / 60. * TAU);
        let long = if k % 5 == 0 { 0.1 } else { 0.04 };
        s.bar(
            d * (1.16 - long) + Vec3::Z * 0.1,
            d * 1.16 + Vec3::Z * 0.1,
            0.012,
            DARK,
        )
    }
    for k in 1..=12 {
        s.say(
            dir(k as f32 / 12. * TAU) * 0.89 + Vec3::Z * 0.1,
            &format!("={k}"),
            24.,
        )
    }
    let z = Vec3::Z * 0.15;
    s.bar(z, dir(now / 720. * TAU) * 0.55 + z, 0.05, INK);
    s.bar(
        z * 1.3,
        dir(now / 60. * TAU) * 0.83 + z * 1.3,
        0.033,
        0xe85d5d,
    );
    s.ball(z * 1.3, 0.08, SUN);
}
fn robot(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let (w, h) = cell(&v["petak"]);
    let blocks: Vec<_> = list(&v["halang"]).iter().map(cell).collect();
    let spot = |x: f32, y: f32| vec3(x - (w - 1) as f32 / 2., 0., y - (h - 1) as f32 / 2.);
    s.at = Mat4::from_rotation_y(0.1 * (t * 0.5).sin());
    let names: Vec<_> = v["titik"].as_object().into_iter().flatten().collect();
    for x in 0..w {
        for y in 0..h {
            let c = match names.iter().position(|(_, p)| cell(p) == (x, y)) {
                Some(k) => KEYS[k % 4],
                None if (x + y) % 2 == 0 => 0xcfe9ff,
                None => 0xe9f5ff,
            };
            let o = spot(x as f32, y as f32);
            s.cuboid(o - Vec3::Y * 0.06, vec3(0.485, 0.06, 0.485), c);
            if blocks.contains(&(x, y)) {
                s.cuboid(o + Vec3::Y * 0.16, vec3(0.36, 0.16, 0.36), HUES[5])
            }
        }
    }
    // Run the program up to this moment.
    let (sx, sy) = cell(&v["awal"]);
    let mut dir = heading(v["awal"][2].as_str().unwrap_or("")).unwrap_or(0) as i64;
    let (mut x, mut y, mut face) = (sx as f32, sy as f32, dir as f32);
    let steps = v["program"].as_str().unwrap_or("");
    let mut left = (open * 1.25).min(1.) * steps.len() as f32;
    for c in steps.chars() {
        let part = ease(left.min(1.));
        left = (left - 1.).max(0.);
        if part <= 0. {
            break;
        }
        match c {
            'M' => {
                let d = STEPS[dir.rem_euclid(4) as usize];
                let to = (x.round() as i64 + d.0, y.round() as i64 + d.1);
                let free =
                    (0..w).contains(&to.0) && (0..h).contains(&to.1) && !blocks.contains(&to);
                let part = if free { part } else { 0. };
                x += d.0 as f32 * part;
                y += d.1 as f32 * part
            }
            _ => {
                let d = if c == 'K' { 1 } else { -1 };
                dir += d;
                face += d as f32 * part
            }
        }
    }
    for (name, p) in names {
        let p = vec2(cell(p).0 as f32, cell(p).1 as f32);
        // The robot stands on its letter, and words are always drawn on top.
        if p.distance(vec2(x, y)) > 0.7 {
            s.say(spot(p.x, p.y), &format!("={name}"), 25.)
        }
    }
    let hop = 0.03 * (t * 6.).sin().abs();
    s.at *= Mat4::from_translation(spot(x, y) + Vec3::Y * hop)
        * Mat4::from_rotation_y(-face * FRAC_PI_2)
        * Mat4::from_scale(Vec3::splat(1.35));
    s.cuboid(vec3(0., 0.26, 0.), vec3(0.2, 0.17, 0.2), HUES[3]);
    s.cuboid(vec3(0., 0.6, 0.), vec3(0.18, 0.15, 0.2), 0xf4f8ff);
    s.cuboid(vec3(0.17, 0.61, 0.), vec3(0.025, 0.09, 0.15), INK);
    for z in [-0.075, 0.075] {
        s.ball(vec3(0.2, 0.62, z), 0.04, SUN);
        s.turned(
            14,
            vec3(0., 0.1, z * 2.6 - 0.04),
            Vec3::Z,
            (0.1, 0.1),
            0.08,
            DARK,
        )
    }
    s.bar(vec3(0., 0.74, 0.), vec3(0., 0.92, 0.), 0.02, DARK);
    s.ball(vec3(0., 0.95, 0.), 0.055, HUES[0]);
    // The nose shows which way is ahead.
    s.turned(12, vec3(0.2, 0.28, 0.), Vec3::X, (0.14, 0.), 0.28, 0xff6b6b);
}
/// Dice only sway, then roll over to show the bottom.
fn dice(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let all = list(&v["dadu"]);
    for (k, d) in all.iter().enumerate() {
        let x = (k as f32 - (all.len() - 1) as f32 / 2.) * 1.75;
        s.at = Mat4::from_translation(vec3(x, 0., 0.))
            * Mat4::from_rotation_y(-0.45 + 0.12 * (t * 0.9 + k as f32).sin())
            // Sideways shows the back and the left face, rolling over shows the bottom.
            * if v["samping"] == true {
                Mat4::from_rotation_y(ease(open * 1.6) * PI)
            } else {
                Mat4::from_rotation_x(-ease(open * 1.6) * PI * 0.95)
            };
        s.cuboid(Vec3::ZERO, Vec3::splat(0.5), 0xfffaf0);
        let (top, front, right) = (num(&d[0]), num(&d[1]), num(&d[2]));
        for (n, eyes) in [
            (Vec3::Y, top),
            (Vec3::Z, front),
            (Vec3::X, right),
            (-Vec3::Y, 7. - top),
            (-Vec3::Z, 7. - front),
            (-Vec3::X, 7. - right),
        ] {
            let (u, w) = across(n);
            let eyes = eyes as usize;
            let mut spots = vec![];
            if eyes % 2 == 1 {
                spots.push((0., 0.))
            }
            for (from, (a, b)) in [(2, (1., 1.)), (4, (1., -1.)), (6, (1., 0.))] {
                if eyes >= from {
                    spots.extend([(a, b), (-a, -b)])
                }
            }
            for (a, b) in spots {
                s.turned(
                    12,
                    n * 0.5 + (u * a + w * b) * 0.26,
                    n,
                    (0.09, 0.09),
                    0.012,
                    INK,
                )
            }
        }
    }
}
fn circuit(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let rows = list(&v["cabang"]);
    let n = rows.len() as f32;
    let (w, deep) = (1.75, 0.95);
    let far = |k: usize| (k as f32 - n / 2. - 1.) * deep;
    s.at = Mat4::from_rotation_y(0.05 * (t * 0.5).sin());
    s.cuboid(
        vec3(0., -0.08, 0.),
        vec3(2.35, 0.06, (n + 1.) * deep / 2. + 0.25),
        0xf6e7cb,
    );
    let wire = |s: &mut Scene, a: Vec3, b: Vec3| s.bar(a, b, 0.035, DARK);
    // The battery lies in front, the branches behind it.
    let last = far(rows.len()) + deep;
    for x in [-w, w] {
        wire(s, vec3(x, 0., far(0) + deep), vec3(x, 0., last));
        wire(s, vec3(x, 0., last), vec3(x.signum() * 0.5, 0., last))
    }
    s.turned(
        20,
        vec3(-0.5, 0.16, last),
        Vec3::X,
        (0.17, 0.17),
        0.65,
        0x5fbf85,
    );
    s.turned(20, vec3(0.15, 0.16, last), Vec3::X, (0.17, 0.17), 0.3, SUN);
    s.turned(
        14,
        vec3(0.45, 0.16, last),
        Vec3::X,
        (0.07, 0.07),
        0.08,
        DARK,
    );
    for (k, row) in rows.iter().enumerate() {
        let z = far(k) + deep;
        let parts = list(row);
        // One open switch or one missing bulb darkens its whole branch.
        let gone = |p: &Value| p == &v["lepas"] && open > 0.12;
        let on = (open > 0.12 || v["lepas"].is_string())
            && !parts.iter().any(|p| p == "buka" || gone(p));
        let step = 2. * w / parts.len() as f32;
        for (j, part) in parts.iter().enumerate() {
            let x = -w + step * (j as f32 + 0.5);
            let part = part.as_str().unwrap_or("");
            wire(s, vec3(x - step / 2., 0., z), vec3(x - 0.22, 0., z));
            wire(s, vec3(x + 0.22, 0., z), vec3(x + step / 2., 0., z));
            if part == "buka" || part == "tutup" {
                for side in [-0.22, 0.22] {
                    s.ball(vec3(x + side, 0.03, z), 0.06, 0xe85d5d)
                }
                let up = if part == "buka" { 0.34 } else { 0.04 };
                s.bar(
                    vec3(x - 0.22, 0.04, z),
                    vec3(x + 0.2, up, z),
                    0.04,
                    0xe85d5d,
                );
                continue;
            }
            s.turned(16, vec3(x, 0., z), Vec3::Y, (0.17, 0.13), 0.16, DARK);
            s.say(vec3(x + 0.3, 0.1, z + 0.2), part, 20.);
            if gone(&parts[j]) {
                continue;
            }
            let glow = if on { 0xffe14d } else { 0xb9c6da };
            let keep = s.dim;
            if on {
                s.dim = 0.95;
                let ray = |a: f32, r: f32| vec3(x + (a + t).cos() * r, 0.38 + (a + t).sin() * r, z);
                for q in 0..8 {
                    let a = q as f32 / 8. * TAU;
                    s.bar(ray(a, 0.3), ray(a, 0.42), 0.018, 0xffb703)
                }
            }
            s.ball(vec3(x, 0.36, z), 0.23, glow);
            s.dim = keep
        }
    }
}
fn pie(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let (n, take) = (num(&v["potong"]), num(&v["ambil"]) as usize);
    s.at = Mat4::from_rotation_y(t * 0.3);
    s.floor(-0.04, 1.9);
    for k in 0..n as usize {
        let (a, b) = (k as f32 / n * TAU, (k + 1) as f32 / n * TAU);
        let lit = k < take;
        let mid = (a + b) / 2.;
        let lift = if lit { ease(open * 1.8) } else { 0. };
        let o = vec3(mid.cos(), 0., -mid.sin()) * (0.05 + 0.18 * lift) + Vec3::Y * 0.45 * lift;
        let c = if lit { 0xffb03b } else { 0xf3e4cd };
        let parts = (36. / n).ceil() as usize;
        let rim = |j: usize| {
            let a = a + (b - a) * j as f32 / parts as f32;
            vec3(a.cos(), 0., -a.sin()) * 1.5
        };
        let up = Vec3::Y * 0.42;
        for j in 0..parts {
            let (p, q) = (rim(j), rim(j + 1));
            s.face(&[o + up, o + p + up, o + q + up], c, 1.);
            s.face(
                &[o + p, o + q, o + q + up, o + p + up],
                mix(c, 0xb9722e, 0.45),
                1.,
            )
        }
        let (p, q) = (rim(0), rim(parts));
        s.face(&[o, o + p, o + p + up, o + up], mix(c, 0xb9722e, 0.25), 1.);
        s.face(&[o + q, o, o + up, o + q + up], mix(c, 0xb9722e, 0.25), 1.)
    }
}

/// Width of a word card.
fn card(w: &Value) -> f32 {
    0.42 + 0.16 * w.as_str().unwrap_or("").chars().count() as f32
}
/// Loose word cards that put themselves in order. A card outside `urut` does not belong and drops.
fn cards(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let all = list(&v["kartu"]);
    let turns: Vec<usize> = list(&v["urut"]).iter().map(|k| num(k) as usize).collect();
    // Middle of every card when they stand side by side in this order.
    let row = |order: &[usize]| {
        let wide: f32 = order.iter().map(|k| card(&all[*k]) + 0.14).sum();
        let mut x = -wide / 2.;
        let mut mids = vec![None; all.len()];
        for k in order {
            let w = card(&all[*k]) + 0.14;
            mids[*k] = Some(x + w / 2.);
            x += w
        }
        mids
    };
    let from = row(&(0..all.len()).collect::<Vec<_>>());
    let to = row(&turns);
    let sway = Mat4::from_rotation_y(0.05 * (t * 0.7).sin());
    for (k, word) in all.iter().enumerate() {
        let x = from[k].unwrap_or(0.);
        let late = turns.iter().position(|j| *j == k).unwrap_or(0) as f32 * 0.07;
        let go = ease(open * 1.9 - late);
        let idle = 1. - go;
        let k2 = k as f32;
        let (x, y) = match to[k] {
            Some(end) => (x + (end - x) * go, 0.55 * (go * PI).sin()),
            None => (x, -2.4 * go),
        };
        let y = y + 0.06 * (t * 2.1 + k2 * 1.7).sin() * idle;
        s.at = sway
            * Mat4::from_translation(vec3(x, y, 0.5 * (go * PI).sin()))
            * Mat4::from_rotation_y(0.16 * (t * 1.4 + k2 * 2.).sin() * idle);
        let half = card(word) / 2.;
        s.cuboid(
            vec3(0., 0., -0.03),
            vec3(half, 0.4, 0.09),
            mix(HUES[k % 6], INK, 0.3),
        );
        s.cuboid(
            vec3(0., 0., 0.03),
            vec3(half - 0.05, 0.35, 0.05),
            HUES[k % 6],
        );
        if to[k].is_none() && go > 0.4 {
            continue;
        }
        let size = (s.px * 0.31).min(40.);
        s.say(
            vec3(0., 0., 0.08),
            &format!("={}", word.as_str().unwrap_or("")),
            size,
        );
        if let Some(w) = v["bawah"][k].as_str().filter(|_| go >= 1.) {
            s.say(vec3(0., -0.68, 0.08), w, size.min(22.))
        }
    }
}
/// A chart of blocks to count. Every block is worth `skala`.
const BLOCK: f32 = 0.3;
fn bars(s: &mut Scene, v: &Value, t: f32, open: f32, gap: f32) {
    let step = num(&v["skala"]).max(0.001);
    let all = list(&v["nilai"]);
    let mark: Vec<usize> = list(&v["sorot"]).iter().map(|k| num(k) as usize).collect();
    let n = all.len() as f32;
    s.cuboid(
        vec3(0., -0.06, 0.),
        vec3(n * gap / 2. + 0.1, 0.05, 0.5),
        0xf6e7cb,
    );
    let mut top = 0f32;
    for (k, value) in all.iter().enumerate() {
        let x = (k as f32 - (n - 1.) / 2.) * gap;
        let many = num(value) / step;
        let lit = mark.contains(&k);
        let hop = if lit {
            ease(open * 2.) * (0.1 + 0.05 * (t * 5.).sin())
        } else {
            0.
        };
        for j in 0..many.ceil() as usize {
            // The last block may be a half one.
            let h = (many - j as f32).min(1.) * BLOCK;
            let o = vec3(x, j as f32 * BLOCK + h / 2. + hop, 0.);
            s.cuboid(o, vec3(0.42, h / 2. - 0.014, 0.3), HUES[k % 6])
        }
        top = top.max(many * BLOCK);
        let name = v["nama"][k].as_str().unwrap_or("");
        s.say(vec3(x, -0.24, 0.5), &format!("={name}"), 21.);
        if open > 0.3 && (lit || mark.is_empty()) {
            let word = value.to_string().replace('.', ",");
            s.say(vec3(x, many * BLOCK + hop + 0.24, 0.), &word, 25.)
        }
    }
    let worth = v["skala"].to_string().replace('.', ",");
    s.say(
        vec3(-n * gap / 2. - 2.1, top, 0.),
        &format!("1 balok = {worth}"),
        21.,
    )
}
/// How much of the card the outcome covers when it hangs over the lower edge.
const HANG: f32 = 20.;
/// The corner where the outcome hides the fewest words of the model.
fn ribbon(r: Rect, wide: f32, up: bool, words: &[Rect]) -> Rect {
    // The low ones hang over the edge of the card, above the first answer.
    let (top, low) = (r.y + 8., r.y + r.h - HANG);
    let (left, right) = (r.x + 9., r.x + r.w - wide - 9.);
    let rows = if up { [top, low] } else { [low, top] };
    let spots = rows.map(|y| [right, left, (left + right) / 2.].map(|x| rect(x, y, wide, 34.)));
    let hides = |b: &Rect| -> f32 {
        let both = words.iter().filter_map(|w| w.intersect(*b));
        both.map(|i| i.w * i.h).sum()
    };
    let spots = spots.into_iter().flatten();
    spots.min_by(|a, b| hides(a).total_cmp(&hides(b))).unwrap()
}
/// Cars on a straight track. Each has a name, a speed and a head start.
fn race(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let all = list(&v["mobil"]);
    let long = num(&v["jarak"]).max(0.001);
    let unit = v["satuan"].as_str().unwrap_or("");
    let n = all.len() as f32;
    let at = |d: f32| -3. + 6. * d / long;
    let lane = |k: usize| (k as f32 - (n - 1.) / 2.) * 0.85;
    let deep = n * 0.425 + 0.06;
    s.cuboid(vec3(0., -0.05, 0.), vec3(3.35, 0.05, deep), 0x8d99bd);
    for k in 1..all.len() {
        for j in 0..11 {
            let o = vec3(-2.9 + j as f32 * 0.58, 0.003, lane(k) - 0.425);
            s.cuboid(o, vec3(0.15, 0.005, 0.015), 0xffffff)
        }
    }
    // The finish line.
    for j in 0..(deep / 0.09) as usize {
        for i in 0..2 {
            let o = vec3(3. + i as f32 * 0.12, 0.003, -deep + 0.09 + j as f32 * 0.18);
            s.cuboid(
                o,
                vec3(0.06, 0.006, 0.09),
                if (i + j) % 2 == 0 { INK } else { 0xffffff },
            )
        }
    }
    s.say(
        vec3(3.05, 0.02, deep + 0.22),
        &format!("{} {unit}", v["jarak"]).replace('.', ","),
        20.,
    );
    s.say(vec3(-3., 0.02, deep + 0.22), &format!("0 {unit}"), 20.);
    let run = ease(open * 1.45);
    for (k, c) in all.iter().enumerate() {
        let gone = num(&c[2]) + num(&c[1]) * num(&v["lama"]) * run;
        let x = at(gone.min(long));
        let shake = 0.012 * (t * 17. + k as f32).sin();
        let keep = s.at;
        s.at *= Mat4::from_translation(vec3(x - 0.3, shake, lane(k)));
        s.cuboid(vec3(0., 0.2, 0.), vec3(0.31, 0.09, 0.17), HUES[k % 6]);
        s.cuboid(
            vec3(-0.05, 0.36, 0.),
            vec3(0.16, 0.08, 0.14),
            mix(HUES[k % 6], 0xffffff, 0.6),
        );
        for (x, z) in [(-0.18, 0.17), (0.18, 0.17), (-0.18, -0.21), (0.18, -0.21)] {
            s.turned(14, vec3(x, 0.09, z), Vec3::Z, (0.09, 0.09), 0.05, DARK)
        }
        let name = c[0].as_str().unwrap_or("");
        let done = (gone.min(long) * 10.).round() / 10.;
        let word = if run >= 1. {
            format!("{name}: {done} {unit}").replace('.', ",")
        } else {
            name.into()
        };
        s.say(vec3(0., 0.6, 0.), &word, 18.);
        s.at = keep
    }
}
/// Measuring glasses. With `gabung` everything is poured into an empty one.
fn glasses(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let mut all: Vec<f32> = list(&v["isi"]).iter().map(num).collect();
    let (full, line, tick) = (num(&v["penuh"]), num(&v["garis"]), num(&v["angka"]));
    let join = v["gabung"] == true;
    let pour = if join { ease(open * 1.5) } else { 0. };
    let sum: f32 = all.iter().sum();
    for x in &mut all {
        *x *= 1. - pour
    }
    if join {
        all.push(sum * pour)
    }
    let n = all.len() as f32;
    let (r, tall) = (0.55, 2.1);
    for (k, value) in all.iter().enumerate() {
        let x = (k as f32 - (n - 1.) / 2.) * 2.;
        let o = vec3(x, 0., 0.);
        s.turned(
            32,
            o - Vec3::Y * 0.08,
            Vec3::Y,
            (r + 0.12, r + 0.04),
            0.08,
            0xa9c8e8,
        );
        let h = value / full * tall;
        if h > 0.01 {
            let wave = 0.004 * (t * 3. + k as f32).sin();
            s.turned(
                32,
                o,
                Vec3::Y,
                (r - 0.02, r - 0.02),
                h + wave,
                HUES[(k + 1) % 6],
            )
        }
        for side in [-r, r] {
            s.bar(
                o + Vec3::X * side,
                o + vec3(side, tall + 0.12, 0.),
                0.022,
                0xa9c8e8,
            )
        }
        let rim = |j: usize| {
            let a = j as f32 / 24. * TAU;
            o + vec3(a.cos() * r, tall + 0.12, a.sin() * r)
        };
        for j in 0..24 {
            s.bar(rim(j), rim(j + 1), 0.022, 0xa9c8e8)
        }
        for j in 1..=(full / line).round() as usize {
            let at = j as f32 * line;
            let y = at / full * tall;
            // Longer marks carry a number.
            let long = (at / tick - (at / tick).round()).abs() < 0.01;
            let half = if long { 0.17 } else { 0.1 };
            s.cuboid(o + vec3(-0.18 + half, y, r), vec3(half, 0.012, 0.01), INK);
            if long {
                s.say(
                    o + vec3(-r - 0.36, y, 0.),
                    &format!("={at}").replace('.', ","),
                    19.,
                )
            }
        }
        if open > 0.55 && (!join || k + 1 == all.len()) {
            let word = ((value * 10.).round() / 10.).to_string().replace('.', ",");
            s.say(o + vec3(0.25, h.max(0.2) + 0.2, r), &word, 22.)
        }
        if all.len() > 1 {
            let name = if join && k + 1 == all.len() {
                "Gabungan".into()
            } else {
                ["A", "B", "C"][k % 3].to_string()
            };
            s.say(o + vec3(0., -0.3, r), &name, 20.)
        }
    }
}
/// Blocks over a tank. The second number is the density compared with the water.
fn floating(s: &mut Scene, v: &Value, t: f32, open: f32, gap: f32) {
    let all = list(&v["benda"]);
    let n = all.len() as f32;
    let (w, deep, water) = (n * gap / 2. + 0.4, 0.75, 1.5);
    s.cuboid(
        vec3(0., -0.06, 0.),
        vec3(w + 0.06, 0.05, deep + 0.06),
        0xa9c8e8,
    );
    for (x, z) in [(-w, deep), (w, deep), (-w, -deep), (w, -deep)] {
        s.bar(vec3(x, 0., z), vec3(x, water + 0.3, z), 0.025, 0xa9c8e8)
    }
    for (k, b) in all.iter().enumerate() {
        let x = (k as f32 - (n - 1.) / 2.) * gap;
        let (h, dense) = (0.62, num(&b[1]));
        // Where its bottom comes to rest.
        let rest = if dense > 1.001 {
            0.
        } else if dense > 0.999 {
            0.45
        } else {
            water - h * dense
        };
        let go = ease(open * 1.7 - k as f32 * 0.12);
        let bob = if dense < 1.001 {
            0.035 * (t * 2.6 + k as f32).sin()
        } else {
            0.
        };
        let y = 2.05 + 0.05 * (t * 2. + k as f32).sin();
        let y = y + (rest + bob - y) * go;
        s.block(vec3(x, y + h / 2., 0.), h, HUES[(k * 2) % 6]);
        s.say(
            vec3(x, y + h / 2., 0.33),
            &format!("={}", b[0].as_str().unwrap_or("")),
            27.,
        )
    }
    // Water goes last, so the blocks show through.
    let p = |x: f32, y: f32, z: f32| vec3(x * w, y, z * deep);
    s.fan(
        &[
            p(-1., water, 1.),
            p(1., water, 1.),
            p(1., water, -1.),
            p(-1., water, -1.),
        ],
        &[clear(0x4aa8e8, 0.4); 4],
    );
    s.fan(
        &[
            p(-1., 0., 1.),
            p(1., 0., 1.),
            p(1., water, 1.),
            p(-1., water, 1.),
        ],
        &[clear(0x4aa8e8, 0.33); 4],
    )
}
/// Islands cut from the atlas. North always points away from the child.
fn islands(s: &mut Scene, v: &Value, t: f32, open: f32) {
    let shapes = crate::atlas::shapes();
    let all: Vec<_> = list(&v["pulau"])
        .iter()
        .filter_map(|k| shapes.get(num(k) as usize))
        .collect();
    let ends = |axis: usize| {
        let c = all.iter().flat_map(|p| &p.0).map(|p| p[axis]);
        (
            c.clone().fold(f32::MAX, f32::min),
            c.fold(f32::MIN, f32::max),
        )
    };
    let (x, y) = (ends(0), ends(1));
    let k = (5. / (x.1 - x.0)).min(2.7 / (y.1 - y.0));
    let mid = vec2(x.0 + x.1, y.0 + y.1) / 2.;
    let at = |x: f32, y: f32, h: f32| vec3((x - mid.x) * k, h, (mid.y - y) * k);
    s.at = Mat4::from_rotation_y(0.28 * (t * 0.7).sin() * (1. - ease(open * 1.8)));
    let high = 0.16 + 0.12 * ease(open * 1.8);
    for (ring, tris) in &all {
        for (a, b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
            let p = [
                at(a[0], a[1], 0.),
                at(b[0], b[1], 0.),
                at(b[0], b[1], high),
                at(a[0], a[1], high),
            ];
            s.face(&p, 0xe3c48d, 1.)
        }
        let green = s.shade(Vec3::Y, 0x86dba6, 1.);
        for tri in tris {
            s.fan(&tri.map(|j| at(ring[j][0], ring[j][1], high)), &[green; 3])
        }
    }
    for (j, c) in list(&v["kota"]).iter().enumerate() {
        let o = at(num(&c[2]), num(&c[3]), high);
        s.bar(o, o + Vec3::Y * 0.42, 0.02, DARK);
        s.ball(o + Vec3::Y * 0.48, 0.1, KEYS[j % 4]);
        let word = c[if open > 0.4 { 1 } else { 0 }].as_str().unwrap_or("");
        if !word.is_empty() {
            s.say(o + Vec3::Y * 0.8, word, 21.)
        }
    }
    s.at = Mat4::IDENTITY;
    let o = vec3(-3.7, 0., 1.3);
    s.turned(3, o, -Vec3::Z, (0.2, 0.), 0.7, 0xff6b6b);
    s.say(o - Vec3::Z * 1.15, "U", 21.)
}

/// Draws the model in `r`. `open` is 0 before the answer and grows to 1 while the proof runs.
pub fn draw(a: &Art, v: &Value, r: Rect, open: f32) {
    let mut s = Scene {
        v: vec![],
        i: vec![],
        at: Mat4::IDENTITY,
        sun: vec3(0.35, 0.8, 0.5).normalize(),
        dim: 0.5,
        px: 60.,
        words: vec![],
    };
    let t = a.t;
    let name = v["model"].as_str().unwrap_or("");
    // Only a plain backdrop: numbers and tools of the usual one look like a part of the puzzle.
    let night = name == "planet" || name == "bulan";
    round(
        grow(r, 3.),
        17.,
        col(if night { 0x26305a } else { 0xd9ecfc }),
    );
    if !night {
        draw_circle(r.center().x, r.center().y, r.h * 0.47, clear(SNOW, 0.45))
    }
    // Sizes are known only after building, so the camera comes from a fixed table.
    let tall = r.w / r.h;
    let (up, high, wide): (f32, f32, f32) = match name {
        "tumpukan" => {
            let rows = list(&v["tinggi"]);
            let w = (rows.len() as f32).hypot(list(&rows[0]).len() as f32);
            let h = rows
                .iter()
                .flat_map(|r| list(r))
                .map(num)
                .fold(1., f32::max);
            let e = ease(open * 1.6);
            let up = if v["depan"] == true {
                0.55 * (1. - e)
            } else if v["atas"] == true {
                0.55 + 0.95 * e
            } else {
                0.55
            };
            (up, h * 1.4 + w * 0.4, w + 1.2)
        }
        "jaring" => (0.95, 3.4, 4.6),
        "roda" => {
            let n = list(&v["gigi"]).iter().map(num);
            (
                0.05,
                n.clone().fold(0., f32::max) * 0.11 + 0.75,
                n.sum::<f32>() * 0.11 + 0.8,
            )
        }
        "timbangan" => (0.2, 2.5, 4.9),
        "tuas" => (0.28, 2.1, 5.2),
        "planet" => (0.5, 6.6, 12.),
        "bulan" => (0., 2.75, 3.),
        "jam" => (0.06, 2.95, 3.),
        "zat" => (0.3, 3.4, 3.7),
        "robot" => {
            let (w, h) = cell(&v["petak"]);
            (0.95, h as f32 * 0.98 + 0.6, w as f32 + 0.8)
        }
        "pecahan" => (0.72, 2.9, 3.8),
        "dadu" => (0.6, 2., list(&v["dadu"]).len() as f32 * 1.75 + 0.4),
        "kartu" => {
            let wide: f32 = list(&v["kartu"]).iter().map(|w| card(w) + 0.14).sum();
            (0.1, 1.55, wide + 0.4)
        }
        "batang" => {
            let most = list(&v["nilai"]).iter().map(num).fold(0., f32::max);
            let n = list(&v["nilai"]).len() as f32;
            // Room for the numbers above, the names below and the outcome under them.
            let tower = most / num(&v["skala"]) * BLOCK + 1.35;
            (0.16, tower / (1. - HANG / r.h), n * 1.6 + 4.4)
        }
        "balap" => (0.72, list(&v["mobil"]).len() as f32 * 0.6 + 1.1, 7.6),
        "gelas" => {
            let n = list(&v["isi"]).len() + usize::from(v["gabung"] == true);
            (0.14, 3.35, n as f32 * 2. + 0.8)
        }
        "apung" => (0.24, 3.1, 4.),
        "pulau" => (0.95, 3.1, 8.),
        "rangkaian" => (0.75, list(&v["cabang"]).len() as f32 * 0.75 + 1.75, 5.1),
        _ => (0.35, 3., 3.8),
    };
    let fov: f32 = 0.5;
    let size = high.max(wide / tall);
    let far = size / 2. / (fov / 2.).tan() + 0.7;
    s.px = r.h / (2. * far * (fov / 2.).tan());
    let mid = match name {
        "planet" => -0.45,
        "robot" | "dadu" => 0.15,
        "jaring" | "pecahan" => 0.2,
        "tumpukan" => {
            let rows = list(&v["tinggi"]).iter();
            let lifted = v["depan"] != true && v["atas"] != true;
            rows.flat_map(|r| list(r)).map(num).fold(1., f32::max)
                * (0.5 + if lifted { 0.2 * open } else { 0. })
        }
        "roda" => (high - 0.75) / 2. + 0.12,
        "timbangan" => 1.05,
        "tuas" => 0.8,
        "bulan" => 1.3,
        "jam" => 1.35,
        "kartu" => 0.02,
        "batang" => {
            let tower = high * (1. - HANG / r.h) - 1.35;
            (tower / 2. + 0.06).min(size * (0.5 - HANG / r.h) - 0.6)
        }
        "balap" => 0.2,
        // The names under the glasses stay above the outcome.
        "gelas" => 0.73,
        "apung" => 1.3,
        "pulau" => 0.1,
        _ => 1.1,
    };
    // Wide cards spread the bars, so that their names have room. The left side is for the scale.
    let many = list(&v["nilai"]).len() as f32;
    let gap = ((size * tall - 4.4) / many).clamp(1.6, 2.4);
    // Floating blocks stand as far apart as their longest name asks for.
    let goods = list(&v["benda"]);
    let gap = match goods
        .iter()
        .filter_map(|b| b[0].as_str())
        .map(|w| w.chars().count())
        .max()
    {
        Some(long) => (long as f32 * 0.3)
            .min((size * tall - 1.) / goods.len() as f32)
            .max(1.3),
        None => gap,
    };
    let look = vec3(if name == "batang" { -2.1 } else { 0. }, mid, 0.);
    let dpi = screen_dpi_scale();
    let px = screen_width() * dpi / a.bounds.w;
    let camera = Camera3D {
        position: look + vec3(0., up.sin(), up.cos()) * far,
        target: look,
        up: Vec3::Y,
        fovy: fov,
        aspect: Some(tall),
        z_near: 0.5,
        z_far: 80.,
        viewport: Some((
            ((r.x - a.bounds.x) * px) as i32,
            ((a.bounds.y + a.bounds.h - r.y - r.h) * px) as i32,
            (r.w * px) as i32,
            (r.h * px) as i32,
        )),
        ..Default::default()
    };
    set_camera(&camera);
    // Nothing else in this game uses depth, so the frame starts with an old one.
    unsafe { get_internal_gl().quad_context.clear(None, Some(1.), None) };
    match name {
        "tumpukan" => stack(&mut s, v, t, open),
        "bangun" => body(&mut s, v, t, open),
        "jaring" => net(&mut s, v, t, open),
        "roda" => gears(&mut s, v, t, open),
        "timbangan" => scale(&mut s, v, t, open),
        "tuas" => lever(&mut s, v, t, open),
        "planet" => planets(&mut s, v, t, open),
        "bulan" => moon(&mut s, v, t),
        "zat" => matter(&mut s, v, t, open),
        "jam" => clock(&mut s, v, t, open),
        "robot" => robot(&mut s, v, t, open),
        "pecahan" => pie(&mut s, v, t, open),
        "dadu" => dice(&mut s, v, t, open),
        "rangkaian" => circuit(&mut s, v, t, open),
        "kartu" => cards(&mut s, v, t, open),
        "batang" => bars(&mut s, v, t, open, gap),
        "balap" => race(&mut s, v, t, open),
        "gelas" => glasses(&mut s, v, t, open),
        "apung" => floating(&mut s, v, t, open, gap),
        "pulau" => islands(&mut s, v, t, open),
        _ => {}
    };
    s.flush();
    let m = camera.matrix();
    a.flat();
    let mut taken = vec![];
    for (p, w, size) in &s.words {
        let q = m.project_point3(*p);
        let half = vec2(w.chars().count() as f32 * size * 0.28 + 8., size * 0.65);
        let half = half.min(r.size() / 2.);
        let at = vec2(r.x + (q.x + 1.) / 2. * r.w, r.y + (1. - q.y) / 2. * r.h);
        let at = at.clamp(r.point() + half, r.point() + r.size() - half);
        taken.push(center(at.x, at.y, half.x * 2., half.y * 2.));
        // "=" marks words that sit on the model without a plate.
        if let Some(w) = w.strip_prefix('=') {
            let wide = (w.chars().count() as f32 * size * 0.75).max(60.);
            let room = if ["batang", "apung"].contains(&name) {
                gap * s.px
            } else {
                wide
            };
            let wide = wide.min(room);
            a.label(w, at.x, at.y, wide, *size, INK);
            continue;
        }
        let wide = 16. + w.chars().count() as f32 * size * 0.56;
        let b = center(at.x, at.y, wide.max(size * 1.3), size * 1.3);
        round(b, size * 0.6, clear(SNOW, 0.93));
        a.label(w, at.x, at.y - 1., wide, *size, INK)
    }
    // The outcome in words, once the proof has been seen.
    if let Some(w) = v["hasil"].as_str().filter(|_| open > 0.55) {
        let wide = 26. + w.chars().count() as f32 * 14.;
        // These models carry their names along the bottom.
        let up = ["balap", "gelas", "apung"].contains(&name);
        let b = ribbon(r, wide, up, &taken);
        round(b, 17., col(SUN));
        a.label(w, b.center().x, b.center().y - 1., wide - 12., 25., INK)
    }
}

#[test]
fn ribbon_finds_a_free_corner() {
    let r = rect(0., 0., 549., 168.);
    let free = ribbon(r, 200., false, &[]);
    let next = ribbon(r, 200., false, &[free]);
    assert!(free.intersect(next).is_none() && free.x > 300. && free.y > 100.);
    // No free corner: the one with the smallest loss.
    let row = rect(0., 140., 549., 28.);
    let bit = rect(500., 10., 20., 20.);
    assert_eq!(ribbon(r, 200., false, &[row, bit]).point(), vec2(9., 8.));
}
