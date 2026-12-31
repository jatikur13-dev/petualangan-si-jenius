use crate::paint::{BLUE, PINK};
use crate::{app::*, bank::*, paint::*};
use macroquad::prelude::*;
use Page::*;
fn banner(a: &Art, s: &str) {
    a.label(s, 640., 84., 960., 54., INK);
    a.label(s, 640., 79., 960., 54., SNOW)
}
fn tip(a: &Art, s: &str) {
    round(center(640., 655., 1080., 48.), 24., col(INK));
    a.label(s, 640., 654., 1044., 22., PAPER)
}
pub fn menu(g: &mut Game, a: &Art, reader: &str) {
    let mut click = None;
    let mut btn = |k, r: Rect, s: &str, c, size| {
        if a.button(r, s, c, g.sel == k, size) {
            click = Some(k)
        }
    };
    match g.page {
        Home => {
            let x = 389.;
            let y = 198. + a.t.sin() * 4.;
            for (s, dy, size, c) in [
                ("Petualangan", -43., 81., SNOW),
                ("Si Jenius", 44., 115., SUN),
            ] {
                for (dx, h) in [(0., 9.), (-4., 4.), (4., 4.), (0., -4.)] {
                    a.label(s, x + dx, y + dy + h, 626., size, INK)
                }
                a.label(s, x, y + dy, 626., size, c)
            }
            a.buddy(center(x, 451., 365., 311.));
            for (x, y, r) in [(196., 376., 23.), (570., 459., 31.), (246., 534., 15.)] {
                star(x, y + 8. * a.t.cos(), r, a.t, col(SUN))
            }
            panel(rect(747., 95., 436., 488.), 0x1b497a);
            a.label("Ayo bermain!", 965., 145., 370., 38., SNOW);
            btn(0, center(965., 222., 350., 76.), "Main sendiri", SUN, 35.);
            btn(1, center(965., 323., 350., 76.), "Duel 2 pemain", MINT, 35.);
            btn(2, center(965., 412., 350., 57.), "Cara main", PAPER, 25.);
            for (k, x, label, on) in [(3, 872., "Musik", g.music), (4, 1057., "Efek", g.sound)] {
                btn(
                    k,
                    center(x, 502., 165., 54.),
                    &format!("{label}  {}", if on { "ON" } else { "OFF" }),
                    if on { SKY } else { PAPER },
                    22.,
                )
            }
            a.label(
                concat!("Versi ", env!("CARGO_PKG_VERSION")),
                108.,
                43.,
                170.,
                26.,
                PAPER,
            );
            btn(5, center(1065., 43., 154., 43.), "Layar penuh", PAPER, 19.);
            btn(6, center(1211., 43., 100., 43.), "Keluar", PINK, 19.);
            tip(a,&format!("{} stik terdeteksi    /    A atau Enter untuk pilih    /    RT atau R2    •    {}",g.devices.len(),style(g.alt[0])));
        }
        Grade | Mode | Level => {
            let (name, labels, desc) = match g.page {
                Grade => (
                    "Kamu kelas berapa?",
                    ["Kelas 4", "Kelas 5", "Kelas 6"],
                    ["Mulai menjelajah", "Siap naik tingkat", "Uji kemampuanmu"],
                ),
                Mode => (
                    "Pilih mode bermain",
                    MODE_NAMES,
                    [
                        "5 menit tanpa batas soal",
                        "Benar +1 dtk, salah -3 dtk",
                        "3 nyawa, 20 dtk tiap soal",
                    ],
                ),
                _ => (
                    "Seberapa cepat kamu?",
                    LEVELS,
                    ["3 menit", "2 menit", "1 menit"],
                ),
            };
            banner(a, name);
            a.buddy(center(640., 211., 176., 149.));
            for k in 0..3 {
                let x = 255. + 385. * k as f32;
                let c = [MINT, SUN, PINK][k];
                let r = center(x, 408., 339., 188.);
                btn(k, r, "", c, 32.);
                a.label(labels[k], x, 389., 315., 43., INK);
                a.label(desc[k], x, 451., 310., 23., BLUE);
                for i in 0..=k {
                    star(
                        x + (i as f32 - k as f32 / 2.) * 36.,
                        341.,
                        18.,
                        a.t * 0.6,
                        col(INK),
                    )
                }
            }
            tip(
                a,
                match g.page {
                    Grade => "Pilih dengan arah stik, lalu tekan A atau silang.",
                    Mode => "Soal berganti otomatis. Kumpulkan poin sebanyak mungkin!",
                    _ => "Setiap 5 soal, hitungan waktu makin cepat hingga 1,3 kali.",
                },
            )
        }
        Course | Chapter => {
            let jawa = g.page == Chapter;
            banner(
                a,
                if jawa {
                    "Pepak Bahasa Jawa"
                } else {
                    "Mau belajar apa?"
                },
            );
            let count = if jawa { 7 } else { 12 };
            let cols = if jawa { 3 } else { 4 };
            for k in 0..count {
                let row = k / cols;
                let col0 = k % cols;
                let x = if jawa && k == 6 {
                    640.
                } else {
                    640. + (col0 as f32 - (cols - 1) as f32 / 2.) * 289.
                };
                let y = 221. + row as f32 * 140.;
                let c = [MINT, SUN, SKY, PINK, LILAC, PAPER][(k + row) % 6];
                let label = if jawa { CHAPTERS[k] } else { COURSES[k].1 };
                btn(k, center(x, y, 261., 105.), "", c, 26.);
                round(center(x, y - 30., 49., 29.), 14., col(INK));
                a.label(&format!("{:02}", k + 1), x, y - 31., 42., 19., SNOW);
                a.label(label, x, y + 12., 238., 29., INK)
            }
            tip(
                a,
                if jawa {
                    "Buka Pepak untuk membaca contoh aksara, pasangan, dan kosakata."
                } else if g.duel {
                    "Kelas P1 dan P2 bisa berbeda. Pilih kelas di lobi stik."
                } else {
                    "Gunakan arah stik untuk memilih. Tekan A untuk masuk."
                },
            );
        }
        Book => {
            let page = &a.pepak[g.sel];
            banner(a, page[0].as_str().unwrap());
            panel(rect(128., 136., 1024., 451.), PAPER);
            a.label(page[1].as_str().unwrap(), 640., 173., 985., 25., INK);
            let rows = page[2].as_array().unwrap();
            let h = 316. / rows.len() as f32;
            for (i, row) in rows.iter().enumerate() {
                let y = 207. + (i as f32 + 0.5) * h;
                if i % 2 == 0 {
                    round(center(640., y, 980., h), 14., col(ICE))
                }
                let cells = row.as_array().unwrap();
                let w = 968. / cells.len() as f32;
                for (j, cell) in cells.iter().enumerate() {
                    a.text(
                        cell.as_str().unwrap(),
                        center(156. + (j as f32 + 0.5) * w, y, w - 8., h),
                        30.,
                        INK,
                        false,
                    )
                }
            }
            a.label(page[3].as_str().unwrap(), 640., 551., 976., 23., BLUE);
            btn(
                (g.sel + 8) % 9,
                center(225., 649., 200., 55.),
                "Sebelumnya",
                SKY,
                22.,
            );
            btn(
                (g.sel + 1) % 9,
                center(1055., 649., 200., 55.),
                "Berikutnya",
                SUN,
                22.,
            );
            panel(center(640., 649., 426., 54.), PAPER);
            a.label(
                &format!("Halaman {} dari 9   /   A untuk keluar", g.sel + 1),
                640.,
                649.,
                390.,
                20.,
                INK,
            );
        }
        Lobby => {
            banner(
                a,
                if g.resume {
                    "Sambungkan kembali stik"
                } else {
                    "Pilih dua stik pemain"
                },
            );
            a.label(
                &format!(
                    "Versi {}    /    {reader}    /    {} stik terdeteksi    /    {}",
                    env!("CARGO_PKG_VERSION"),
                    g.devices.len(),
                    COURSES[g.course].1
                ),
                640.,
                121.,
                1090.,
                20.,
                PAPER,
            );
            let mut sticks: Vec<_> = g.devices.iter().map(|d| d.0).collect();
            sticks.push(KEYBOARD);
            let n = sticks.len() as f32;
            let w = ((1156. - 12. * n) / n).min(236.);
            for (k, &id) in sticks.iter().enumerate() {
                let x = 640. + (k as f32 - (n - 1.) / 2.) * (w + 12.);
                let seat = g.seats.iter().position(|s| *s == Some(id));
                let press = g.ping.filter(|p| p.0 == id);
                if press.is_some() {
                    round(center(x, 154., w + 8., 42.), 21., col(SUN))
                }
                round(
                    center(x, 154., w, 34.),
                    17.,
                    col(seat.map_or(PAPER, |i| [SKY, PINK][i])),
                );
                let state = seat.map_or("tidak ikut".into(), |i| format!("P{}", i + 1));
                let key = press.map_or(String::new(), |p| format!("  ({:?})", p.1));
                a.label(
                    &format!("{}  {state}{key}", g.stick(id)),
                    x,
                    154.,
                    w - 16.,
                    19.,
                    INK,
                )
            }
            for i in 0..2 {
                let x = 342. + 596. * i as f32;
                let id = g.seats[i];
                let joined = id.is_some();
                panel(
                    center(x, 341., 548., 323.),
                    if joined { 0xe5fff4 } else { PAPER },
                );
                round(
                    center(x, 218., 221., 48.),
                    22.,
                    col(if g.sure[i] {
                        MINT
                    } else if joined {
                        SUN
                    } else {
                        SKY
                    }),
                );
                a.label(
                    &format!(
                        "P{}   {}",
                        i + 1,
                        match (joined, g.sure[i]) {
                            (true, true) => "TERKUNCI",
                            (true, _) => "KUNCI DULU",
                            _ => "BELUM MASUK",
                        }
                    ),
                    x,
                    218.,
                    218.,
                    23.,
                    INK,
                );
                let name = g
                    .devices
                    .iter()
                    .enumerate()
                    .find(|(_, d)| Some(d.0) == id)
                    .map(|(k, d)| format!("Stik {}   {}", k + 1, d.1))
                    .or((id == Some(KEYBOARD)).then(|| "Keyboard / stik mode keyboard".into()))
                    .unwrap_or_else(|| {
                        if i == 1 && g.seats[0].is_none() {
                            "Tunggu P1 masuk".into()
                        } else {
                            "Tekan A / silang di stikmu".into()
                        }
                    });
                a.label(&name, x, 268., 507., 28., INK);
                if !g.resume {
                    btn(4 + i * 2, center(x - 135., 330., 59., 44.), "<", SKY, 27.);
                    btn(5 + i * 2, center(x + 135., 330., 59., 44.), ">", SKY, 27.)
                }
                a.label(&format!("Kelas {}", g.grade[i]), x, 329., 181., 33., INK);
                btn(
                    8 + i,
                    center(x, 400., 402., 53.),
                    &format!("R2    /    {}", style(g.alt[i])),
                    if i == 0 { SKY } else { PINK },
                    22.,
                );
                a.label(
                    match (joined, g.sure[i]) {
                        (true, true) if g.resume => "Terkunci",
                        (true, true) => "Terkunci   /   B untuk mengubah",
                        (true, _) => "A atau START untuk mengunci   /   B untuk keluar",
                        _ => "Tekan A sekali untuk masuk, sekali lagi untuk mengunci",
                    },
                    x,
                    465.,
                    478.,
                    20.,
                    BLUE,
                )
            }
            btn(1, center(161., 562., 192., 53.), "Pilih ulang", PAPER, 22.);
            btn(2, center(379., 562., 205., 53.), "Ganti pembaca", ICE, 21.);
            btn(
                0,
                center(698., 562., 367., 62.),
                "START    Kunci dan mulai",
                if g.seats.contains(&None) { ICE } else { SUN },
                29.,
            );
            if g.seats == [None; 2] {
                btn(
                    3,
                    center(1063., 562., 281., 53.),
                    "Main pakai keyboard",
                    PAPER,
                    21.,
                )
            } else if g.resume {
                btn(10, center(1063., 562., 281., 53.), "Akhiri duel", PINK, 21.)
            }
            let extra = g.ping.filter(|p| g.outsider(p.0));
            let full;
            tip(
                a,
                match (g.seats, extra) {
                    ([None, _], _) => "P1, tekan A atau silang di stik yang mau dipakai.",
                    ([_, None], _) => "P2, tekan A atau silang di stik lain.",
                    (_, Some((id, _))) => {
                        let free = if id == KEYBOARD { "" } else { ", atau Y / segitiga di stikmu" };
                        full = format!("Kursi penuh, {}. Tekan B di stik yang tidak ikut{free}, lalu A.", g.stick(id));
                        &full
                    }
                    _ => "Cocokkan nomor stik, lalu kedua pemain tekan A atau START. Stik lain tidak bisa ikut campur.",
                },
            )
        }
        Help => {
            banner(a, "Cara bermain");
            panel(center(640., 362., 1060., 442.), PAPER);
            for (k,(head,desc)) in [
   ("Normal","Pilih A sampai D dengan arah stik. Tekan A Xbox atau silang PS untuk menjawab."),
   ("Alternate","Tekan langsung    A = A / silang       B = B / lingkaran       C = X / kotak       D = Y / segitiga"),
   ("Duel","Tekan A untuk masuk, pilih kelas, lalu A lagi untuk mengunci stikmu. Stik lain tidak bisa ikut campur."),
   ("Boss","Angka di samping mahkota adalah sisa jawaban benar menuju Boss 500 poin. Tiap 5 benar beruntun, bonus 250."),
   ("Bantuan","LB petunjuk, RB menghapus dua pilihan, LT membekukan waktu. Masing-masing hanya sekali per permainan. LT tidak ada di Survival."),
   ("Keyboard","P1 memakai A B C D, P2 memakai 1 2 3 4. Guru bisa menjeda dengan Spasi. F11 untuk layar penuh."),
   ("Listening","Dengarkan kata yang diputar otomatis. Jika berdua, lihat tanda P1 atau P2 saat suara diputar.")
  ].iter().enumerate(){
   let y=183.+k as f32*59.;round(center(250.,y,195.,46.),19.,col([MINT,SKY,SUN][k%3]));a.label(head,250.,y,178.,24.,INK);
   a.text(desc,center(730.,y,716.,56.),22.,INK,false)
  }
            tip(a, "Tekan B atau Esc untuk kembali ke menu.")
        }
        Pause => {
            banner(a, "Istirahat sebentar");
            a.buddy(center(640., 211., 184., 161.));
            let titles = [
                "Lanjut bermain",
                if g.music { "Musik ON" } else { "Musik OFF" },
                if g.sound { "Efek ON" } else { "Efek OFF" },
                "Ganti stik",
                "Lihat hasil",
                "Menu awal",
            ];
            for (k, title) in titles.iter().enumerate() {
                if k == 3 && !g.duel {
                    continue;
                }
                btn(
                    k,
                    center(
                        290. + 350. * (k % 3) as f32,
                        365. + 123. * (k / 3) as f32,
                        307.,
                        84.,
                    ),
                    title,
                    [MINT, SKY, SKY, PAPER, SUN, PINK][k],
                    29.,
                )
            }
            tip(a, "Waktu kedua pemain berhenti selama jeda.")
        }
        Result => {
            let title = if !g.duel {
                "Hasil petualangan"
            } else {
                match g.player[0].score.cmp(&g.player[1].score) {
                    std::cmp::Ordering::Equal => "Seri!",
                    std::cmp::Ordering::Greater => "P1 menang!",
                    _ => "P2 menang!",
                }
            };
            banner(a, title);
            a.buddy(center(330., 80., 126., 107.));
            for i in 0..g.n() {
                let x = if g.duel { 345. + 590. * i as f32 } else { 640. };
                let p = &g.player[i];
                panel(center(x, 344., 537., 393.), PAPER);
                a.label(
                    &format!("P{}    /    {}", i + 1, p.title()),
                    x,
                    200.,
                    490.,
                    37.,
                    INK,
                );
                star(x - 161., 282., 34., a.t, col(SUN));
                a.label(&format!("{} poin", p.score), x + 30., 277., 358., 52., BLUE);
                a.label(
                    &format!(
                        "{} benar dari {} soal    /    {}%",
                        p.hits,
                        p.total,
                        p.pct()
                    ),
                    x,
                    351.,
                    490.,
                    29.,
                    INK,
                );
                a.label(
                    &match p.bosses {
                        0 => format!("Terbaik   {} benar beruntun", p.best),
                        n => format!("Terbaik   {} beruntun    /    {n} Boss kalah", p.best),
                    },
                    x,
                    398.,
                    480.,
                    23.,
                    BLUE,
                );
                btn(
                    1 + i,
                    center(x, 475., 410., 54.),
                    &format!("Pembahasan   ({} salah)", p.mistakes.len()),
                    if i == 0 { SKY } else { PINK },
                    25.,
                )
            }
            btn(0, center(467., 620., 302., 67.), "Main lagi", SUN, 31.);
            btn(3, center(813., 620., 302., 67.), "Menu awal", MINT, 31.);
            if g.party > 0. {
                a.confetti(3.6 - g.party)
            }
        }
        Review => {
            let wrong = &g.player[g.review].mistakes;
            banner(a, &format!("Pembahasan P{}", g.review + 1));
            panel(center(640., 356., 1092., 446.), PAPER);
            if let Some((q, ans)) = wrong.get(g.sel) {
                let question = match q.visual["prompt"].as_str() {
                    Some(s) => format!("{s}\n{}", q.text),
                    None => q.text.clone(),
                };
                a.text(&question, center(640., 193., 1010., 105.), 29., INK, true);
                let old = ans.map(|i| q.options[i].as_str()).unwrap_or("Waktu habis");
                for (i, (title, v)) in
                    [("Jawabanmu", old), ("Jawaban tepat", &q.options[q.correct])]
                        .into_iter()
                        .enumerate()
                {
                    let x = 389. + 502. * i as f32;
                    round(
                        center(x, 310., 481., 119.),
                        20.,
                        col(if i == 0 { 0xffd1cd } else { MINT }),
                    );
                    a.label(title, x, 278., 434., 20., INK);
                    a.text(v, center(x, 329., 452., 73.), 29., INK, true)
                }
                a.text(&q.explain, center(640., 470., 990., 159.), 29., BLUE, false);
                let n = wrong.len();
                btn(
                    (g.sel + n - 1) % n,
                    center(273., 646., 251., 54.),
                    "Sebelumnya",
                    SKY,
                    26.,
                );
                btn(
                    (g.sel + 1) % n,
                    center(1007., 646., 251., 54.),
                    "Berikutnya",
                    SUN,
                    26.,
                );
                panel(center(640., 646., 245., 54.), PAPER);
                a.label(
                    &format!("{} dari {n}", g.sel + 1),
                    640.,
                    646.,
                    211.,
                    23.,
                    INK,
                )
            } else {
                a.label("Tidak ada jawaban salah.", 640., 344., 980., 43., INK)
            }
        }
        Error => {
            banner(a, "Periksa berkas game");
            panel(center(640., 341., 924., 300.), PAPER);
            a.text(&g.msg, center(640., 341., 845., 236.), 32., INK, false);
            tip(a, "Tekan Esc untuk kembali.")
        }
        Play => (),
    }
    if g.page != Home && a.button(center(88., 46., 133., 44.), "Kembali", PAPER, false, 21.) {
        g.back();
        return;
    }
    if let Some(k) = click {
        g.activate(k)
    }
}
pub fn style(alt: bool) -> &'static str {
    if alt {
        "Alternate   A B X Y"
    } else {
        "Normal   arah + A"
    }
}
