use crate::paint::BLUE;
use crate::{
    app::*,
    atlas,
    bank::*,
    cermat,
    gambar::{self, Find},
    laga::{pop, shout, Laga},
    menu::{player, SIDES},
    paint::*,
    peraga,
    tokoh::HEROES,
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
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
/// Seconds that won points fly to the number, and that it takes to count them.
const FLY: f32 = 0.45;
const COUNT: f32 = 0.5;
const RAINBOW: [u32; 6] = [0xff7f7f, 0xffb35c, 0xffe066, 0x86e08a, 0x74bcff, 0xc495ff];
/// Colour of a heat. Only the hottest one wanders, `k` colours along the rainbow.
pub fn hue(now: usize, k: f32) -> u32 {
    match now {
        5 => {
            let n = k as usize;
            mix(RAINBOW[n % 6], RAINBOW[(n + 1) % 6], k.fract())
        }
        _ => [PAPER, 0xffb02e, 0xffa04d, 0xff7a3d, 0x4f8dff][now],
    }
}
/// Fire around the points, hotter with every right answer in a row. A miss leaves a
/// little smoke. `r` is as high as the largest flames get.
pub fn blaze(a: &Art, p: &Player, r: Rect) {
    let now = heat(p.streak);
    let chance = |n: usize, k: f32| ((n as f32 + 1.) * k).sin().abs() * 437.5 % 1.;
    let (x, foot) = (|f: f32| r.x + r.w * f, r.bottom());
    if now == 0 {
        let s = p.since / 1.2;
        for n in (0..6).filter(|_| p.was > 0 && s < 1.) {
            let side = 0.15 + 0.14 * n as f32 + 0.03 * (s * 5. + n as f32).sin();
            let up = r.h * (0.2 + s * (0.3 + 0.5 * chance(n, 12.9)));
            let size = r.h * (0.09 + 0.09 * chance(n, 3.7) + 0.1 * s);
            draw_circle(x(side), foot - up, size, clear(0x8d9ab8, 0.5 * (1. - s)))
        }
        return;
    }
    // Every right answer fans it for a moment.
    let tall = [0., 0., 0.66, 0.95, 0.95, 1.];
    let grown = tall[p.was] + (tall[now] - tall[p.was]) * (p.since / 0.4).min(1.);
    let high = r.h * grown * (1. + 0.12 * (-3. * p.since).exp());
    for (n, k) in [(1, 0.84), (3, 0.9), (0, 0.72), (2, 1.), (4, 0.78)] {
        if now < 2 {
            break;
        }
        // Slow waves only, nothing here may flicker.
        let wave = (a.t * (4. + n as f32 % 3.) + n as f32 * 2.4).sin();
        let (w, h) = (
            high * k * (0.84 - 0.05 * wave),
            high * k * (1. + 0.06 * wave),
        );
        let at = x((n as f32 + 0.5) / 5.) + 0.02 * r.h * wave;
        let core = if now == 4 { 0xe2f4ff } else { 0xffe98f };
        let c = if now == 5 { RAINBOW[n] } else { hue(now, 0.) };
        a.fire(rect(at - w / 2., foot - h, w, h), c, core)
    }
    for n in (0..4).filter(|_| now == 4) {
        let beat = (a.t * 5. + n as f32 * 1.7).sin();
        let s = r.h * (0.5 + 0.06 * beat);
        let (up, side) = ([0.3, 0.86, 0.9, 0.34][n], [0.02, 0.2, 0.76, 0.98][n]);
        a.icon(
            "kilat",
            center(x(side), foot - r.h * (up + 0.05 * beat), s, s),
        )
    }
    for n in 0..[0, 8, 4, 7, 6, 12][now] {
        let s = (a.t * (0.5 + 0.4 * chance(n, 3.7)) + chance(n, 78.2)).fract();
        let side = x(chance(n, 12.9)) + 0.1 * r.h * (s * 8. + n as f32).sin();
        let c = match now {
            4 => 0xfff08a,
            5 => RAINBOW[n % 6],
            _ => [0xffb02e, 0xffe066][n % 2],
        };
        let size = r.h * 0.14 * (PI * (0.2 + 0.8 * s)).sin();
        star(
            side,
            foot - r.h * (0.1 + 0.95 * s),
            size,
            a.t * 2. + n as f32,
            col(c),
        )
    }
}
/// Words with a white rim, to be read over the fire.
fn rim(a: &Art, s: &str, x: f32, y: f32, size: f32, c: u32) {
    for k in 0..8 {
        let d = Vec2::from_angle(k as f32 * TAU / 8.) * (1. + size * 0.06);
        a.figure(s, x + d.x, y + d.y, size, SNOW)
    }
    a.figure(s, x, y, size, c)
}
/// The number to show while points are on their way, and how far it jumps.
pub fn tally(p: &Player) -> (i32, f32) {
    if p.streak == 0 {
        return (p.score, 0.);
    }
    let s = ((p.since - FLY) / COUNT).clamp(0., 1.);
    let rest = (p.gain as f32 * (1. - s)) as i32;
    (p.score - rest / 10 * 10, (s * PI).sin())
}
pub fn score(a: &Art, p: &Player, x: f32, y: f32, size: f32) {
    let (n, jump) = tally(p);
    let c = if n < 0 { 0xc4405a } else { INK };
    rim(a, &n.to_string(), x, y, size * (1. + 0.3 * jump), c)
}
/// Won points fly in an arc from the answer to the number, with a tail of stars.
pub fn fly(a: &Art, p: &Player, from: Vec2, to: Vec2) {
    if p.streak == 0 || p.since >= FLY {
        return;
    }
    let at = |s: f32| {
        let s = s.max(0.);
        from.lerp(to, s * s * (3. - 2. * s)) - vec2(0., 50. * (s * PI).sin())
    };
    let s = p.since / FLY;
    for k in 1..5 {
        let (p, k) = (at(s - 0.08 * k as f32), k as f32);
        star(p.x, p.y, 17. - 3. * k, a.t * 5. + k, col(SUN))
    }
    let p2 = at(s);
    shout(a, &format!("+{}", p.gain), p2.x, p2.y, 44. - 8. * s, SUN)
}
/// A written question on the current sky, with the owl beside or below it.
fn story(a: &Art, g: &Game, i: usize, prompt: &str, r: Rect) {
    let p = &g.player[i];
    a.scene(r, p.q.course, g.stage());
    // Every other question has company: its own picture, or the owl that reacts to the answer.
    let owl = (p.total + usize::from(p.feedback <= 0.) + i) % 2 == 0;
    let buddy = |r: Rect| {
        if let Some(find @ (Find::Some(_) | Find::Topic(_))) = gambar::find(&p.q) {
            gambar::draw(a, g, i, r, &find)
        } else if p.feedback > 0. {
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
/// A chess board. Only the letter and the number of the piece are written beside it, so the child
/// counts the other squares. The answer slides the piece and writes the new ones.
fn chess(a: &Art, p: &Player, r: Rect) {
    let q = &p.q;
    let at = q.board();
    let s = (r.h - if at.is_some() { 48. } else { 20. }) / 8.;
    let edge = if at.is_some() { 30. } else { 0. };
    let (x, y) = (r.center().x - 4. * s + edge / 2., r.y + 9.);
    let spot = |c: [f32; 2]| center(x + (c[0] + 0.5) * s, y + (7.5 - c[1]) * s, s, s);
    round(grow(rect(x, y, 8. * s, 8. * s), 5.), 9., col(INK));
    let home = at.map(|(_, c)| c);
    for k in 0..64 {
        let c = [k % 8, k / 8];
        let tint = if (c[0] + c[1]) % 2 == 0 {
            0x8fcfae
        } else {
            0xfff4d6
        };
        let lit = home.map_or(0, |h| {
            usize::from(h[0] == c[0]) + usize::from(h[1] == c[1])
        });
        let b = spot(c.map(|n| n as f32));
        draw_rectangle(
            b.x,
            b.y,
            b.w + 0.5,
            b.h + 0.5,
            col(mix(tint, SUN, [0., 0.5, 1.][lit])),
        )
    }
    let Some((man, from)) = at else {
        const ROW: [usize; 8] = [1, 2, 3, 4, 5, 3, 2, 1];
        for k in 0..32 {
            let (n, white) = (k % 8, k < 16);
            let row = [0., 1., 7., 6.][k / 8];
            let man = if k / 8 % 2 == 0 { ROW[n] } else { 0 };
            a.chessman(man, white, grow(spot([n as f32, row]), -1.))
        }
        return;
    };
    let tag = |c: [usize; 2], fill: u32| {
        let b = spot(c.map(|n| n as f32));
        let (h, w) = (24., 28.);
        for (bx, by, s) in [
            (b.center().x, y + 8. * s + 20., (b'a' + c[0] as u8) as char),
            (x - 24., b.center().y, (b'1' + c[1] as u8) as char),
        ] {
            round(center(bx, by, w, h), 8., col(fill));
            a.label(&s.to_string(), bx, by - 1., w, 23., INK)
        }
    };
    let to = q.options.get(q.correct).and_then(|s| square(s));
    let to = to.filter(|_| p.feedback > 0.);
    let mut c = from.map(|n| n as f32);
    if to.is_none() {
        tag(from, SUN)
    }
    if let Some(to) = to {
        tag(to, 0x7fdda8);
        let go = ((1. - p.feedback / 0.62) * 1.6).clamp(0., 1.);
        for n in 0..2 {
            c[n] += (to[n] as f32 - c[n]) * go
        }
    }
    let hop = 2. * (a.t * 3.).sin().abs();
    a.chessman(man, true, grow(mv(spot(c), 0., -hop), 1.))
}
pub fn visual(
    a: &Art,
    g: &Game,
    i: usize,
    r: Rect,
    laga: Option<&mut Laga>,
) -> Option<usize> {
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
                    "Dengarkan baik-baik"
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
            &format!("Harga satu   {}", rupiah("price")),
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
    } else if q.topic == "Catur" {
        a.scene(r, q.course, g.stage());
        chess(a, p, r)
    } else {
        let n = p.card() + i;
        // The picture of a topic soon grows dull, so animals take most of its turns.
        let fits = |f: &Find| !matches!(f, Find::Topic(_)) || n % 3 == 0 || gambar::wild(q);
        let find = gambar::find(q).filter(fits);
        // Four pictures need a quiet wall behind them.
        if !matches!(find, Some(Find::Each(_))) {
            a.scene(r, q.course, g.stage())
        }
        match (find, laga) {
            (Some(find), _) => gambar::draw(a, g, i, r, &find),
            (_, Some(laga)) if (n % 3 > 0 || g.quiz.is_some()) && !gambar::wild(q) => {
                let right = g.player.iter().any(|p| p.chosen == Some(q.correct));
                let right = (p.feedback > 0.).then_some(right);
                let hero = (n * 2 / 3 + 4 * i + q.course) % HEROES.len();
                laga.friend(a, r, hero, p.cursor as f32, right)
            }
            _ => a.buddy(grow(r, -11.)),
        }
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
    let cursor = k == p.cursor && p.aim.is_none() && (!g.direct(i) || p.moved) && !fb;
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
    let ww = aw - kw - 2. * gap - if g.direct(i) && !thin { 44. } else { 0. };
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
    if g.direct(i) {
        // After steering, A sends the highlighted answer.
        let steered = p.moved && !fb;
        let s = (ah * 0.78).min(if thin { 36. } else { 44. });
        let x = if thin { b.x + kw / 2. } else { b.x + aw - 32. };
        if steered && k == p.cursor {
            a.pad(0, x, y, s)
        } else {
            let k = a.look.get().order()[k];
            if !steered || k != 0 {
                a.pad(k, x, y, s)
            }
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
            &format!("{}   Petunjuk lagi / tutup", keys[0]),
            SUN,
            p.aim.is_some(),
            20.,
        ) {
            help = Some(0)
        }
    } else {
        for k in g.offers(i) {
            let bx = x + (k as f32 - (count - 1) as f32 / 2.) * step;
            let title = format!("{}  {}", keys[k], ["Petunjuk", "50 : 50", "Stop waktu"][k]);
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
fn slot(g: &mut Game, a: &Art, i: usize, laga: &mut Laga) {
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
    } else if heat(p.streak) > 2 {
        // From far away the whole card glows.
        let c = hue(heat(p.streak), a.t * 0.5 + i as f32 * 2.);
        round(
            grow(card, 9. + (a.t * 3.).sin()),
            33.,
            col(mix(c, SNOW, 0.45)),
        );
        round(grow(card, 5.), 29., col(c))
    }
    panel(card, PAPER);
    round(rect(left, card.y, w, 60.), 25., col(fill));
    draw_rectangle(left, card.y + 25., w, 27., col(fill));
    blaze(a, p, rect(left + 146., 80. + dy, 206., 73.));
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
    let size = match p.score {
        10000.. => 27.,
        1000.. => 32.,
        _ => 36.,
    };
    score(a, p, left + 200., 129. + dy, size);
    rim(a, "poin", left + 261., 133. + dy, 19., INK);
    if p.streak > 1 {
        // From three in a row the number stands in the last flame of the fire.
        if p.streak == 2 {
            a.flame(center(left + 302., 129. + dy, 30., 30.))
        }
        rim(a, &p.streak.to_string(), left + 330., 130. + dy, 27., INK)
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
    let mut selected = visual(a, g, i, r, Some(laga));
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
                _ if p.lit().is_some() => p.lit().unwrap_or_default(),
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
        if cheer {
            shout(a, &status, x, 690., 32. * pop(p.since), SNOW);
            for k in [-1., 1.] {
                star(x + k * 220., 692., 14., a.t * 5., col(ROSE))
            }
        } else {
            a.label(&status, x, 692., w - 80., 26., INK)
        }
    } else if aids(g, a, i, center(x, 691., 534., 35.), r) {
        selected = None
    }
    let p = &g.player[i];
    fly(
        a,
        p,
        vec2(ax, ay + p.press as f32 * gap),
        vec2(left + 200., 129. + dy),
    );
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
                a.pad(a.look.get().order()[k], x, 464., 58.);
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
        "Siapkan jempolmu! Tunggu hitungannya selesai, ya.",
        640.,
        654.,
        780.,
        23.,
        INK,
    )
}
pub fn draw(g: &mut Game, a: &Art, laga: &mut Laga) {
    let title = match g.seats[0] {
        _ if g.duel => "BERDUA".into(),
        Some(id) => format!("SENDIRI {}", g.stick(id)),
        None => "SENDIRI".into(),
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
                Some(_) => p.q.topic.clone(),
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
        cermat::draw(g, a, laga)
    } else {
        for i in 0..g.n() {
            slot(g, a, i, laga)
        }
    }
    for i in 0..g.n() {
        alarm(g, a, i)
    }
    stopwatch(g, a, 50.)
}
