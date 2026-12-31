use crate::paint::BLUE;
use crate::{
    app::*,
    atlas,
    bank::*,
    cermat::{self, ASKS},
    menu::{player, SIDES},
    paint::*,
    peraga,
};
use macroquad::prelude::*;
const BOSS: u32 = 0x7454a6;
/// Sun yellow, dark enough for words on white.
const HONEY: u32 = 0x9c6410;
fn heart(x: f32, y: f32, full: bool) {
    for k in 0..=usize::from(!full) {
        let s = 1. - 0.28 * k as f32;
        let c = col(if k == 0 {
            if full {
                0xff8296
            } else {
                0xb4c0da
            }
        } else {
            SNOW
        });
        draw_circle(x - 5. * s, y - 3. * s, 6.5 * s, c);
        draw_circle(x + 5. * s, y - 3. * s, 6.5 * s, c);
        draw_triangle(
            vec2(x - 11. * s, y),
            vec2(x + 11. * s, y),
            vec2(x, y + 12. * s),
            c,
        )
    }
}
/// A written question on the current sky, with the owl beside or below it.
fn story(a: &Art, g: &Game, i: usize, prompt: &str, r: Rect) {
    let p = &g.player[i];
    a.scene(r, p.q.course, g.stage());
    // The owl visits every other question and reacts to the answer.
    let owl = (p.total + usize::from(p.feedback <= 0.) + i) % 2 == 0;
    let buddy = |r: Rect| {
        if p.feedback > 0. {
            let win = p.chosen == Some(p.q.correct);
            a.pose(r, if win { 2 } else { 5 }, 1. - p.feedback / 0.62)
        } else {
            a.buddy(r)
        }
    };
    let jawa = prompt.chars().any(|c| c >= '\u{a980}');
    // Long text keeps the whole width in a duel. Reading comes first.
    let rows: usize = prompt.lines().map(|s| s.chars().count().div_ceil(29)).sum();
    let bubble = if g.crib() || !owl || g.quiz.is_some() {
        grow(r, -13.)
    } else if !g.duel {
        buddy(center(r.center().x, r.y + r.h - 82., 158., 134.));
        rect(r.x + 26., r.y + 24., r.w - 52., r.h - 182.)
    } else if rows > 5 || jawa {
        grow(r, -13.)
    } else {
        buddy(center(r.x + 76., r.y + r.h - 74., 126., 107.));
        rect(r.x + 152., r.y + 15., r.w - 168., r.h - 36.)
    };
    let sum = prompt
        .chars()
        .all(|c| c.is_ascii_digit() || " .,()+-−–×÷:=?/·%".contains(c));
    panel(bubble, if sum { 0x4f9d8e } else { SNOW });
    a.text(
        prompt,
        grow(bubble, -9.),
        if prompt.chars().count() < 14 || g.crib() {
            62.
        } else {
            32.
        },
        if sum { SNOW } else { INK },
        false,
    )
}
pub fn visual(a: &Art, g: &Game, i: usize, r: Rect) -> Option<usize> {
    let p = &g.player[i];
    let q = &p.q;
    let v = &q.visual;
    let x = r.center().x;
    let y = r.center().y;
    round(r, 17., col(ICE));
    if v["pin"].is_object() || v["route"].is_array() || q.pins() {
        return atlas::draw(
            grow(r, -2.),
            v,
            &q.options,
            Some(p.cursor),
            if p.feedback > 0. {
                Some(q.correct)
            } else {
                None
            },
            &p.hidden,
            &a.font,
            a.t,
            if a.down { Some(a.mouse) } else { None },
        );
    } else if let Some(name) = v["photo"].as_str() {
        a.picture(name, grow(r, -4.))
    } else if let Some(key) = v["diagram"].as_str() {
        a.diagram(key, q.course, q.grade, grow(r, -2.))
    } else if q.audio().is_some() {
        let speaking = g.speaking.is_some_and(|who| who == i || who == 2);
        if speaking {
            round(r, 18., col(MINT))
        }
        for n in 0..31 {
            let f = n as f32;
            let d = if speaking {
                (f * 0.57 + a.t * 15.).sin().abs()
            } else {
                0.24 * (f * 0.58 + a.t * 3.).cos().abs()
            };
            let h = 12. + r.h * 0.32 * d;
            round(
                center(x + (f - 15.) * 11., y - 20., 7., h),
                3.5,
                col(if speaking { INK } else { 0x86bdea }),
            )
        }
        a.label(
            &format!(
                "{}   /   {}",
                match i {
                    _ if g.quiz.is_some() => "P1 dan P2",
                    0 => "P1",
                    _ => "P2",
                },
                if speaking {
                    "Dengarkan sekarang!"
                } else {
                    "Suara diputar otomatis"
                }
            ),
            x,
            y + r.h * 0.29,
            r.w - 30.,
            25.,
            INK,
        );
    } else if let Some(shop) = v["shop"].as_object() {
        let item = shop["item"].as_str().unwrap_or("");
        // shortcut: one dot is enough below a million, no card in the bank reaches it
        let rupiah = |key: &str| {
            let n = shop[key].as_i64().unwrap_or(0);
            match n / 1000 {
                0 => format!("Rp{n}"),
                k => format!("Rp{k}.{:03}", n % 1000),
            }
        };
        a.label(
            &format!("{} {item}", shop["qty"]),
            x,
            y - r.h * 0.27,
            r.w - 15.,
            34.,
            BLUE,
        );
        a.label(
            &format!("Harga satuan   {}", rupiah("price")),
            x,
            y,
            r.w - 15.,
            28.,
            INK,
        );
        a.label(
            &format!("Bayar   {}", rupiah("pay")),
            x,
            y + r.h * 0.25,
            r.w - 15.,
            28.,
            INK,
        );
    } else if v["peraga"].is_object() {
        let whole = if g.quiz.is_some() {
            cermat::SHOW
        } else {
            peraga::SHOW
        };
        let open = if p.feedback > 0. {
            ((whole - p.feedback) / peraga::SHOW).clamp(0., 1.)
        } else {
            0.
        };
        peraga::draw(a, &v["peraga"], grow(r, -3.), open)
    } else if let Some(prompt) = v["prompt"].as_str() {
        story(a, g, i, prompt, r)
    } else {
        a.scene(r, q.course, g.stage());
        a.buddy(grow(r, -11.))
    }
    None
}
/// Answer `k` as a button. `fb` shows how the answer was. True on a click.
pub fn choice(g: &Game, a: &Art, i: usize, k: usize, b: Rect, fb: bool) -> bool {
    let p = &g.player[i];
    let q = &p.q;
    let win = p.chosen == Some(q.correct);
    let (y, aw, ah) = (b.center().y, b.w, b.h);
    // Four of these stand in one row, so the letter leaves more room.
    let thin = aw < 200.;
    let hidden = p.hidden.contains(&k);
    let cursor = k == p.cursor && p.aim.is_none() && (!g.alt[i] || p.moved) && !fb;
    let right = fb && q.correct == k;
    let wrong = fb && !win && p.chosen == Some(k);
    // During the result only the right and the chosen answer keep a colour.
    let key = match (hidden, fb) {
        (true, _) => 0xf0f2f8,
        (_, false) => KEYS[k],
        _ if right => 0x7fdda8,
        _ if wrong => 0xff9c9c,
        _ => 0xe4e8f2,
    };
    let over = b.contains(a.mouse);
    if cursor || right {
        let edge = if right { 0x46b98a } else { SUN };
        round(grow(mv(b, 0., 1.5), 8.), 21., col(edge));
        round(grow(mv(b, 0., 1.5), 4.), 17., col(INK))
    } else if !hidden {
        round(grow(mv(b, 0., 2.), 1.5), 15., col(mix(key, INK, 0.25)))
    }
    let pale = match (cursor || right || wrong, over) {
        _ if hidden => 0.8,
        (true, _) => 0.3,
        (_, true) => 0.65,
        _ => 0.88,
    };
    round(b, 14., col(mix(key, SNOW, pale)));
    if hidden {
        return false;
    }
    // The letter sits on a block like the button that answers it.
    let kw = if thin { 40. } else { ah + 6. };
    round(rect(b.x, b.y, kw, ah), 14., col(key));
    draw_rectangle(b.x + kw - 14., b.y, 14., ah, col(key));
    a.label(
        ["A", "B", "C", "D"][k],
        b.x + kw / 2.,
        y - 1.,
        kw,
        ah * 0.66,
        INK,
    );
    if cursor && g.bout.is_none() {
        arrow(b.x - 17., y, 10., 0, col(INK))
    }
    let answer = if q.pins() && !fb {
        format!("Pin {}", ["A", "B", "C", "D"][k])
    } else {
        q.options[k].clone()
    };
    let gap = if thin { 5. } else { 11. };
    let ww = aw - kw - 2. * gap - if g.alt[i] && !thin { 44. } else { 0. };
    let jawa = answer.chars().any(|c| c >= '\u{a980}');
    a.text(
        &answer,
        center(
            b.x + kw + gap + ww / 2.,
            y,
            ww,
            ah + if jawa { 4. } else { -2. },
        ),
        if g.duel && !jawa { 25. } else { 32. },
        INK,
        !jawa,
    );
    if g.alt[i] {
        // After steering, A sends the highlighted answer.
        let steered = p.moved && !fb;
        let s = (ah * 0.78).min(if thin { 36. } else { 44. });
        let x = if thin { b.x + kw / 2. } else { b.x + aw - 32. };
        if steered && k == p.cursor {
            a.pad(0, x, y, s)
        } else if !steered || k != 0 {
            a.pad(k, x, y, s)
        }
    }
    over && a.down
}
/// The help still on offer in the strip `s`, or the open hint over `r`. True when it took a click.
pub fn aids(g: &mut Game, a: &Art, i: usize, s: Rect, r: Rect) -> bool {
    let p = &g.player[i];
    let q = &p.q;
    let mut help = None;
    let count = if g.mode == ModeKind::Survival { 2 } else { 3 };
    let keys = g.aid_keys(i);
    let (x, y, step) = (s.center().x, s.center().y, s.w / 3.);
    if p.hint > 0 {
        let box0 = center(r.center().x, r.center().y, r.w - 6., r.h - 6.);
        panel(box0, 0xfff3cc);
        a.text(&q.hints[p.hint - 1], grow(box0, -15.), 27., INK, false);
        if a.down && box0.contains(a.mouse) {
            help = Some(0)
        }
        if a.button(
            center(x, y, s.w.min(345.), s.h),
            &format!("{}   Petunjuk berikut / tutup", keys[0]),
            SUN,
            p.aim.is_some(),
            20.,
        ) {
            help = Some(0)
        }
    } else {
        for k in g.offers(i) {
            let bx = x + (k as f32 - (count - 1) as f32 / 2.) * step;
            let title = format!("{}  {}", keys[k], ["Petunjuk", "50 : 50", "Beku 5 dtk"][k]);
            let aim = p.aim == Some(k);
            let fill = if aim { SUN } else { ICE };
            if a.button(center(bx, y, step - 17., s.h), &title, fill, aim, 18.) {
                help = Some(k)
            }
        }
    }
    // In a duel on sticks a hand on the screen may not spend the help of a player.
    if let Some(k) = help.filter(|_| !g.duel || g.kb) {
        g.help(i, k)
    }
    help.is_some()
}
fn slot(g: &mut Game, a: &Art, i: usize) {
    let p = &g.player[i];
    let q = &p.q;
    let duel = g.duel;
    let x = if duel { 328. + 624. * i as f32 } else { 640. };
    let w = if duel { 600. } else { 1184. };
    let fill = SIDES[i];
    let left = x - w / 2.;
    let fb = p.feedback > 0.;
    let win = p.chosen == Some(q.correct);
    a.look.set(g.looks(Some(i)));
    let jiggle = if fb && !win {
        let left = p.feedback.min(0.62);
        (left * 65.).sin() * left * 5.
    } else {
        0.
    };
    // The crib takes the space above, so the card starts lower.
    let dy = if g.crib() { 226. } else { 0. };
    let card = rect(left, 102. + dy, w, 556. - dy);
    if fb {
        round(grow(card, 10.), 33., col(if win { MINT } else { ROSE }))
    } else if p.boss {
        round(grow(card, 10. + (a.t * 6.).sin()), 33., col(SUN));
        round(grow(card, 6.), 30., col(BOSS))
    }
    panel(card, PAPER);
    round(rect(left, card.y, w, 60.), 25., col(fill));
    draw_rectangle(left, card.y + 25., w, 27., col(fill));
    if p.boss {
        // The top edge keeps map pins and answers free.
        let s = 1. + 0.03 * (a.t * 6.).sin();
        let b = center(x, 99. + dy, 246. * s, 25. * s);
        round(grow(b, 3.), 15., col(SUN));
        round(b, 12., col(BOSS));
        for k in [-1., 1.] {
            a.crown(center(x + k * 101., 98. + dy, 24., 19.))
        }
        a.label("BOSS   500 poin", x, 99. + dy, 170., 20. * s, SUN)
    }
    round(center(left + 82., 130. + dy, 130., 37.), 18., col(INK));
    a.label(
        &format!("P{}   Kelas {}", i + 1, g.grade[i]),
        left + 82.,
        129. + dy,
        124.,
        20.,
        fill,
    );
    a.label(
        &format!("{} poin", p.score),
        left + 223.,
        130. + dy,
        145.,
        24.,
        INK,
    );
    if p.streak > 0 {
        let s = 27. + 2. * (a.t * 8.).sin();
        a.flame(center(left + 312., 129. + dy, s, s));
        a.label(&p.streak.to_string(), left + 338., 130. + dy, 27., 23., INK)
    }
    let mode = match g.mode {
        ModeKind::Survival => "".into(),
        ModeKind::Challenge => format!("x{:.1}", 1. + p.stage() as f32 * 0.1),
        _ => format!("{} benar", p.hits),
    };
    if g.mode == ModeKind::Survival {
        for j in 0..3 {
            heart(x + w / 2. - 225. + j as f32 * 27., 130. + dy, p.lives > j)
        }
    } else {
        a.label(&mode, x + w / 2. - 198., 130. + dy, 106., 22., BLUE)
    }
    let clock = p.time.ceil() as u32;
    round(
        center(x + w / 2. - 79., 130. + dy, 128., 41.),
        19.,
        col(if p.time < 6. {
            ROSE
        } else if p.freeze > 0. {
            SNOW
        } else {
            SUN
        }),
    );
    a.label(
        &format!("{:02}:{:02}", clock / 60, clock % 60),
        x + w / 2. - 79.,
        130. + dy,
        120.,
        27.,
        INK,
    );
    draw_rectangle(left, 153. + dy, w, 9., col(0xe8eef8));
    draw_rectangle(
        left,
        153. + dy,
        w * (p.time / g.seconds()).min(1.),
        9.,
        col(if p.time < 6. { 0xff8296 } else { 0x7fd8b4 }),
    );
    if p.done {
        let s = if g.crib() { 0.6 } else { 1. };
        a.buddy(center(x, 339. + dy * 0.6, 252. * s, 218. * s));
        a.label("Selesai!", x, 523. + dy * 0.22, w - 45., 47., INK);
        a.label(
            "Tunggu temanmu sebentar.",
            x,
            577. + dy * 0.18,
            w - 42.,
            25.,
            BLUE,
        );
        return;
    }
    let (r, ask, ax, ay, aw, ah, gap) = if g.crib() {
        let split = left + if duel { 238. } else { 530. };
        let right = left + w - 22.;
        (
            rect(left + 22., 440., split - left - 22., 206.),
            center(x, 412., w - 40., 38.),
            (split + 28. + right) / 2.,
            465.,
            right - split - 28.,
            43.,
            52.,
        )
    } else if duel {
        (
            center(x, 317., 555., 174.),
            center(x, 197., 561., 61.),
            x,
            447.,
            540.,
            46.,
            60.,
        )
    } else {
        (
            center(368., 424., 577., 376.),
            center(x, 198., 1116., 63.),
            925.,
            285.,
            506.,
            74.,
            93.,
        )
    };
    a.text(&q.text, ask, if duel { 27. } else { 33. }, INK, true);
    let mut selected = visual(a, g, i, r);
    for k in 0..4 {
        let b = center(ax + jiggle, ay + k as f32 * gap, aw, ah);
        if choice(g, a, i, k, b, fb) {
            selected = Some(k)
        }
    }
    if fb || p.cheer > 0. && p.hint == 0 {
        let win = win || !fb;
        let status = if win {
            let word = match p.gain {
                500.. => "Boss kalah!",
                101.. => "Combo!",
                _ => "Benar!",
            };
            format!("{word}   +{}", p.gain)
        } else if p.chosen.is_none() {
            "Waktu habis!".into()
        } else {
            "Belum tepat!".into()
        };
        let cheer = win && p.cheer > 0.;
        round(
            center(x, 692., w - 62., 40.),
            18.,
            col(if cheer {
                SUN
            } else if win {
                MINT
            } else {
                ROSE
            }),
        );
        a.label(&status, x, 692., w - 80., 26., INK);
        if cheer {
            for k in [-1., 1.] {
                star(x + k * 190., 692., 14., a.t * 5., col(ROSE))
            }
        }
    } else if aids(g, a, i, center(x, 691., 534., 35.), r) {
        selected = None
    }
    if let Some(k) = selected {
        if g.duel && !g.kb {
            if !g.player[i].hidden.contains(&k) {
                g.player[i].cursor = k;
                g.player[i].aim = None;
                g.player[i].moved = true
            }
        } else {
            g.answer(i, Some(k))
        }
    }
}
/// The button that asks for a break. A new round shows how long it stays shut.
pub fn pause(g: &mut Game, a: &Art, r: Rect, gap: &str, size: f32, fill: u32) {
    let (s, fill) = if g.calm > 0. {
        (format!("Jeda{gap}{}", g.calm.ceil()), 0xdfe6f2)
    } else if g.looks(Some(0)) == Look::Keys {
        (format!("Spasi{gap}Jeda"), fill)
    } else {
        (format!("START{gap}Jeda"), fill)
    };
    if a.button(r, &s, fill, false, size) {
        g.stop(2)
    }
}
/// A small stopwatch in the corner of whoever asked for a break. The teacher has both.
pub fn stopwatch(g: &Game, a: &Art, y: f32) {
    let Some((who, left)) = g.halt else { return };
    for i in (0..g.n()).filter(|&i| who == 2 || who == i) {
        let x = [90., 1190.][i];
        round(grow(center(x, y, 146., 56.), 4.), 32., col(SUN));
        round(center(x, y, 146., 56.), 28., col(PAPER));
        let named = who < 2 || !g.duel;
        if named {
            let c = [BLUE, 0xb8396b][i];
            a.label(["P1", "P2"][i], x - 47., y - 10., 40., 19., c)
        }
        a.label(
            "Jeda",
            x - 40.,
            y + if named { 11. } else { 0. },
            56.,
            17.,
            INK,
        );
        draw_circle_lines(x + 40., y, 21., 5., col(0xdfe6f2));
        let (n, end) = (30, left / HALT);
        for k in (0..n).filter(|&k| (k as f32) < end * n as f32) {
            let d = (k as f32 / n as f32 * 360. - 90.).to_radians();
            draw_circle(x + 40. + d.cos() * 21., y + d.sin() * 21., 2.8, col(ROSE))
        }
        a.label(&left.ceil().to_string(), x + 40., y - 1., 34., 30., INK)
    }
}
/// The screen edges beat red while the clock of a Tantangan round runs out.
fn alarm(g: &Game, a: &Art, i: usize) {
    let p = &g.player[i];
    if g.mode != ModeKind::Challenge || p.done || p.time > 20. {
        return;
    }
    // One beat a second, two in the last five. More than three flashes a second can
    // cause seizures. The clock drives it, so a frozen clock holds it still.
    let beat = p.time * if p.time > 5. { 1. } else { 2. };
    let glow = 0.5 + 0.5 * (beat * std::f32::consts::TAU).cos();
    let c = |k: f32| clear(0xff3b4e, k * (0.22 + 0.5 * glow * glow));
    let b = a.bounds;
    let (l, r) = match (g.duel, i) {
        (false, _) => (b.x, b.right()),
        (_, 0) => (b.x, 640.),
        _ => (640., b.right()),
    };
    // The rim glows and fades inwards. In a duel the middle of the screen stays free.
    let (side, high) = (b.x.abs() + 96., 74.);
    let (il, ir) = (
        if l < 640. { l + side } else { l },
        if r > 640. { r - side } else { r },
    );
    let (t, u) = (b.y, b.bottom());
    let rim = |x: f32| if x == 640. { 0. } else { 1. };
    let v = |x: f32, y: f32, k: f32| Vertex::new(x, y, 0., 0., 0., c(k));
    draw_mesh(&Mesh {
        vertices: vec![
            v(l, t, rim(l)),
            v(r, t, rim(r)),
            v(r, u, rim(r)),
            v(l, u, rim(l)),
            v(il, t + high, 0.),
            v(ir, t + high, 0.),
            v(ir, u - high, 0.),
            v(il, u - high, 0.),
        ],
        indices: (0..4u16)
            .flat_map(|k| {
                let n = (k + 1) % 4;
                [k, n, k + 4, n, n + 4, k + 4]
            })
            .collect(),
        texture: None,
    })
}
/// Crown with the number of correct answers left before the next Boss.
fn ahead(a: &Art, p: &Player, x: f32) {
    a.crown(center(x, 49., 30., 24.));
    let s = if p.boss {
        "BOSS!".into()
    } else {
        format!("{} lagi", 10 - p.hits % 10)
    };
    a.label(&s, x + 46., 50., 58., 20., HONEY)
}
/// Five seconds to put both thumbs in place. The question comes after "1".
pub fn countdown(g: &Game, a: &Art) {
    let n = g.count.ceil();
    let pop = (1. - (n - g.count) * 3.5).max(0.);
    let o = vec2(640., 374.);
    let at = |d: f32, r: f32| {
        let d = (d + a.t * 14.).to_radians();
        o + vec2(d.cos(), d.sin()) * r
    };
    for k in 0..12 {
        let d = k as f32 * 30.;
        draw_triangle(o, at(d - 7.5, 262.), at(d + 7.5, 262.), clear(SNOW, 0.2))
    }
    for (r, c) in [(176., INK), (166., SNOW), (150., KEYS[n as usize % 4])] {
        draw_poly(o.x, o.y, 64, r + 22. * pop * pop, 0., col(c))
    }
    a.figure(&n.to_string(), o.x, o.y, 210. + 90. * pop * pop, INK);
    for i in 0..g.n() {
        let x = 205. + 870. * i as f32;
        let r = center(x, 372., 336., 330.);
        a.look.set(g.looks(Some(i)));
        player(a, g, i, r);
        a.label(&format!("Kelas {}", g.grade[i]), x, 327., 300., 42., INK);
        let keys = match (g.kb && i == 1, g.kb, g.alt[i]) {
            (true, ..) => "1234",
            (_, true, _) => "ABCD",
            (.., true) => "ABXY",
            _ => "",
        };
        a.label(
            if keys.is_empty() {
                "Pilih dengan arah,"
            } else {
                "Jawab langsung dengan"
            },
            x,
            400.,
            300.,
            26.,
            BLUE,
        );
        for (k, c) in keys.chars().enumerate() {
            let x = x + (k as f32 - 1.5) * 66.;
            if keys == "ABXY" {
                a.pad(k, x, 464., 58.);
                continue;
            }
            round(center(x, 467., 58., 58.), 17., col(mix(KEYS[k], INK, 0.6)));
            round(center(x, 464., 58., 58.), 17., col(KEYS[k]));
            a.label(&c.to_string(), x, 463., 50., 36., INK)
        }
        if keys.is_empty() {
            a.label("lalu tekan", x, 436., 300., 26., BLUE);
            a.label("Ⓐ", x, 492., 200., 48., INK)
        }
    }
    if !g.duel {
        a.buddy(center(1062., 384., 330., 281.))
    }
    round(center(640., 655., 820., 48.), 24., col(PAPER));
    a.label(
        "Siapkan jempolmu! Tombol belum menjawab selama hitungan.",
        640.,
        654.,
        780.,
        23.,
        INK,
    )
}
pub fn draw(g: &mut Game, a: &Art) {
    let title = match g.seats[0] {
        _ if g.duel => "DUEL".into(),
        Some(id) => format!("SOLO {}", g.stick(id)),
        None => "SOLO".into(),
    };
    panel(center(573., 51., 1086., 58.), PAPER);
    a.mark(g.course, center(76., 46., 76., 60.));
    let play = g.mode as usize;
    a.label(
        &format!(
            "{title}    /    {}    /    {}",
            COURSES[g.course].1, MODE_NAMES[play]
        ),
        364.,
        50.,
        500.,
        25.,
        INK,
    );
    if g.duel && g.quiz.is_none() {
        for i in 0..2 {
            let x = 700. + 235. * i as f32;
            ahead(a, &g.player[i], x + 86.);
            let tag = if g.kb {
                if i == 0 {
                    "A B C D"
                } else {
                    "1 2 3 4"
                }
            } else if g.alt[i] {
                "ⒶⒷⓍⓎ"
            } else {
                "Arah + Ⓐ"
            };
            a.look.set(g.looks(Some(i)));
            a.label(
                &format!("P{}   {tag}", i + 1),
                x,
                50.,
                220.,
                22.,
                if i == 0 { BLUE } else { 0xb9476f },
            )
        }
    } else {
        let p = &g.player[0];
        a.label(
            &match &g.quiz {
                Some(b) => format!("Soal {} dari {ASKS}    /    {}", b.asked, p.q.topic),
                None => format!("Soal {}    /    {}", p.total + 1, p.q.topic),
            },
            812.,
            50.,
            370.,
            23.,
            HONEY,
        );
        if !g.duel {
            ahead(a, p, 1026.)
        }
    }
    pause(g, a, center(1195., 50., 115., 51.), "\n", 21., SUN);
    if g.count > 0. {
        countdown(g, a);
        return;
    }
    if g.crib() {
        a.crib(rect(28., 92., 1224., 216.))
    }
    if g.quiz.is_some() {
        cermat::draw(g, a)
    } else {
        for i in 0..g.n() {
            slot(g, a, i)
        }
    }
    for i in 0..g.n() {
        alarm(g, a, i)
    }
    stopwatch(g, a, 50.)
}
