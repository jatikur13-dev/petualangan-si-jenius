use crate::paint::{BLUE, PINK};
use crate::{app::*, atlas, bank::*, paint::*};
use macroquad::prelude::*;
fn heart(x: f32, y: f32, full: bool) {
    for k in 0..=usize::from(!full) {
        let s = 1. - 0.28 * k as f32;
        let c = col(if k == 0 {
            if full {
                0xf04c6a
            } else {
                0x6e86a4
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
fn visual(a: &Art, g: &Game, i: usize, r: Rect) -> Option<usize> {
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
        a.diagram(key, q.course, g.grade[i], grow(r, -2.))
    } else if q.audio().is_some() {
        let speaking = g.speaking == Some(i);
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
                col(if speaking { INK } else { 0x5691bb }),
            )
        }
        a.label(
            &format!(
                "P{}   /   {}",
                i + 1,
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
        a.label(
            &format!("{} {item}", shop["qty"]),
            x,
            y - r.h * 0.27,
            r.w - 15.,
            34.,
            BLUE,
        );
        a.label(
            &format!("Harga satuan   Rp{}", shop["price"]),
            x,
            y,
            r.w - 15.,
            28.,
            INK,
        );
        a.label(
            &format!("Bayar   Rp{}", shop["pay"]),
            x,
            y + r.h * 0.25,
            r.w - 15.,
            28.,
            INK,
        );
    } else if let Some(prompt) = v["prompt"].as_str() {
        a.text(
            prompt,
            grow(r, -12.),
            if prompt.chars().count() < 14 {
                62.
            } else {
                32.
            },
            INK,
            false,
        )
    } else {
        a.buddy(grow(r, -11.))
    }
    None
}
fn slot(g: &mut Game, a: &Art, i: usize) {
    let p = &g.player[i];
    let q = &p.q;
    let duel = g.duel;
    let x = if duel { 328. + 624. * i as f32 } else { 640. };
    let w = if duel { 600. } else { 1184. };
    let fill = if i == 0 { SKY } else { PINK };
    let left = x - w / 2.;
    let fb = p.feedback > 0.;
    let win = p.chosen == Some(q.correct);
    let jiggle = if fb && !win {
        (p.feedback * 65.).sin() * p.feedback * 5.
    } else {
        0.
    };
    let card = center(x, 380., w, 556.);
    if fb {
        round(grow(card, 10.), 33., col(if win { MINT } else { ROSE }))
    }
    panel(card, PAPER);
    round(center(left + 82., 131., 130., 41.), 19., col(fill));
    a.label(
        &format!("P{}   Kelas {}", i + 1, g.grade[i]),
        left + 82.,
        130.,
        124.,
        20.,
        INK,
    );
    a.label(
        &format!("{} poin", p.score),
        left + 223.,
        130.,
        145.,
        24.,
        INK,
    );
    let mode = match g.mode {
        ModeKind::Survival => "".into(),
        ModeKind::Challenge => format!("x{:.1}", 1. + p.stage() as f32 * 0.1),
        ModeKind::Learn => format!("{} benar", p.hits),
    };
    if g.mode == ModeKind::Survival {
        for j in 0..3 {
            heart(x + w / 2. - 225. + j as f32 * 27., 130., p.lives > j)
        }
    } else {
        a.label(&mode, x + w / 2. - 198., 130., 106., 22., BLUE)
    }
    let clock = p.time.ceil() as u32;
    round(
        center(x + w / 2. - 79., 130., 128., 41.),
        19.,
        col(if p.time < 6. {
            ROSE
        } else if p.freeze > 0. {
            SKY
        } else {
            SUN
        }),
    );
    a.label(
        &format!("{:02}:{:02}", clock / 60, clock % 60),
        x + w / 2. - 79.,
        130.,
        120.,
        27.,
        INK,
    );
    round(center(x, 161., w - 31., 7.), 4., col(0xd3dee9));
    round(
        rect(
            left + 15.5,
            157.5,
            (w - 31.) * (p.time / g.seconds()).min(1.),
            7.,
        ),
        4.,
        col(if p.time < 6. { ROSE } else { 0x03b79a }),
    );
    if p.done {
        a.buddy(center(x, 339., 252., 218.));
        a.label("Selesai!", x, 523., w - 45., 47., INK);
        a.label("Tunggu temanmu sebentar.", x, 577., w - 42., 25., BLUE);
        return;
    }
    let (r, ask, ax, ay, aw, ah, gap) = if duel {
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
            917.,
            286.,
            500.,
            64.,
            94.,
        )
    };
    a.text(&q.text, ask, if duel { 27. } else { 33. }, INK, true);
    let mut selected = visual(a, g, i, r);
    let mut help = None;
    for k in 0..4 {
        let y = ay + k as f32 * gap;
        let b = center(ax + jiggle, y, aw, ah);
        let hidden = p.hidden.contains(&k);
        let cursor = k == p.cursor && (!g.alt[i] || p.moved) && !fb;
        let right = fb && q.correct == k;
        let wrong = fb && !win && p.chosen == Some(k);
        if cursor || right {
            round(
                grow(mv(b, 0., 1.), 6.),
                19.,
                col(if right { 0x02a57e } else { SUN }),
            )
        }
        let over = b.contains(a.mouse);
        round(
            grow(mv(b, 0., 1.5), 2.5),
            16.,
            col(if hidden { 0xe3eaf2 } else { INK }),
        );
        round(
            b,
            14.,
            col(if hidden {
                0xf4f5fa
            } else if right {
                MINT
            } else if wrong {
                ROSE
            } else if cursor {
                0xffedac
            } else if over {
                ICE
            } else {
                SNOW
            }),
        );
        if hidden {
            continue;
        }
        let badge = if g.alt[i] {
            [MINT, ROSE, SKY, SUN][k]
        } else {
            fill
        };
        let bx = b.x + 26.;
        round(center(bx, y, 36., ah.min(41.) - 6.), 14., col(badge));
        a.label(["A", "B", "C", "D"][k], bx, y, 31., 24., INK);
        let answer = if q.pins() && !fb {
            format!("Pin {}", ["A", "B", "C", "D"][k])
        } else {
            q.options[k].clone()
        };
        let ww = if g.alt[i] { aw - 161. } else { aw - 74. };
        a.text(
            &answer,
            center(b.x + 54. + ww / 2., y, ww, ah - 2.),
            if duel { 25. } else { 30. },
            INK,
            !answer.chars().any(|c| c >= '\u{a980}'),
        );
        if g.alt[i] {
            let steered = p.moved && !fb;
            a.label(
                if steered && k == p.cursor {
                    "A / silang"
                } else if steered && k == 0 {
                    ""
                } else {
                    ["A / silang", "B / bulat", "X / kotak", "Y / segitiga"][k]
                },
                b.x + aw - 54.,
                y,
                101.,
                18.,
                BLUE,
            )
        }
        if over && a.down {
            selected = Some(k)
        }
    }
    let count = if g.mode == ModeKind::Survival { 2 } else { 3 };
    if fb {
        let status = if win {
            if p.streak % 10 == 0 {
                "Hebat! 10 beruntun!"
            } else {
                "Benar!"
            }
        } else if p.chosen.is_none() {
            "Waktu habis!"
        } else {
            "Belum tepat!"
        };
        round(
            center(x, 692., w - 62., 40.),
            18.,
            col(if win { MINT } else { ROSE }),
        );
        a.label(status, x, 692., w - 80., 26., INK)
    } else if p.hint > 0 {
        let box0 = center(r.center().x, r.center().y, r.w - 6., r.h - 6.);
        panel(box0, 0xffefbf);
        a.text(&q.hints[p.hint - 1], grow(box0, -15.), 27., INK, false);
        if a.down && box0.contains(a.mouse) {
            help = Some(0);
            selected = None
        }
        if a.button(
            center(x, 691., 345., 35.),
            "LB   Petunjuk berikut / tutup",
            SUN,
            false,
            20.,
        ) {
            help = Some(0)
        }
    } else {
        for k in 0..count {
            let bx = x + (k as f32 - (count - 1) as f32 / 2.) * 178.;
            let title = [
                "LB  Petunjuk",
                "RB  50 : 50",
                if p.ice {
                    "LT  Beku 5 dtk"
                } else {
                    "Beku terpakai"
                },
            ][k];
            if a.button(center(bx, 691., 161., 35.), title, ICE, false, 18.) {
                help = Some(k)
            }
        }
    }
    if let Some(k) = help {
        g.help(i, k)
    }
    if let Some(k) = selected {
        if g.duel && !g.kb {
            if !g.player[i].hidden.contains(&k) {
                g.player[i].cursor = k;
                g.player[i].moved = true
            }
        } else {
            g.answer(i, Some(k))
        }
    }
}
pub fn draw(g: &mut Game, a: &Art) {
    let title = if g.duel { "DUEL" } else { "SOLO" };
    panel(center(573., 51., 1086., 58.), INK);
    let play = g.mode as usize;
    a.label(
        &format!(
            "{title}    /    {}    /    {}",
            COURSES[g.course].1, MODE_NAMES[play]
        ),
        333.,
        50.,
        578.,
        25.,
        PAPER,
    );
    if g.duel {
        for i in 0..2 {
            let x = 748. + 235. * i as f32;
            let tag = if g.kb {
                if i == 0 {
                    "A B C D"
                } else {
                    "1 2 3 4"
                }
            } else if g.alt[i] {
                "A B X Y"
            } else {
                "Arah + A"
            };
            a.label(
                &format!("P{}   {tag}", i + 1),
                x,
                50.,
                220.,
                22.,
                if i == 0 { SKY } else { PINK },
            )
        }
    } else {
        let p = &g.player[0];
        a.label(
            &format!("Soal {}    /    {}", p.total + 1, p.q.topic),
            865.,
            50.,
            465.,
            23.,
            SUN,
        )
    }
    if a.button(center(1195., 50., 115., 51.), "Jeda", SUN, false, 23.) {
        g.back();
        return;
    }
    for i in 0..g.n() {
        slot(g, a, i)
    }
}
