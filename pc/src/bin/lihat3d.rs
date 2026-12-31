//! Draws one scene of the 3D painter, saves it as a picture and quits.
//! `lihat3d <duel|arena|dekat|efek|kena|pose> [picture.png] [width height] [left right arena]`,
//! run from `pc/`. The last three are file names from `tokoh`.
#[path = "../tiga.rs"]
#[allow(dead_code)]
mod tiga;
#[path = "../tokoh.rs"]
#[allow(dead_code)]
mod tokoh;
use macroquad::{miniquad::gl, prelude::*};
use std::{path::Path, time::Instant};
use tiga::{Actor, Cam, Fx, Stage, BONES};

fn hex(n: u32) -> Color {
    Color::from_hex(n)
}
/// Every effect at once, laid out left to right.
fn every(fx: &mut Fx) {
    for i in 0..7 {
        let f = i as f32;
        let at = vec3(
            -2.6 + f * 0.16,
            0.09 + 0.06 * (i % 3) as f32,
            1. + 0.12 * (f * 2.3).sin(),
        );
        fx.puff(at, 0.17 - f * 0.012, hex(0xfff4dd))
    }
    fx.burst(vec3(0.02, 1.25, 0.6), 0.44, 0.2, hex(0xffc861));
    for i in 0..9 {
        let (s, c) = (i as f32 * 2.4 + 0.4).sin_cos();
        let d = 0.5 + 0.12 * (i % 3) as f32;
        let tint = if i % 2 == 0 { 0xffd257 } else { 0xffffff };
        fx.star(
            vec3(c * d, 1.25 + s * d, 0.7),
            0.05 + 0.025 * (i % 3) as f32,
            i as f32,
            hex(tint),
        )
    }
    let arc = |r: f32, from: f32, to: f32, at: Vec3| {
        std::array::from_fn::<Vec3, 14, _>(|i| {
            let (s, c) = (from + (to - from) * i as f32 / 13.).sin_cos();
            at + vec3(c * r, s * r, 0.)
        })
    };
    for i in 0..3 {
        let at = vec3(-0.75 + i as f32 * 0.12, 1.3 - i as f32 * 0.05, 0.8);
        fx.ribbon(&arc(0.72, 1.9, -0.75, at), 0.05, hex(0xffe28f))
    }
    fx.ribbon(&arc(0.6, -1.1, 1., vec3(1.9, 1., 0.8)), 0.11, hex(0xbcd8ff));
    for i in 0..5 {
        let y = 0.6 + i as f32 * 0.2;
        fx.ribbon(
            &[vec3(-2.7, y, 0.), vec3(-2., y, 0.), vec3(-1.4, y, 0.)],
            0.03,
            WHITE,
        )
    }
    for (r, c) in [(0.42, 0xffc37d), (0.78, 0xffffff), (1.16, 0xffc37d)] {
        fx.ring(vec3(1.2, 0.02, 0.5), r, 0.09, hex(c))
    }
    for i in 0..9 {
        let (s, c) = (i as f32 * 0.7 + 0.3).sin_cos();
        let r = 0.7 + 0.2 * (i % 3) as f32;
        let at = vec3(
            1.2 + c * r,
            0.2 + 0.16 * (i * 3 % 4) as f32,
            0.5 + s * r * 0.8,
        );
        let turn = Quat::from_euler(EulerRot::XYZ, i as f32, i as f32 * 2., 0.);
        fx.rock(at, 0.07 + 0.035 * (i * 5 % 4) as f32, turn, hex(0xd9b48c))
    }
    fx.glow(vec3(2.35, 1.7, 0.6), 0.5, hex(0xffd97d));
}
async fn run(args: Vec<String>) {
    let scene = args.get(1).map_or("duel", |s| s);
    let file = args.get(2).map_or("lihat3d.png", |s| s);
    let who = [5, 6].map(|n| {
        let file = args.get(n).map_or(tokoh::HEROES[n - 5].file, |s| s);
        tokoh::HEROES.iter().position(|h| h.file == file).unwrap()
    });
    let place = args.get(7).map_or("monas", |s| s);
    let place = tokoh::ARENAS.iter().position(|a| a.file == place).unwrap();
    let ready = Stage::new(Path::new(".")).and_then(|mut s| s.load(&who, place).map(|_| s));
    let stage = match ready {
        Ok(s) => s,
        Err(e) => {
            eprintln!("GALAT {e}");
            std::process::exit(1)
        }
    };
    // Skin matrices: at rest, or bent a little to prove that every bone moves its own part.
    let bones = [0, 1].map(|i| {
        let rest = &stage.hero(who[i]).rest;
        let mut skin = [Mat4::IDENTITY; BONES];
        if scene == "pose" {
            let mut bend = |from: usize, to: usize, m: Mat4| {
                let m = rest[from] * m * rest[from].inverse();
                skin[from..=to].iter_mut().for_each(|s| *s = *s * m)
            };
            bend(4, 6, Mat4::from_rotation_z(0.9));
            bend(
                5,
                6,
                Mat4::from_rotation_z(0.9) * Mat4::from_scale(vec3(1.4, 1., 1.)),
            );
            bend(7, 9, Mat4::from_rotation_z(-1.1));
            bend(21, 21, Mat4::from_scale(vec3(0.25, 1., 1.)));
            (16..21).for_each(|b| bend(b, 20, Mat4::from_rotation_z(-0.35)))
        }
        skin
    });
    let mut fx = Fx::new();
    let (mut gpu, mut cpu, mut all) = (vec![], vec![], vec![]);
    for frame in 0..90 {
        let t = 2. + frame as f32 / 60.;
        clear_background(BLACK);
        fx.clear();
        let x = [-1.12, 1.18];
        for (i, x) in x.into_iter().enumerate().filter(|_| scene != "arena") {
            let d = 1. - 2. * i as f32;
            fx.shade(vec3(x - 0.05 * d, 0.004, 0.), 0.85, 0.5);
            for (a, b) in [(0.42, -0.02), (-0.34, 0.1)] {
                fx.shade(vec3(x + a * d, 0.005, b), 0.36, 0.62)
            }
        }
        if scene == "efek" {
            every(&mut fx)
        }
        let cam = match scene {
            "dekat" => Cam {
                eye: vec3(-0.2, 1.3, 3.6),
                at: vec3(-0.2, 1.25, 0.),
                fov: 27.,
                roll: 0.08,
            },
            "pose" => Cam {
                eye: vec3(3.4, 1.9, 6.),
                at: vec3(0., 0.9, 0.),
                fov: 32.,
                roll: 0.,
            },
            _ => Cam {
                eye: vec3(0., 0.95, 7.7),
                at: vec3(0., 1.2, 0.),
                fov: 27.,
                roll: 0.,
            },
        };
        let hit = scene == "kena";
        let actors = [0, 1].map(|i| Actor {
            model: stage.hero(who[i]),
            place: Mat4::from_translation(vec3(x[i], 0., 0.))
                * Mat4::from_scale(vec3(1. - 2. * i as f32, 1., 1.))
                * Mat4::from_rotation_y(-0.42),
            bones: &bones[i],
            show: if scene == "pose" {
                0b1_0101_1000
            } else {
                0b1_0010_0110
            },
            flash: if hit && i == 1 { 0.7 } else { 0. },
            glow: if hit && i == 0 {
                vec4(1., 0.8, 0.3, 1.)
            } else {
                Vec4::ZERO
            },
        });
        let n = if scene == "arena" { 0 } else { 2 };
        let mut query = 0;
        unsafe {
            gl::glGenQueries(1, &mut query);
            gl::glBeginQuery(gl::GL_TIME_ELAPSED, query)
        }
        unsafe { gl::glFinish() }
        let start = Instant::now();
        stage.draw(&cam, &actors[..n], &fx, t);
        cpu.push(start.elapsed().as_secs_f64() * 1e3);
        unsafe { gl::glFinish() }
        all.push(start.elapsed().as_secs_f64() * 1e3);
        unsafe {
            gl::glEndQuery(gl::GL_TIME_ELAPSED);
            let mut ns = 0;
            gl::glGetQueryObjectui64v(query, gl::GL_QUERY_RESULT, &mut ns);
            gpu.push(ns as f64 / 1e6)
        }
        // A bit of 2D on top proves that macroquad still works after the painter.
        draw_text(scene, 8., 18., 20., DARKBLUE);
        if frame == 89 {
            set_default_camera();
            get_screen_data().export_png(file)
        }
        next_frame().await
    }
    let mid = |v: &mut Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    let (gpu, cpu, all) = (mid(&mut gpu), mid(&mut cpu), mid(&mut all));
    println!(
        "{scene} {}x{} GPU {gpu:.2} ms, CPU {cpu:.2} ms, until done {all:.2} ms, GL error {}",
        screen_width(),
        screen_height(),
        unsafe { gl::glGetError() }
    );
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let side = |i: usize, or| args.get(i).and_then(|s| s.parse().ok()).unwrap_or(or);
    let mut conf = Conf {
        window_title: "lihat3d".into(),
        window_width: side(3, 1280),
        window_height: side(4, 720),
        high_dpi: true,
        sample_count: 4,
        ..Default::default()
    };
    conf.platform.swap_interval = Some(0);
    macroquad::Window::from_config(conf, run(args))
}
