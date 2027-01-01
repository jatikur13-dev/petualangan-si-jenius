//! Small 3D painter for the fight: skinned animals, one arena and one batch of effects.
//! Colours come in as sRGB, light is added in linear space and the picture leaves as sRGB.
use crate::tokoh::{place, ARENAS, FARM, HEROES};
use macroquad::{
    miniquad::{RenderPass, *},
    prelude::*,
};
use miniz_oxide::inflate::decompress_to_vec_zlib_with_limit;
use std::{
    cell::RefCell,
    fs,
    ops::Range,
    path::{Path, PathBuf},
};

pub const BONES: usize = 26;
/// Side of the shadow map in texels, and how far from its centre it reaches in metres.
const MAP: u32 = 2048;
pub const REACH: f32 = 6.;
/// Towards the sun. The shaders repeat it.
const SUN: Vec3 = vec3(-0.4031, 0.735, 0.5453);
/// Room for one frame of effects. What does not fit is left out.
const ROOM: usize = 16384;

/// Triangles of one material that show or hide together.
struct Part {
    first: u32,
    count: u32,
    stuff: u32,
    group: u32,
}
/// A checked mesh file: a header, then the zipped differences between neighbours,
/// byte by byte. That is an eighth of the plain numbers.
struct Mesh {
    words: Vec<u32>,
    rest: Vec<Mat4>,
    len: Vec<f32>,
    parts: Vec<Part>,
    verts: Range<usize>,
    index: Range<usize>,
}
impl Mesh {
    fn read(data: &[u8]) -> Result<Mesh, &'static str> {
        let head: Vec<u32> = data
            .chunks_exact(4)
            .take(9 + BONES * 17 + 64 * 4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        let &[0x34444A50, bones, parts, verts, index, step, ref from @ ..] = &head[..] else {
            return Err("bukan berkas jala");
        };
        if bones != 0 && bones as usize != BONES {
            return Err("jumlah tulang salah");
        }
        let a = 9 + bones as usize * 17;
        let b = a + parts as usize * 4;
        if parts > 64 || head.len() < b || verts > 1 << 20 || index > 1 << 22 {
            return Err("ukuran tidak cocok");
        }
        let (n, m) = (verts as usize, index as usize);
        let body = decompress_to_vec_zlib_with_limit(&data[b * 4..], n * 25 + m * 4)
            .ok()
            .filter(|v| v.len() == n * 25 + m * 4)
            .ok_or("isi tidak utuh")?;
        let f = |w: &[u32]| w.iter().map(|&n| f32::from_bits(n)).collect::<Vec<_>>();
        let (step, from) = (f32::from_bits(step), f(&from[..3]));
        let mut words = vec![0; n * 7 + m];
        // `k` numbers of the plane at `at`, low bytes first.
        let read = |at: usize, k: usize, size: usize, i: usize| {
            (0..size).fold(0, |s, b| s | (body[at + b * k + i] as u32) << (8 * b))
        };
        for k in 0..3 {
            let mut sum = 0u32;
            for i in 0..n {
                sum = sum.wrapping_add(read(k * 3 * n, n, 3, i)) & 0xFF_FFFF;
                words[i * 7 + k] = (from[k] + sum as f32 * step).to_bits()
            }
        }
        for k in 0..16 {
            let mut sum = 0u8;
            for i in 0..n {
                sum = sum.wrapping_add(body[(9 + k) * n + i]);
                words[i * 7 + 3 + k / 4] |= (sum as u32) << (k % 4 * 8)
            }
        }
        let mut sum = 0u32;
        for i in 0..m {
            let z = read(25 * n, m, 4, i);
            sum = sum.wrapping_add((z >> 1) ^ (z & 1).wrapping_neg());
            words[n * 7 + i] = sum
        }
        let bone = head[9..a].chunks_exact(17);
        let mut parts: Vec<Part> = head[a..b]
            .chunks_exact(4)
            .map(|p| Part {
                first: p[0],
                count: p[1],
                stuff: p[2],
                group: p[3],
            })
            .collect();
        if parts
            .iter()
            .any(|p| p.first as u64 + p.count as u64 > index as u64 || p.stuff > 5 || p.group > 31)
        {
            return Err("bagian di luar batas");
        }
        if words[n * 7..].iter().any(|&i| i >= verts) {
            return Err("indeks di luar batas");
        }
        let far = |v: &[u32]| v[5].to_le_bytes().iter().any(|&i| i as usize >= BONES);
        if bones > 0 && words[..n * 7].chunks_exact(7).any(far) {
            return Err("tulang di luar batas");
        }
        // The sky goes last, so it only fills what nothing else covered.
        parts.sort_by_key(|p| p.stuff == 2);
        Ok(Mesh {
            rest: bone
                .clone()
                .map(|w| Mat4::from_cols_slice(&f(&w[..16])))
                .collect(),
            len: bone.map(|w| f32::from_bits(w[16])).collect(),
            parts,
            verts: 0..n * 7,
            index: n * 7..words.len(),
            words,
        })
    }
}
pub struct Model {
    pub rest: Vec<Mat4>,
    pub len: Vec<f32>,
    parts: Vec<Part>,
    verts: BufferId,
    index: BufferId,
}
impl Model {
    /// A model that is neither an animal nor an arena.
    pub fn read(path: &Path) -> Result<Model, String> {
        Model::load(unsafe { get_internal_gl() }.quad_context, path)
    }
    fn load(ctx: &mut dyn RenderingBackend, path: &Path) -> Result<Model, String> {
        let data = fs::read(path).map_err(|e| format!("{} • {e}", path.display()))?;
        let m = Mesh::read(&data).map_err(|e| format!("{} • {e}", path.display()))?;
        let mut buffer = |kind, r: Range<usize>| {
            ctx.new_buffer(
                kind,
                BufferUsage::Immutable,
                BufferSource::slice(&m.words[r]),
            )
        };
        Ok(Model {
            verts: buffer(BufferType::VertexBuffer, m.verts),
            index: buffer(BufferType::IndexBuffer, m.index),
            rest: m.rest,
            len: m.len,
            parts: m.parts,
        })
    }
}
pub struct Actor<'a> {
    pub model: &'a Model,
    /// Where it stands. A mirrored matrix is fine.
    pub place: Mat4,
    /// Skin matrices: posed bone times inverse of the resting bone.
    pub bones: &'a [Mat4],
    /// Bit n shows group n. Group 0 always shows.
    pub show: u32,
    /// 0 to 1, white when hit.
    pub flash: f32,
    /// Colour and strength of a glowing outline. Above 1 the whole body is a spirit that
    /// one can see through, solid at 2.
    pub glow: Vec4,
}
pub struct Cam {
    pub eye: Vec3,
    pub at: Vec3,
    /// Vertical angle in degrees.
    pub fov: f32,
    /// Radians. Positive leans the camera to its right.
    pub roll: f32,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Rock,
    Puff,
    Star,
    Burst,
    Glow,
    Shade,
    Ribbon,
    Ring,
}
struct Item {
    kind: Kind,
    at: Vec3,
    r: f32,
    width: f32,
    turn: Quat,
    c: Color,
    pts: Range<usize>,
}
/// The effects of one frame. Keep one and clear it, then it stops allocating.
#[derive(Default)]
pub struct Fx {
    items: Vec<Item>,
    pts: Vec<Vec3>,
}
impl Fx {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn clear(&mut self) {
        self.items.clear();
        self.pts.clear()
    }
    fn add(&mut self, kind: Kind, at: Vec3, r: f32, c: Color) -> &mut Item {
        self.items.push(Item {
            kind,
            at,
            r,
            width: 0.,
            turn: Quat::IDENTITY,
            c,
            pts: 0..0,
        });
        self.items.last_mut().unwrap()
    }
    /// Shaded ball of smoke or dust.
    pub fn puff(&mut self, at: Vec3, r: f32, c: Color) {
        self.add(Kind::Puff, at, r, c);
    }
    pub fn star(&mut self, at: Vec3, r: f32, turn: f32, c: Color) {
        self.add(Kind::Star, at, r, c).turn = Quat::from_rotation_z(turn)
    }
    /// Spiky hit mark. `c` is its outer layer, the inner ones get whiter.
    pub fn burst(&mut self, at: Vec3, r: f32, turn: f32, c: Color) {
        self.add(Kind::Burst, at, r, c).turn = Quat::from_rotation_z(turn)
    }
    /// Shock wave lying on the floor around `at`.
    pub fn ring(&mut self, at: Vec3, r: f32, width: f32, c: Color) {
        self.add(Kind::Ring, at, r, c).width = width
    }
    /// Mostly adds light, with a little cover so its colour survives a bright sky.
    pub fn glow(&mut self, at: Vec3, r: f32, c: Color) {
        self.add(Kind::Glow, at, r, c);
    }
    /// Swoosh through the points, from its fading tail to its head.
    pub fn ribbon(&mut self, pts: &[Vec3], width: f32, c: Color) {
        // Newest points win. Long trails would not add anything visible.
        let pts = &pts[pts.len().saturating_sub(64)..];
        if pts.len() < 2 {
            return;
        }
        let from = self.pts.len();
        self.pts.extend(pts);
        let to = self.pts.len();
        let item = self.add(Kind::Ribbon, pts[pts.len() / 2], 1., c);
        item.width = width;
        item.pts = from..to
    }
    pub fn rock(&mut self, at: Vec3, r: f32, turn: Quat, c: Color) {
        self.add(Kind::Rock, at, r, c).turn = turn
    }
    /// Soft purple blob on the floor. It ties a foot to the ground.
    pub fn shade(&mut self, at: Vec3, r: f32, a: f32) {
        self.add(Kind::Shade, at, r, Color::new(0.376, 0.227, 0.361, a));
    }
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Dot {
    at: Vec3,
    uv: Vec2,
    /// Kind, one pixel in uv units, and two numbers that depend on the kind.
    k: [f32; 4],
    c: Color,
}
/// Turns effects into triangles that face the camera.
#[derive(Default)]
struct Batch {
    dots: Vec<Dot>,
    index: Vec<u32>,
    order: Vec<(f32, usize)>,
}
/// An icosahedron with uneven corners passes for a stone: x, y, z and size of each corner.
const STONE: [f32; 48] = [
    -0.53, 0.85, 0., 1., 0.53, 0.85, 0., 0.86, -0.53, -0.85, 0., 0.92, 0.53, -0.85, 0., 1.06, 0.,
    -0.53, 0.85, 0.9, 0., 0.53, 0.85, 1.05, 0., -0.53, -0.85, 1., 0., 0.53, -0.85, 0.9, 0.85, 0.,
    -0.53, 1.04, 0.85, 0., 0.53, 0.93, -0.85, 0., -0.53, 0.88, -0.85, 0., 0.53, 1.02,
];
const FACETS: [usize; 60] = [
    0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1,
    8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1,
];
impl Batch {
    /// Two triangles between the last two pairs of dots.
    fn strip(&mut self) {
        let n = self.dots.len() as u32;
        self.index
            .extend([n - 4, n - 3, n - 2, n - 2, n - 3, n - 1])
    }
    /// `side` and `up` are the axes of the screen, `lens` is pixels per metre at one metre.
    fn build(&mut self, fx: &Fx, eye: Vec3, side: Vec3, up: Vec3, lens: f32) {
        self.dots.clear();
        self.index.clear();
        self.order.clear();
        // Far to near. Blobs on the floor lie under everything.
        self.order.extend(fx.items.iter().enumerate().map(|(i, x)| {
            let floor = if x.kind == Kind::Shade { 1e6 } else { 0. };
            (floor + eye.distance_squared(x.at), i)
        }));
        self.order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let sun = vec2(SUN.dot(side), SUN.dot(up)).normalize_or_zero();
        for i in 0..self.order.len() {
            // The longest effect takes 64 points times 3 steps times 2 dots.
            if self.dots.len() + 400 > ROOM {
                break;
            }
            let x = &fx.items[self.order[i].1];
            let kind = x.kind as u32 as f32;
            match x.kind {
                Kind::Rock => {
                    let corner = |i: usize| {
                        let s = &STONE[i * 4..];
                        x.at + x.turn * vec3(s[0], s[1], s[2]) * (s[3] * x.r)
                    };
                    for f in FACETS.chunks(3) {
                        let [a, b, c] = [f[0], f[1], f[2]].map(corner);
                        let n = (b - a).cross(c - a).normalize_or_zero();
                        if n.dot(eye - a) <= 0. {
                            continue;
                        }
                        let l = 0.6 + 0.46 * n.dot(SUN).max(0.) + 0.1 * n.y;
                        let c4 = Color::new(x.c.r * l, x.c.g * (l - 0.02), x.c.b * l, 1.);
                        let first = self.dots.len() as u32;
                        self.index.extend([first, first + 1, first + 2]);
                        self.dots.extend([a, b, c].map(|at| Dot {
                            at,
                            uv: Vec2::ZERO,
                            k: [kind, 0., 0., 0.],
                            c: c4,
                        }))
                    }
                }
                Kind::Ribbon => {
                    let p = &fx.pts[x.pts.clone()];
                    let steps = (p.len() - 1) * 3;
                    let mut was = p[0] - (p[1] - p[0]);
                    for s in 0..=steps {
                        let (j, f) = ((s / 3).min(p.len() - 2), s as f32 / 3.);
                        let f = f - j as f32;
                        let at = curve(
                            p[j.saturating_sub(1)],
                            p[j],
                            p[j + 1],
                            p[(j + 2).min(p.len() - 1)],
                            f,
                        );
                        let t = s as f32 / steps as f32;
                        let fat = (std::f32::consts::PI * (t * 0.92 + 0.04)).sin().powf(0.8);
                        let out = (at - was).cross(eye - at).normalize_or_zero()
                            * (x.width * fat * (0.35 + 0.65 * t));
                        was = at;
                        for e in [-1., 1.] {
                            self.dots.push(Dot {
                                at: at + out * e,
                                uv: vec2(e, t.powf(0.8)),
                                k: [6., 0., 1., 0.45],
                                c: x.c,
                            })
                        }
                        if s > 0 {
                            self.strip()
                        }
                    }
                }
                Kind::Ring => {
                    for s in 0..=64 {
                        let (z, w) = (s as f32 * std::f32::consts::TAU / 64.).sin_cos();
                        for e in [-1., 1.] {
                            // The outer edge is lifted, or a low camera would see no width.
                            let r = x.r + e * x.width * 0.5;
                            self.dots.push(Dot {
                                at: x.at + vec3(w * r, (e + 1.) * x.width * 0.3, z * r),
                                uv: vec2(e, 1.),
                                k: [6., 0., 0.4, 0.8],
                                c: x.c,
                            })
                        }
                        if s > 0 {
                            self.strip()
                        }
                    }
                }
                _ => {
                    // Room for rounded corners outside the radius of a star.
                    let grow = if x.kind == Kind::Star { 1.2 } else { 1. };
                    let l = x.turn.inverse() * sun.extend(0.);
                    let pixel = eye.distance(x.at) / (lens * x.r.max(1e-4));
                    for (u, v) in [(-1., -1.), (1., -1.), (-1., 1.), (1., 1.)] {
                        let p = x.turn * vec3(u, v, 0.) * (x.r * grow);
                        self.dots.push(Dot {
                            at: x.at
                                + if x.kind == Kind::Shade {
                                    vec3(p.x, 0., -p.y * 0.75)
                                } else {
                                    side * p.x + up * p.y
                                },
                            uv: vec2(u, v) * grow,
                            k: [kind, 1.5 * pixel, l.x, l.y],
                            c: x.c,
                        })
                    }
                    self.strip()
                }
            }
        }
    }
}
/// Smooth path from `b` to `c` (Catmull-Rom).
fn curve(a: Vec3, b: Vec3, c: Vec3, d: Vec3, t: f32) -> Vec3 {
    ((c - a) * t
        + (a * 2. - b * 5. + c * 4. - d) * (t * t)
        + (b * 3. - a - c * 3. + d) * (t * t * t))
        * 0.5
        + b
}

/// Uniforms of the solid shaders, in the order `Stage::new` lists them.
#[repr(C)]
struct Look {
    bones: [Mat4; BONES],
    view: Mat4,
    sun: Mat4,
    /// Camera and seconds.
    eye: Vec4,
    /// Material, -1 when mirrored, 1 for animals, flash.
    tone: Vec4,
    glow: Vec4,
    /// Colour of far things and the size of a floor tile.
    mist: Vec4,
    /// Where the mist starts and ends.
    far: Vec4,
}
/// Keep it. Animals stay loaded once seen, arenas take each other's place.
pub struct Stage {
    dir: PathBuf,
    fighter: [Option<Model>; HEROES.len()],
    arena: Option<(usize, Model, TextureId)>,
    map: TextureId,
    cast: (Pipeline, RenderPass),
    solid: Pipeline,
    cloth: Pipeline,
    spirit: Pipeline,
    air: Pipeline,
    batch: RefCell<Batch>,
    dots: BufferId,
    index: BufferId,
}
impl Stage {
    pub fn new(root: &Path) -> Result<Stage, String> {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        let side = TextureParams {
            width: MAP,
            height: MAP,
            min_filter: FilterMode::Nearest,
            mag_filter: FilterMode::Nearest,
            ..Default::default()
        };
        let map = ctx.new_render_texture(side);
        let depth = ctx.new_render_texture(TextureParams {
            format: TextureFormat::Depth,
            ..side
        });
        let pass = ctx.new_render_pass(map, Some(depth));
        let mut shader = |vertex, fragment, images: &[&str], uniforms| {
            ctx.new_shader(
                ShaderSource::Glsl { vertex, fragment },
                ShaderMeta {
                    images: images.iter().map(|s| s.to_string()).collect(),
                    uniforms: UniformBlockLayout { uniforms },
                },
            )
            .map_err(|e| e.to_string())
        };
        let look = || {
            vec![
                UniformDesc::new("bones", UniformType::Mat4).array(BONES),
                UniformDesc::new("view", UniformType::Mat4),
                UniformDesc::new("sun", UniformType::Mat4),
                UniformDesc::new("eye", UniformType::Float4),
                UniformDesc::new("tone", UniformType::Float4),
                UniformDesc::new("glow", UniformType::Float4),
                UniformDesc::new("mist", UniformType::Float4),
                UniformDesc::new("far", UniformType::Float4),
            ]
        };
        let cast = shader(SOLID_VERTEX, CAST, &[], look())?;
        let solid = shader(SOLID_VERTEX, SOLID, &["map", "ground"], look())?;
        let view = vec![UniformDesc::new("view", UniformType::Mat4)];
        let air = shader(AIR_VERTEX, AIR, &[], view)?;
        let skin = [
            VertexAttribute::new("pos", VertexFormat::Float3),
            VertexAttribute::new("nrm", VertexFormat::Byte4),
            VertexAttribute::new("col", VertexFormat::Byte4),
            VertexAttribute::new("bone", VertexFormat::Byte4),
            VertexAttribute::new("weight", VertexFormat::Byte4),
        ];
        let dot = [
            VertexAttribute::new("pos", VertexFormat::Float3),
            VertexAttribute::new("uv", VertexFormat::Float2),
            VertexAttribute::new("kind", VertexFormat::Float4),
            VertexAttribute::new("col", VertexFormat::Float4),
        ];
        let mut pipe = |dots: &[VertexAttribute], shader, cull_face, color_blend| {
            ctx.new_pipeline(
                &[BufferLayout::default()],
                dots,
                shader,
                PipelineParams {
                    cull_face,
                    depth_test: Comparison::LessOrEqual,
                    depth_write: true,
                    color_blend,
                    ..Default::default()
                },
            )
        };
        // Colours arrive multiplied by alpha, so one batch can both cover and add light.
        let mixed = BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        );
        let cast = pipe(&skin, cast, CullFace::Nothing, None);
        let spirit = pipe(&skin, solid, CullFace::Back, Some(mixed));
        let cloth = pipe(&skin, solid, CullFace::Nothing, None);
        let solid = pipe(&skin, solid, CullFace::Back, None);
        let air = pipe(&dot, air, CullFace::Nothing, Some(mixed));
        Ok(Stage {
            dir: root.join("assets/laga"),
            fighter: Default::default(),
            arena: None,
            map,
            cast: (cast, pass),
            solid,
            cloth,
            spirit,
            air,
            batch: RefCell::default(),
            dots: ctx.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Stream,
                BufferSource::empty::<Dot>(ROOM),
            ),
            index: ctx.new_buffer(
                BufferType::IndexBuffer,
                BufferUsage::Stream,
                BufferSource::empty::<u32>(ROOM * 3),
            ),
        })
    }
    /// Gets these ready. What is missing or broken is replaced by the first of its kind.
    pub fn load(&mut self, heroes: &[usize], arena: usize) -> Result<(), String> {
        let ctx = unsafe { get_internal_gl() }.quad_context;
        // A race shows six animals twice, so it has simpler ones.
        let light = if arena < ARENAS.len() || arena == FARM { "" } else { "ringan-" };
        let mut model = |kind: &str, file: &str, first: &str| {
            Model::load(ctx, &self.dir.join(format!("{kind}{file}.bin"))).or_else(|e| {
                eprintln!("{e}");
                Model::load(ctx, &self.dir.join(format!("{first}.bin")))
            })
        };
        for &k in heroes {
            if self.fighter[k].is_none() {
                self.fighter[k] = Some(model(light, HEROES[k].file, HEROES[0].file)?)
            }
        }
        if self.arena.as_ref().is_some_and(|a| a.0 == arena) {
            return Ok(());
        }
        let new = model("", place(arena).file, ARENAS[0].file)?;
        let name = |k: usize| self.dir.join(format!("lantai-{}.png", place(k).file));
        let floor = tiles(ctx, &name(arena)).or_else(|_| tiles(ctx, &name(0)))?;
        if let Some((_, old, floor)) = self.arena.replace((arena, new, floor)) {
            ctx.delete_buffer(old.verts);
            ctx.delete_buffer(old.index);
            ctx.delete_texture(floor)
        }
        Ok(())
    }
    pub fn arena(&self) -> Option<usize> {
        self.arena.as_ref().map(|a| a.0)
    }
    /// An animal that was loaded.
    pub fn hero(&self, k: usize) -> &Model {
        self.fighter[k].as_ref().expect("load it first")
    }
    fn paint(
        &self,
        ctx: &mut dyn RenderingBackend,
        m: &Model,
        floor: TextureId,
        show: u32,
        look: &mut Look,
        pipe: Option<&Pipeline>,
    ) {
        for p in &m.parts {
            if p.group > 0 && show >> p.group & 1 == 0 {
                continue;
            }
            ctx.apply_pipeline(match (pipe, p.stuff) {
                (Some(all), _) => all,
                (_, 5) => &self.cloth,
                _ => &self.solid,
            });
            if look.tone.y < 0. {
                // A mirror turns every triangle around. The next pipeline resets this.
                unsafe { gl::glFrontFace(gl::GL_CW) }
            }
            look.tone.x = p.stuff as f32;
            ctx.apply_bindings_from_slice(&[m.verts], m.index, &[self.map, floor]);
            ctx.apply_uniforms(UniformsSource::table(look));
            ctx.draw(p.first as i32, p.count as i32, 1)
        }
    }
    /// Fills the window. Draw the 2D parts after it.
    pub fn draw(&self, cam: &Cam, actors: &[Actor], fx: &Fx, t: f32) {
        let (w, h) = window::screen_size();
        let all = Rect::new(0., 0., w, h);
        self.part(all, Vec4::W * REACH, cam, actors, fx, t, true)
    }
    /// Fills a part of the window, in pixels from its top left corner. `sun` is the
    /// middle of the shadows and how far they reach.
    /// It borrows itself lightly, because the actors hold on to `fighter`.
    /// Without `land` the animals stand on whatever is painted there already.
    #[allow(clippy::too_many_arguments)]
    pub fn part(
        &self,
        r: Rect,
        sun: Vec4,
        cam: &Cam,
        actors: &[Actor],
        fx: &Fx,
        t: f32,
        land: bool,
    ) {
        let mut gl = unsafe { get_internal_gl() };
        gl.flush();
        let ctx = gl.quad_context;
        let (w, h) = (r.w, r.h);
        let ahead = (cam.at - cam.eye).normalize_or_zero();
        let Some((at, arena, floor)) = &self.arena else {
            return;
        };
        if w < 1. || h < 1. || ahead == Vec3::ZERO {
            return;
        }
        let place = place(*at);
        let up = Quat::from_axis_angle(ahead, cam.roll) * Vec3::Y;
        let side = ahead.cross(up).normalize_or_zero();
        let fov = cam.fov.to_radians();
        let view =
            Mat4::perspective_rh_gl(fov, w / h, 0.1, 400.) * Mat4::look_to_rh(cam.eye, ahead, up);
        let turn = Mat4::look_to_rh(Vec3::ZERO, -SUN, Vec3::Y);
        // Whole texels, or the edges of the shadows would crawl along with the middle.
        let (step, d) = (2. * sun.w / MAP as f32, sun.w);
        let c = turn.transform_point3(sun.truncate());
        let (x, y) = ((c.x / step).round() * step, (c.y / step).round() * step);
        let sun =
            Mat4::orthographic_rh_gl(x - d, x + d, y - d, y + d, -c.z - 12., -c.z + 12.) * turn;
        let mut look = Look {
            bones: [Mat4::IDENTITY; BONES],
            view: sun,
            sun: Mat4::from_translation(Vec3::splat(0.5))
                * Mat4::from_scale(Vec3::splat(0.5))
                * sun,
            eye: cam.eye.extend(t),
            tone: Vec4::ZERO,
            glow: Vec4::ZERO,
            mist: {
                let c = Color::from_hex(place.mist).to_vec().powf(2.2);
                c.truncate().extend(place.tile)
            },
            far: vec4(place.far[0], place.far[1], 0., 0.),
        };
        let pose = |look: &mut Look, a: &Actor| {
            for (i, m) in look.bones.iter_mut().enumerate() {
                *m = a.place * a.bones.get(i).copied().unwrap_or(Mat4::IDENTITY)
            }
            look.tone = vec4(0., a.place.determinant().signum(), 1., a.flash);
            look.glow = a.glow
        };
        let (spirits, actors): (Vec<&Actor>, Vec<&Actor>) =
            actors.iter().partition(|a| a.glow.w > 1.);
        ctx.begin_pass(Some(self.cast.1), PassAction::clear_color(1., 1., 1., 1.));
        for a in &actors {
            pose(&mut look, a);
            self.paint(ctx, a.model, *floor, a.show, &mut look, Some(&self.cast.0))
        }
        ctx.end_render_pass();
        ctx.begin_default_pass(PassAction::Clear {
            color: None,
            depth: Some(1.),
            stencil: None,
        });
        let foot = window::screen_size().1 - r.bottom();
        ctx.apply_viewport(r.x as i32, foot as i32, w as i32, h as i32);
        ctx.apply_scissor_rect(r.x as i32, foot as i32, w as i32, h as i32);
        look.view = view;
        // Near things first: what they cover is never shaded.
        for a in &actors {
            pose(&mut look, a);
            self.paint(ctx, a.model, *floor, a.show, &mut look, None)
        }
        look.bones[0] = Mat4::IDENTITY;
        look.tone = vec4(0., 1., 0., 0.);
        look.glow = Vec4::ZERO;
        if land {
            self.paint(ctx, arena, *floor, 0, &mut look, None)
        }
        for a in spirits {
            pose(&mut look, a);
            // First only its depth, or an arm in front of the body would count twice.
            for seen in [0, 1] {
                unsafe { gl::glColorMask(seen, seen, seen, seen) }
                self.paint(ctx, a.model, *floor, a.show, &mut look, Some(&self.spirit))
            }
        }
        let lens = h * 0.5 / (fov * 0.5).tan();
        let mut batch = self.batch.borrow_mut();
        batch.build(fx, cam.eye, side, side.cross(ahead), lens);
        if !batch.index.is_empty() {
            ctx.buffer_update(self.dots, BufferSource::slice(&batch.dots));
            ctx.buffer_update(self.index, BufferSource::slice(&batch.index));
            ctx.apply_pipeline(&self.air);
            ctx.apply_bindings_from_slice(&[self.dots], self.index, &[]);
            ctx.apply_uniforms(UniformsSource::table(&view));
            // miniquad drops the depth test along with depth writes, so only the mask is cut.
            unsafe { gl::glDepthMask(0) }
            ctx.draw(0, batch.index.len() as i32, 1);
            unsafe { gl::glDepthMask(1) }
        }
        ctx.end_render_pass()
    }
}
/// The picture that repeats over the fighting floor.
fn tiles(ctx: &mut dyn RenderingBackend, path: &Path) -> Result<TextureId, String> {
    let p = fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|b| {
            Image::from_file_with_format(&b, Some(ImageFormat::Png)).map_err(|e| e.to_string())
        })
        .map_err(|e| format!("{} • {e}", path.display()))?;
    let floor = ctx.new_texture(
        TextureAccess::Static,
        TextureSource::Bytes(&p.bytes),
        TextureParams {
            wrap: TextureWrap::Repeat,
            mipmap_filter: MipmapFilterMode::Linear,
            allocate_mipmaps: true,
            width: p.width as u32,
            height: p.height as u32,
            ..Default::default()
        },
    );
    ctx.texture_generate_mipmaps(floor);
    sharpen(ctx, floor);
    Ok(floor)
}
/// Asks for anisotropic filtering, which miniquad cannot. Cards without it ignore this.
fn sharpen(ctx: &mut dyn RenderingBackend, t: TextureId) {
    const BOUND: u32 = 0x8069;
    const ANISOTROPY: u32 = 0x84FE;
    let RawId::OpenGl(raw) = unsafe { ctx.texture_raw_id(t) };
    let mut old = 0;
    unsafe {
        gl::glGetIntegerv(BOUND, &mut old);
        gl::glBindTexture(gl::GL_TEXTURE_2D, raw);
        gl::glTexParameterf(gl::GL_TEXTURE_2D, ANISOTROPY, 8.);
        gl::glBindTexture(gl::GL_TEXTURE_2D, old as u32)
    }
}

const SOLID_VERTEX: &str = "#version 100
attribute vec3 pos;
attribute vec4 nrm, col, bone, weight;
uniform mat4 bones[26];
uniform mat4 view, sun;
uniform vec4 eye, tone, far;
varying vec3 at, normal, spot;
varying vec4 tint;
varying float fog;
vec3 linear(vec3 c) { return mix(c / 12.92, pow((c + .055) / 1.055, vec3(2.4)), step(.04045, c)); }
void main() {
    vec4 w = weight / 255.;
    vec3 p = pos;
    mat4 m = bones[0];
    if (tone.z > .5)
        m = bones[int(bone.x + .5)] * w.x + bones[int(bone.y + .5)] * w.y
          + bones[int(bone.z + .5)] * w.z + bones[int(bone.w + .5)] * w.w;
    else if (tone.x > 4.5) p.z += w.x * .09 * sin(eye.w * 2.6 + pos.y * 3.4 + pos.x * 2.);
    else if (tone.x > 2.5 && tone.x < 3.5) p.x += 2.5 * sin(eye.w * .05);
    else if (tone.x > 1.5 && tone.x < 2.5) p += eye.xyz;
    vec3 n = nrm.xyz / 127.5 - 1.;
    // Cofactors keep normals right on stretched arms, and the sign does on mirrored animals.
    normal = tone.y * (cross(m[1].xyz, m[2].xyz) * n.x + cross(m[2].xyz, m[0].xyz) * n.y
                     + cross(m[0].xyz, m[1].xyz) * n.z);
    at = (m * vec4(p, 1.)).xyz;
    tint = vec4(linear(col.rgb / 255.), col.a / 255.);
    spot = (sun * vec4(at + normal / max(length(normal), .0001) * .02, 1.)).xyz;
    gl_Position = view * vec4(at, 1.);
    fog = smoothstep(far.x, far.y, gl_Position.w);
}";
/// Depth spread over four bytes, because sampling a depth texture is not safe on every card.
const CAST: &str = "#version 100
precision highp float;
void main() {
    vec4 d = fract(gl_FragCoord.z * vec4(1., 255., 65025., 16581375.));
    gl_FragColor = d - d.yzww * vec4(1. / 255., 1. / 255., 1. / 255., 0.);
}";
const SOLID: &str = "#version 100
precision highp float;
uniform sampler2D map, ground;
uniform vec4 eye, tone, glow, mist;
varying vec3 at, normal, spot;
varying vec4 tint;
varying float fog;
const vec3 SUN = vec3(-.4031, .735, .5453), BACK = vec3(.4367, .499, -.7485);
vec3 linear(vec3 c) { return mix(c / 12.92, pow((c + .055) / 1.055, vec3(2.4)), step(.04045, c)); }
// Khronos PBR neutral tone mapping, then sRGB.
vec3 finish(vec3 c) {
    float x = min(c.r, min(c.g, c.b));
    c -= x < .08 ? x - 6.25 * x * x : .04;
    float p = max(c.r, max(c.g, c.b));
    if (p > .76) {
        float q = 1. - .0576 / (p - .52);
        c = mix(vec3(q), c * q / p, 1. / (.15 * (p - q) + 1.));
    }
    return mix(c * 12.92, 1.055 * pow(max(c, .0001), vec3(1. / 2.4)) - .055, step(.0031308, c));
}
// Share of sunlight that arrives: 16 looks at the map, blended so the edge has no steps.
float lit() {
    vec2 d = abs(spot.xy - .5);
    if (max(d.x, d.y) > .495) return 1.;
    vec2 q = spot.xy * 2048. - .5, f = fract(q), b = floor(q) + .5;
    float s = 0.;
    for (int y = -1; y < 3; y++) for (int x = -1; x < 3; x++) {
        vec4 z = texture2D(map, (b + vec2(x, y)) / 2048.);
        float w = (x < 0 ? 1. - f.x : x > 1 ? f.x : 1.) * (y < 0 ? 1. - f.y : y > 1 ? f.y : 1.);
        s += w * step(spot.z - .0006, dot(z, vec4(1., 1. / 255., 1. / 65025., 1. / 16581375.)));
    }
    return s / 9.;
}
void main() {
    float m = tone.x;
    vec3 c = tint.rgb;
    if (m > 1.5 && m < 2.5) {
        gl_FragColor = vec4(finish(c), 1.);
        return;
    }
    // A tongue pulled in has no length, so its normals may be zero.
    vec3 n = normal / max(length(normal), .0001), v = normalize(eye.xyz - at);
    if (m > 4.5 && dot(n, v) < 0.) n = -n;
    float shine = tint.a, spark = 0.;
    if (m > .5 && m < 1.5) {
        c *= linear(texture2D(ground, at.xz / mist.w).rgb);
        shine = .12;
    }
    if (m > 3.5 && m < 4.5) {
        vec2 p = at.xz * vec2(3.1, 1.3);
        float a = sin(p.x + p.y * 2. + eye.w * 1.1) + sin(p.y * 3.1 - p.x * 1.7 - eye.w * .8);
        float b = sin(p.y * 1.7 - p.x * 2.3 + eye.w * .6) + sin(p.x * 4. + p.y + eye.w * 1.3);
        n = normalize(n + .05 * vec3(a, 0., b));
        c *= 1. + .06 * a;
        spark = .35 * smoothstep(1.2, 4., a * b);
    }
    float sun = max(dot(n, SUN), 0.), back = max(dot(n, BACK), 0.);
    vec3 key = vec3(.859, .741, .577);
    if (sun > 0.) key *= mix(vec3(.34, .24, .37), vec3(1.), lit());
    vec3 light = key * sun + .35 * back + .15
               + .229 * mix(vec3(1., .716, .479), vec3(.775, .896, 1.), n.y * .5 + .5);
    // Even matt things mirror a little white light.
    vec3 q = c * light + .02 * sun + .014;
    float rim = 1. - max(dot(n, v), 0.);
    if (m > 2.5 && m < 3.5) q += .42 * vec3(.737, .855, 1.);
    else {
        float e = exp2(3. + 6. * shine), k = (.04 + .5 * shine * shine) * step(.004, shine);
        q += k * (key * step(.001, sun) * pow(max(dot(n, normalize(v + SUN)), 0.), e)
                + .5 * pow(max(dot(n, normalize(v + BACK)), 0.), e) * rim) + spark;
        if (tone.z > .5) q += .3 * rim * rim * rim * (.35 + .65 * clamp(n.y * .5 + .6, 0., 1.));
        q = mix(q, mist.rgb, fog);
    }
    q = finish(q);
    q = mix(q, vec3(1.), tone.w * .8);
    q = mix(q, glow.rgb, clamp(glow.w * (.12 + 1.2 * rim * rim), 0., 1.));
    float a = glow.w > 1. ? (glow.w - 1.) * (.5 + .5 * rim) : 1.;
    gl_FragColor = vec4(q * a, a);
}";
const AIR_VERTEX: &str = "#version 100
attribute vec3 pos;
attribute vec2 uv;
attribute vec4 kind, col;
uniform mat4 view;
varying vec2 u;
varying vec4 k, c;
varying float high;
void main() {
    u = uv;
    k = kind;
    c = col;
    high = pos.y;
    gl_Position = view * vec4(pos, 1.);
    // A nudge forward keeps marks on the floor from flickering.
    gl_Position.z -= .00005 * gl_Position.w;
}";
const AIR: &str = "#version 100
precision highp float;
varying vec2 u;
varying vec4 k, c;
varying float high;
// Distance to a five-pointed star of radius 1, by Inigo Quilez.
float star(vec2 p) {
    const vec2 a = vec2(.809017, -.587785), b = vec2(-.809017, -.587785);
    p.x = abs(p.x);
    p -= 2. * max(dot(a, p), 0.) * a;
    p -= 2. * max(dot(b, p), 0.) * b;
    p.x = abs(p.x);
    p.y -= .9;
    vec2 e = .52 * vec2(.587785, .809017) - vec2(0., 1.);
    float h = clamp(dot(p, e) / dot(e, e), 0., .9);
    return length(p - e * h) * sign(p.y * e.x - p.x * e.y) - .1;
}
// Depth inside a mark with 11 uneven spikes.
float spikes(vec2 p, float size, float turn) {
    const float half_step = .285599;
    float a = atan(p.y, p.x) + turn, i = floor(a / (2. * half_step) + .5);
    float t = abs(a - i * 2. * half_step), r = length(p);
    float tip = size * (1. - .084 * mod(3. * mod(i + 22., 11.), 5.));
    vec2 e = size * .52 * vec2(cos(half_step), sin(half_step)) - vec2(tip, 0.);
    vec2 q = r * vec2(cos(t), sin(t)) - vec2(tip, 0.);
    return (e.x * q.y - e.y * q.x) / length(e);
}
void main() {
    float a = c.a, r = length(u), e = k.y;
    vec3 q = c.rgb;
    if (k.x < .5) {
    } else if (k.x < 1.5) {
        a *= (1. - smoothstep(1. - e, 1., r)) * smoothstep(0., .05, high);
        float l = dot(vec3(u, sqrt(max(1. - r * r, 0.))), normalize(vec3(k.zw, .7)));
        q *= mix(vec3(.78, .69, .68), vec3(1., .99, .97), smoothstep(-.5, .95, l));
    } else if (k.x < 2.5) {
        float d = star(u);
        vec2 g = vec2(star(u + vec2(.02, 0.)), star(u + vec2(0., .02))) - d;
        float l = dot(g / max(length(g), .0001), k.zw), edge = smoothstep(-.3, -.02, d);
        q *= 1. + edge * (.24 * l - .06);
        q += .08 * (1. - edge) + .25 * edge * max(l - .3, 0.);
        a *= 1. - smoothstep(-e, 0., d);
    } else if (k.x < 3.5) {
        a *= smoothstep(0., e, spikes(u, 1., 0.));
        q = mix(q, mix(q, vec3(1.), .6), smoothstep(0., e, spikes(u, .74, .16)));
        q = mix(q, vec3(1.), smoothstep(0., e, spikes(u, .46, .32)));
    } else if (k.x < 4.5) {
        float g = max(1. - r, 0.);
        gl_FragColor = vec4(q, .5) * (a * g * g);
        return;
    } else if (k.x < 5.5) {
        a *= pow(max(1. - r, 0.), 1.5);
    } else {
        float x = abs(u.x);
        a *= u.y * (1. - smoothstep(k.w, 1., x));
        q = mix(q, vec3(1.), k.z * (1. - smoothstep(.2, .5, x)));
    }
    gl_FragColor = vec4(min(q, 1.) * a, a);
}";

#[cfg(test)]
mod tests {
    use super::*;
    use miniz_oxide::deflate::compress_to_vec_zlib;
    /// One bone set, one part, one triangle: the plain header and the body to be zipped.
    fn file() -> (Vec<u32>, Vec<u8>) {
        let mut w = vec![0x34444A50, BONES as u32, 1, 3, 3, 1f32.to_bits(), 0, 0, 0];
        for i in 0..BONES {
            w.extend(Mat4::IDENTITY.to_cols_array().map(f32::to_bits));
            w.push((i as f32).to_bits())
        }
        w.extend([0, 3, 0, 1]);
        let mut b = vec![0; 3 * 25 + 3 * 4];
        // Corners at x = 0, 1 and 2, each on the bone of its number, indices 0 1 2.
        for (plane, d) in [
            (0, [0, 1, 1]),
            (17, [0, 1, 1]),
            (21, [255, 0, 0]),
            (25, [0, 2, 2]),
        ] {
            b[plane * 3..plane * 3 + 3].copy_from_slice(&d)
        }
        (w, b)
    }
    fn read(w: &[u32], b: &[u8]) -> Result<Mesh, &'static str> {
        let mut all: Vec<u8> = w.iter().flat_map(|n| n.to_le_bytes()).collect();
        all.extend(compress_to_vec_zlib(b, 6));
        Mesh::read(&all)
    }
    #[test]
    fn mesh_files_are_checked() {
        let (w, b) = file();
        let m = read(&w, &b).unwrap();
        assert_eq!((m.rest.len(), m.len[25], m.parts.len()), (BONES, 25., 1));
        assert_eq!((m.verts.len(), m.index.len()), (21, 3));
        assert_eq!(m.words[m.index.clone()], [0, 1, 2]);
        assert_eq!(
            [0, 1, 2].map(|i| f32::from_bits(m.words[i * 7])),
            [0., 1., 2.]
        );
        assert_eq!((m.words[2 * 7 + 5], m.words[2 * 7 + 6]), (2, 255));
        assert!(Mesh::read(&[]).is_err() && read(&w, &b[1..]).is_err());
        let part = 9 + BONES * 17;
        // Magic, bone count, part count, vertex count, part length, material and group.
        for (at, bad) in [
            (0, 1),
            (1, 7),
            (2, u32::MAX),
            (3, u32::MAX),
            (part + 1, u32::MAX),
            (part + 2, 6),
            (part + 3, 40),
        ] {
            let mut w = w.clone();
            w[at] = bad;
            assert!(read(&w, &b).is_err(), "word {at} = {bad}")
        }
        // A bone and an index that do not exist.
        for at in [17 * 3, 25 * 3 + 2] {
            let mut b = b.clone();
            b[at] = 60;
            assert!(read(&w, &b).is_err(), "byte {at}")
        }
    }
    /// Every file that is there can be read, and fits the budget of a small computer.
    #[test]
    fn every_model_loads() {
        let dir = Path::new("assets/laga");
        for (file, bones) in HEROES
            .iter()
            .map(|h| (h.file, BONES))
            .chain(ARENAS.iter().chain(&crate::tokoh::TRACKS).map(|a| (a.file, 0)))
        {
            let data = fs::read(dir.join(format!("{file}.bin"))).expect(file);
            let m = Mesh::read(&data).expect(file);
            assert_eq!(m.rest.len(), bones, "{file}");
            assert!(m.index.len() < 520_000, "{file} {}", m.index.len());
            if bones == 0 {
                fs::metadata(dir.join(format!("lantai-{file}.png"))).expect(file);
            }
        }
        for file in ["panen", "panen-benda"] {
            let data = fs::read(dir.join(format!("{file}.bin"))).expect(file);
            let m = Mesh::read(&data).expect(file);
            assert!(m.index.len() < 520_000, "{file} {}", m.index.len())
        }
    }
}
