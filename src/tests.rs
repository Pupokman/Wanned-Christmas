use super::{art::*, config::Cfg, weather::Weather, *};
#[test]
fn roundtrip() {
    let mut c = Cfg::parse(
        "x=44\ny=329\nmodel=14\nfps=8\nbranches=6\nstar=5\nlocked=1\nheight=548\nwind=3\ncolor=5",
    );
    assert_eq!(c, Cfg::parse(&c.encode()));
    assert_eq!(c.model, 14);
    assert_eq!(c.height, 548);
    c = Cfg::parse("fps=0\nx=-420\ncount=123456\nmodel=31\nstar=x\nrate=50");
    assert_eq!((c.fps, c.x, c.count, c.model, c.rate), (5, -1, 250, 15, 2));
}
#[test]
fn bounds() {
    for (w, h) in [(1920, 1080), (320, 200), (380, 1920), (800, 600)] {
        for model in 0..16 {
            let mut c = Cfg {
                model,
                x: 3000,
                y: 2250,
                ..Default::default()
            };
            for z in [1, 9, 12, 45, -300, 2500, -3000, 420] {
                c.zoom(z, w, h);
                let (x, y, a, b) = c.geometry(w, h);
                assert!(x >= 0 && y >= 0 && x + a <= w && y + b <= h);
            }
        }
    }
}
#[test]
fn lights() {
    let mut c = Cfg::default();
    for model in 0..16 {
        c.model = model;
        let a = tree(&c, 200, 320);
        assert!(a.lamps.len() > 16);
        let mut img = a.base.clone();
        c.branches = 0;
        c.star = 0;
        a.paint(&mut img, &c, 0., true);
        assert_eq!(a.base.p, img.p);
        c.star = 3;
        a.paint(&mut img, &c, 0., true);
        assert_ne!(a.base.p, img.p);
        let last = img.p.clone();
        c.branches = 4;
        a.paint(&mut img, &c, 0., true);
        assert_ne!(last, img.p);
        c.star = 1;
        c.branches = 1;
        c.pattern = 1;
        assert!(!c.moving_lights());
    }
}
#[test]
fn snowfall() {
    let mut s = Weather::new(72, 1920, 1080);
    let mut left = false;
    let mut right = false;
    for _ in 0..5000 {
        let x = s.drops[0].x;
        s.step(&Cfg::default(), 0.066, 1920, 1080);
        let dx = s.drops[0].x - x;
        left |= dx < -0.7 && dx > -15.;
        right |= dx > 0.7 && dx < 15.;
        assert!(s
            .drops
            .iter()
            .all(|p| p.y >= -50. && p.y <= 1104. && p.x >= -50. && p.x <= 1944.))
    }
    assert!(left && right);
}
#[test]
fn dates() {
    assert_eq!(remaining(2026, 12, 31, 23, 59, 1, 1), Some([0, 0, 1]));
    assert_eq!(remaining(2028, 1, 1, 12, 0, 1, 1), None);
    assert_eq!(remaining(2028, 1, 8, 0, 0, 1, 7), Some([365, 0, 0]));
}
#[test]
fn effects() {
    for gar in 0..6 {
        for side in 0..4 {
            let c = Cfg {
                garland: gar,
                sides: 1 << side,
                ..Default::default()
            };
            let a = garland(&c, 1280, side);
            let mut o = a.base.clone();
            a.paint(&mut o, &c, 1., false);
            assert_ne!(o.p, a.base.p);
            assert!(o.p.iter().all(|v| (v & 255) <= v >> 24));
            assert!(frost(180, side).p.iter().any(|v| *v != 0));
        }
    }
    assert_ne!(drift(1100, 1).p, drift(1100, 9).p)
}
#[test]
fn timing() {
    use std::{hint::black_box, time::Instant};
    let c = Cfg::default();
    let t = tree(&c, 200, 300);
    let g = garland(&c, 1920, 0);
    let mut a = t.base.clone();
    let mut b = g.base.clone();
    let start = Instant::now();
    for i in 0..1000 {
        t.paint(&mut a, &c, i as f32 / 6., true);
        g.paint(&mut b, &c, i as f32 / 6., false);
        black_box((&a, &b));
    }
    println!(
        "1000 frames of decoration shading at 1920x1080: {:?}",
        start.elapsed()
    );
    let mut snow = Weather::new(48, 1920, 1080);
    let now = Instant::now();
    for _ in 0..100000 {
        snow.step(&c, 0.066, 1920, 1080);
        black_box(&snow);
    }
    println!("100000 physics frames, 48 flakes: {:?}", now.elapsed());
}
#[cfg(not(windows))]
#[test]
#[ignore]
fn preview() {
    use std::io::Write;
    let (w, h) = (1280, 720);
    let image = std::fs::read("bay.bgra").unwrap();
    let wall = Img {
        w,
        h,
        p: image
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
            .collect(),
    };
    fn paste(dst: &mut Img, src: &Img, x: i32, y: i32) {
        for j in 0..src.h {
            for i in 0..src.w {
                let (xx, yy) = (x + i, y + j);
                if xx < 0 || yy < 0 || xx >= dst.w || yy >= dst.h {
                    continue;
                }
                let p = src.p[(i + j * src.w) as usize];
                let a = 255 - (p >> 24);
                if a == 255 {
                    continue;
                }
                let v = &mut dst.p[(xx + yy * dst.w) as usize];
                let f = |s: u32| {
                    let k = ((p >> s) & 255) + a * ((*v >> s) & 255) / 255;
                    k.min(255) << s
                };
                *v = 0xff000000 | f(0) | f(8) | f(16);
            }
        }
    }
    fn raw(d: &Img) -> &[u8] {
        unsafe { std::slice::from_raw_parts(d.p.as_ptr().cast(), d.p.len() * 4) }
    }
    let mut gallery = Img::new(1280, 1680);
    gallery.p.fill(0xff0a192d);
    let mut out = std::io::BufWriter::new(std::fs::File::create("preview.bgra").unwrap());
    let mut s = Weather::new(64, w, h);
    for k in 0..16 {
        let model = (k + 12) % 16;
        let mut c = Cfg {
            model,
            garland: k % 4,
            sides: [1, 15, 3, 15][k as usize % 4],
            density: [105, 125, 100, 90][k as usize % 4],
            color: [0, 2, 1, 0][k as usize % 4],
            branch_color: [1, 2, 1, 0][k as usize % 4],
            star_color: [1, 2, 1, 2][k as usize % 4],
            height: 360,
            alpha: 230,
            ..Default::default()
        };
        if k == 0 || k == 3 {
            c.beads(0);
            c.tree_path = 1;
            c.tree_px = 8;
            c.tree_count = 45;
            c.branch_color = 7;
            c.tree_form = 3;
        }
        let (_, _, tw, th) = c.geometry(w, h);
        let t = tree(&c, tw, th);
        let mut a = t.base.clone();
        t.paint(&mut a, &c, 0., true);
        paste(
            &mut gallery,
            &a,
            160 + 320 * (k % 4) - tw / 2 - t.offset.0,
            26 + 420 * (k / 4) - t.offset.1,
        );
        if k >= 4 {
            continue;
        }
        let mut strands: Vec<_> = art::strands(&c, w, h)
            .into_iter()
            .map(|(g, x, y)| {
                let b = g.base.clone();
                (g, b, (x, y))
            })
            .collect();
        c.size_mode = 2;
        c.size_min = 6;
        c.size_max = 23;
        c.clock_style = [0, 4, 7, 6][k as usize];
        s.reset_sprites(&c);
        let flakes = flakes::sprites(&c);
        c.branches = if k == 3 || k == 0 { 6 } else { 2 };
        c.star_speed = 1;
        for frame in 0..45 {
            let tm = frame as f32 / 15.;
            let mut dst = wall.clone();
            if frame % 2 == 0 {
                t.paint(&mut a, &c, tm, true);
                for (g, b, _) in &mut strands {
                    g.paint(b, &c, tm, false);
                }
            }
            for (_, b, (x, y)) in &strands {
                paste(&mut dst, b, *x, *y);
            }
            paste(&mut dst, &a, 214 - tw / 2 - t.offset.0, 290 - t.offset.1);
            for f in &s.drops {
                paste(
                    &mut dst,
                    &flakes::sized(&flakes[f.sprite % flakes.len()], f.px),
                    f.x as i32,
                    f.y as i32,
                )
            }
            if k != 0 {
                c.countdown = 1;
                let clock = ui::countdown_card(&c, crate::time_left(c.countdown));
                paste(&mut dst, &clock, w - clock.w - 68, 82);
            }
            s.step(&c, 1. / 15., w, h);
            out.write_all(raw(&dst)).unwrap();
        }
    }
    std::fs::write("gallery.bgra", raw(&gallery)).unwrap();
}
#[test]
fn glow_and_control_bounds() {
    for model in 0..16 {
        for height in [64, 300, 625] {
            let c = Cfg {
                model,
                height,
                star_level: 3,
                star: 1,
                branches: 1,
                branch_level: 3,
                ..Default::default()
            };
            let (_, _, w, h) = c.geometry(1920, 1080);
            let a = tree(&c, w, h);
            let mut o = a.base.clone();
            a.paint(&mut o, &c, 0., true);
            for l in &a.lamps {
                assert!(
                    l.y >= l.r * 5 && l.x >= l.r * 5 && l.y + l.r * 5 < o.h && l.x + l.r * 5 < o.w
                );
            }
            assert!(o.p[..o.w as usize].iter().all(|p| *p == 0));
            assert!(o.p[..(o.w * a.offset.1) as usize].iter().any(|p| *p > 0));
        }
    }
    for garland_kind in 0..6 {
        for bulb_size in 0..3 {
            for side in 0..4 {
                let c = Cfg {
                    garland: garland_kind,
                    bulb_size,
                    pattern: 1,
                    level: 3,
                    ..Default::default()
                };
                let a = garland(&c, 1280, side);
                let mut o = a.base.clone();
                a.paint(&mut o, &c, 0., false);
                for i in 0..1280 {
                    let index = match side {
                        0 => (o.h - 1) * o.w + i,
                        1 => i,
                        2 => i * o.w + o.w - 1,
                        _ => i * o.w,
                    };
                    assert_eq!(o.p[index as usize], 0, "{garland_kind} {side} {bulb_size}");
                }
            }
        }
    }
}
#[test]
fn editor() {
    render_editor(false)
}
#[test]
fn english() {
    render_editor(true)
}
fn render_editor(en: bool) {
    locale::apply(if en { 2 } else { 1 });
    let mut e = ui::Editor::new();
    let mut c = Cfg::default();
    for i in 0..13 {
        e.tab = i;
        c.sides = if i == 1 || i == 7 { 15 } else { 1 };
        if i == 9 {
            c.size_mode = 2;
            c.size_max = 35;
        }
        if i == 11 {
            c.beads(0);
            c.lamp_mode = 1;
            c.lamp_count = 24;
            c.sides = 3;
            c.taskbar = 2;
            c.reserve = 48;
        }
        if i == 12 {
            c.sides = 1;
            c.tree_form = 3;
            c.tree_path = 1;
            c.tree_px = 9;
            c.tree_count = 36;
            c.branch_color = 7;
            c.branches = 6;
        }
        c.countdown = if i == 4 { 1 } else { 0 };
        c.corner = 3;
        if i == 7 {
            c.garland = 4;
            c.top_len = 82;
            c.top_inset = 7;
        }
        if i == 8 {
            c.garland = 5;
            c.top_len = 100;
            c.top_inset = 0;
            c.wire = 3;
            c.wire_color = 4;
            c.sag = 34;
            c.pendant = 32;
            c.lengths = 1;
            c.color = 1;
        }
        e.layout(
            &c,
            false,
            false,
            1,
            if en { "CPU · RAM" } else { "ЦП  ·  ОЗУ" },
            1.0,
        );
        e.animate(&c, 1.1, 0.1);
        let d = e.image();
        if std::env::var_os("EXPORT_UI").is_some() {
            let mut f =
                std::fs::File::create(format!("ui{}{i}.png", if en { "en" } else { "" })).unwrap();
            let mut enc = png::Encoder::new(&mut f, d.w as _, d.h as _);
            enc.set_color(png::ColorType::Rgb);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header()
                .unwrap()
                .write_image_data(
                    &d.p.iter()
                        .flat_map(|x| [(x >> 16) as u8, (x >> 8) as u8, *x as u8])
                        .collect::<Vec<_>>(),
                )
                .unwrap();
        }
        if i == 0 {
            for j in 0..16 {
                let k = e.at(450 + j % 4 * 157, 150 + j / 4 * 116).unwrap();
                if let ui::Action::Set(f, v) = e.pick(k, None) {
                    let mut q = Cfg::default();
                    f(&mut q, v);
                    assert_eq!(q.model, (j + 12) % 16)
                } else {
                    panic!()
                }
            }
        }
        if i == 1 {
            let k = e.at(882, 393).unwrap();
            if let ui::Action::Set(f, v) = e.pick(k, None) {
                let mut q = Cfg::default();
                f(&mut q, v);
                assert_eq!(q.sides, 15)
            } else {
                panic!()
            }
        }
    }
}

#[cfg(not(windows))]
#[test]
#[ignore]
fn tour() {
    use std::io::Write;
    let mut out = std::io::BufWriter::new(std::fs::File::create("tour.bgra").unwrap());
    let mut e = ui::Editor::new();
    // Six 9-second chapters, sampled from the same editor as the Win32 panel.
    for frame in 0..648 {
        let chapter = frame / 108;
        let k = frame % 108;
        let t = frame as f32 / 12.;
        let ramp = |start: i32, duration: i32| {
            let u = ((k - start) as f32 / duration as f32).clamp(0., 1.);
            u * u * (3. - 2. * u)
        };
        let mut c = Cfg {
            model: [13, 15, 14, 12, 13, 15][chapter as usize],
            corner: 3,
            size: 2,
            alpha: 228,
            count: 40,
            ..Default::default()
        };
        c.beads(0);
        c.size_mode = 2;
        c.size_min = 6;
        c.size_max = 23;
        e.tab = match chapter {
            0 => {
                c.size_mode = if k < 44 { 1 } else { 2 };
                c.size_px = 10 + (ramp(6, 27) * 20.) as i32;
                c.size_max = 16 + (ramp(49, 28) * 21.) as i32;
                9
            }
            1 => {
                c.wind_mode = match k {
                    0..=19 => 0,
                    20..=41 => 1,
                    42..=82 => 2,
                    _ => 3,
                };
                c.wind_px = 84;
                c.wind_every = 1;
                c.wind_turn = 4;
                10
            }
            2 => {
                c.sides = 3;
                c.lamp_mode = if k < 84 { 1 } else { 2 };
                c.lamp_count = 9 + (ramp(6, 35) * 18.) as i32;
                c.lamp_px = 5 + (ramp(42, 25) * 5.) as i32;
                11
            }
            3 => {
                c.sides = 15;
                c.taskbar = match k {
                    0..=52 => 0,
                    53..=75 => 1,
                    _ => 2,
                };
                c.reserve = 48;
                e.sample_bar = matches!(k,0..=18|36..=85);
                11
            }
            4 => {
                c.tree_path = 1 + k / 22;
                c.tree_form = [3, 1, 4, 2, 5][(k / 22) as usize];
                c.tree_px = 9;
                c.tree_count = 33;
                c.tree_rows = 5;
                c.branch_color = 7;
                c.branches = 6;
                12
            }
            _ => {
                c.countdown = 1;
                c.clock_style = k * 8 / 108;
                c.lang = if k < 54 { 1 } else { 2 };
                locale::apply(c.lang);
                4
            }
        };
        e.layout(&c, false, false, 1, "", t);
        e.animate(&c, t, 1. / 12.);
        let pix = &e.image().p;
        out.write_all(unsafe { std::slice::from_raw_parts(pix.as_ptr().cast(), pix.len() * 4) })
            .unwrap();
    }
}
#[test]
fn density() {
    assert_eq!(Cfg::parse("[WannedChristmas]\nmodel=4").density, 100);
    let mut ui = ui::Editor::new();
    ui.tab = 1;
    let mut c = Cfg::default();
    ui.layout(&c, false, false, 1, "", 0.);
    for (x, value) in [(622, 25), (930, 250), (725, 100)] {
        let k = ui.at(x, 558).unwrap();
        let ui::Action::Set(f, v) = ui.pick(k, Some(x)) else {
            panic!()
        };
        f(&mut c, v);
        assert_eq!(c.density, value);
        assert_eq!(Cfg::parse(&c.encode()), c);
    }
    for garland_kind in 0..6 {
        for side in 0..4 {
            for size in 0..3 {
                let mut prev = 0;
                for density in [25, 100, 250] {
                    let c = Cfg {
                        density,
                        garland: garland_kind,
                        sides: 15,
                        bulb_size: size,
                        ..Default::default()
                    };
                    let a = garland(&c, 1080, side);
                    assert!(a.lamps.len() > prev);
                    prev = a.lamps.len();
                }
            }
        }
    }
}

#[test]
fn snow_selection() {
    for (kind, mask) in [(0, 0x3001), (1, 1), (2, 1 << 12), (3, 1 << 13)] {
        let c = Cfg::parse(&format!("kind={kind}"));
        assert_eq!(c.active_shapes(), mask);
    }
    let mut c = Cfg::default();
    for mask in 1..=flakes::ALL {
        c.set_mix(mask);
        assert_eq!(c.active_shapes(), mask);
        let idx = mask.trailing_zeros() as i32;
        c.choose(idx);
        assert_ne!(c.active_shapes(), 0);
        if mask.count_ones() > 1 {
            c.choose(idx)
        }
        assert_eq!(c.active_shapes(), mask);
        c.solo = idx + 1;
        c.choose((idx + 7) % 16);
        assert_eq!(c.active_shapes(), 1 << ((idx + 7) % 16));
        c.solo = 0;
        assert_eq!(c.active_shapes(), mask);
    }
    assert_eq!(Cfg::parse("shapes=0\nsolo=-1").active_shapes(), 1);
    c.set_mix(0x8105);
    c.solo = 7;
    let mut saved = Cfg::parse(&c.encode());
    assert_eq!(saved.active_shapes(), 64);
    saved.solo = 0;
    assert_eq!(saved.active_shapes(), 0x8105);
}
#[test]
fn snow_sprites() {
    let mut unique = std::collections::HashSet::new();
    for i in 0..16 {
        assert!(unique.insert(flakes::render(i, 24, 0., 255).p));
        for size in 0..3 {
            let c = Cfg {
                solo: i as i32 + 1,
                size,
                alpha: 200,
                ..Default::default()
            };
            let imgs = flakes::sprites(&c);
            for im in imgs {
                assert!(im.p.iter().any(|&p| p != 0));
                for (index, &p) in im.p.iter().enumerate() {
                    let (x, y) = (index as i32 % im.w, index as i32 / im.w);
                    if x == 0 || y == 0 || x == im.w - 1 || y == im.h - 1 {
                        assert_eq!(p, 0)
                    }
                    assert!(
                        p >> 24 <= 200
                            && [0, 8, 16].into_iter().all(|b| ((p >> b) & 255) <= p >> 24)
                    );
                }
            }
        }
    }
    for n in 1..=16 {
        let images = flakes::sprites(&Cfg {
            shapes: (1 << n) - 1,
            ..Cfg::default()
        });
        assert!(images.len() <= 16 && images.len() % n == 0);
    }
}
#[test]
fn gallery_controls() {
    let mut e = ui::Editor::new();
    let mut c = Cfg::default();
    e.tab = 3;
    let mut click = |c: &mut Cfg, x, y| {
        e.layout(c, false, false, 1, "", 0.);
        let hit = e.at(x, y).expect("clickable");
        match e.pick(hit, None) {
            ui::Action::Tab(i) => e.tab = i,
            ui::Action::Set(f, k) => f(c, k),
            _ => panic!(),
        }
    };
    click(&mut c, 681, 163);
    for i in 0..15 {
        click(&mut c, 486 + (i % 4) * 157, 220 + (i / 4) * 100);
        assert_eq!(c.active_shapes().count_ones(), 15 - i as u32);
    }
    click(&mut c, 952, 522);
    assert_eq!(c.active_shapes(), 1 << 15);
    click(&mut c, 520, 151);
    click(&mut c, 662, 224);
    assert_eq!(c.active_shapes(), 2);
    click(&mut c, 670, 151);
    assert_eq!(c.active_shapes(), 1 << 15);
    click(&mut c, 520, 151);
    click(&mut c, 662, 224);
    click(&mut c, 920, 155);
    click(&mut c, 500, 220);
    assert_eq!(c.active_shapes(), 3);
    click(&mut c, 513, 601);
    assert_eq!(c.active_shapes(), 65535);
    click(&mut c, 900, 108);
    assert_eq!(e.tab, 3);
}

#[test]
fn sparse_snow_cycles_every_selected_shape() {
    for count in 5..=16 {
        let mut weather = Weather::new(count, 260, 100);
        let c = Cfg {
            count,
            speed: 3,
            ..Default::default()
        };
        let mut seen = 0;
        for _ in 0..300 {
            weather.step(&c, 0.1, 260, 100);
            for f in &weather.drops {
                seen |= 1 << f.sprite;
            }
            for &(i, tex) in &weather.changes {
                assert!(tex < 16 && weather.drops[i].y < 0.);
            }
            if count == 16 {
                assert!(weather.changes.is_empty())
            }
        }
        assert_eq!(seen, flakes::ALL);
    }
}

#[test]
fn direct_pixel_buffer() {
    let c = Cfg::default();
    for asset in [tree(&c, 200, 300), garland(&c, 1280, 0)] {
        let mut expected = asset.base.clone();
        let mut dib = vec![0; expected.p.len()];
        for t in [0., 1., 25.] {
            let tree = asset.lamps.iter().any(|l| l.star);
            asset.paint(&mut expected, &c, t, tree);
            asset.paint(
                &mut Img {
                    w: expected.w,
                    h: expected.h,
                    p: &mut dib[..],
                },
                &c,
                t,
                tree,
            );
            assert_eq!(expected.p, dib);
        }
    }
}
#[test]
fn slider_keyboard() {
    let mut e = ui::Editor::new();
    let mut c = Cfg::default();
    e.tab = 1;
    for (step, expected) in [(-1, 95), (1, 100), (2, 250), (1, 250), (-2, 25), (-1, 25)] {
        e.layout(&c, false, false, 1, "", 0.);
        e.selected = e.at(691, 558);
        let Some(ui::Action::Set(f, v)) = e.adjust(step) else {
            panic!()
        };
        f(&mut c, v);
        assert_eq!(c.density, expected)
    }
}

#[test]
fn placement() {
    for (edges, mask) in [(0, 1), (1, 3), (2, 15), (3, 12)] {
        assert_eq!(Cfg::parse(&format!("edges={edges}")).sides, mask)
    }
    let mut c = Cfg::default();
    for mask in 1..=15 {
        c.set_sides(mask);
        let strips = art::strands(&c, 640, 360);
        assert_eq!(strips.len(), mask.count_ones() as usize);
        for (a, x, y) in strips {
            assert!(x >= 0 && y >= 0 && x + a.base.w <= 640 && y + a.base.h <= 360);
        }
        assert_eq!(Cfg::parse(&c.encode()), c);
    }
    c.set_sides(1);
    c.toggle_side(0);
    assert!(art::strands(&c, 640, 360).is_empty());
    c.toggle_side(3);
    assert_eq!((c.sides, c.lights), (8, 1));
    c.set_sides(1);
    c.top_pos = 100;
    c.top_len = 40;
    c.top_inset = 50;
    let (a, x, y) = art::strands(&c, 1000, 700).pop().unwrap();
    assert_eq!(x + a.offset.0, 600);
    assert_eq!(a.base.w - a.offset.0, 400);
    assert!(y + a.offset.1 > 250);
    c.reset_position(0);
    assert_eq!(c.side_settings(0), (0, 100, 50));
    assert_eq!(c, Cfg::default());
}
#[test]
fn wire_limits() {
    for style in 0..6 {
        for side in 0..4 {
            let mut c = Cfg {
                garland: style,
                wire: 3,
                wire_width: 6,
                sides: 15,
                bulb_size: 2,
                span: 80,
                sag: 150,
                pendant: 240,
                bead: 240,
                fringe: 240,
                ..Default::default()
            };
            let mut g = art::garland(&c, 490, side);
            assert!(!g.lamps.is_empty());
            for p in &g.lamps {
                assert!(
                    p.x >= p.r * 5
                        && p.y >= p.r * 5
                        && p.x + p.r * 5 < g.base.w
                        && p.y + p.r * 5 < g.base.h,
                    "{side} {style}"
                );
            }
            let mut buf = g.base.clone();
            g.paint(&mut buf, &c, 0., false);
            assert!(
                buf.p.iter().enumerate().all(|(i, p)| {
                    let (x, y) = (i as i32 % buf.w, i as i32 / buf.w);
                    (x > 0 && x < buf.w - 1 && y > 0 && y < buf.h - 1) || *p == 0
                }),
                "outer glow {side} {style}"
            );
            c.wire = 0;
            let hidden = art::garland(&c, 490, side);
            assert_ne!(hidden.base.p, g.base.p);
            c.wire = 1;
            c.sag = 0;
            c.bead = 0;
            c.pendant = 0;
            c.fringe = 4;
            g = art::garland(&c, 1, side);
            assert_eq!(g.lamps.len(), 1);
        }
    }
    let c = Cfg {
        garland: 4,
        sag: 0,
        ..Default::default()
    };
    let a = art::garland(&c, 900, 0);
    assert!(a.lamps.iter().all(|v| v.y == a.offset.1 + 3));
}

#[test]
fn wire_controls() {
    let mut e = ui::Editor::new();
    let mut c = Cfg::default();
    e.tab = 1;
    for (x, y) in [
        (742, 300),
        (519, 610),
        (785, 196),
        (879, 255),
        (730, 312),
        (829, 371),
        (750, 430),
        (880, 611),
        (975, 158),
        (865, 209),
        (800, 351),
        (773, 462),
    ] {
        e.layout(&c, false, false, 1, "", 0.);
        let k = e
            .at(x, y)
            .unwrap_or_else(|| panic!("No hit at {x} {y} on {}", e.tab));
        match e.pick(k, Some(x)) {
            ui::Action::Tab(i) => e.tab = i,
            ui::Action::Side(i) => e.side = i,
            ui::Action::Set(f, v) => f(&mut c, v),
            _ => panic!(),
        }
        e.dragging = None;
    }
    assert_eq!(c.garland, 4);
    assert_eq!(c.sides, 5);
    assert!(c.left_inset > 0 && c.left_len < 100 && c.left_pos != 50);
    assert_eq!(c.wire, 3);
    assert_eq!(c.wire_color, 4);
    assert!(c.bead > 0 && c.sag > 0);
    assert_eq!(c, Cfg::parse(&c.encode()));
}

#[test]
fn language_and_countdown() {
    for id in [0x0419, 0x0423, 0x0819] {
        assert!(locale::is_ru(id))
    }
    for id in [0, 0x0409, 0x0809, 0x0411, 0x0407, 0x0422, 0x040c] {
        assert!(!locale::is_ru(id))
    }
    for lang in 1..=2 {
        locale::apply(lang);
        for style in 0..8 {
            let c = Cfg {
                clock_style: style,
                countdown: 2,
                lang,
                ..Default::default()
            };
            let a = ui::countdown_card(&c, Some([365, 23, 59]));
            let b = ui::countdown_card(&c, None);
            assert_eq!((a.w, a.h), (b.w, b.h));
            assert_ne!(a.p, b.p);
            assert_eq!(a.p[0], 0);
        }
    }
}

#[test]
fn countdown_units() {
    locale::apply(1);
    assert_eq!(locale::unit(0, 21), "ДЕНЬ");
    assert_eq!(locale::unit(1, 11), "ЧАСОВ");
    assert_eq!(locale::unit(2, 42), "МИНУТЫ");
    assert_eq!(locale::unit(0, 114), "ДНЕЙ");
    locale::apply(2);
    assert_eq!(locale::unit(1, 1), "HOUR");
    assert_eq!(locale::unit(2, 0), "MINUTES");
    locale::apply(1);
}

#[test]
fn profiles_13() {
    for (old, mode, speed) in [(0, 0, 52), (1, 3, 20), (2, 3, 52), (3, 3, 105)] {
        let c = Cfg::parse(&format!("wind={old}\nsize=2\ndensity=185\nclock_style=3"));
        assert_eq!(
            (
                c.wind_mode,
                c.wind_px,
                c.size_mode,
                c.size,
                c.density,
                c.clock_style
            ),
            (mode, speed, 0, 2, 185, 3)
        );
        assert_eq!(Cfg::parse(&c.encode()), c);
    }
    let mut c=Cfg::parse("wind_mode=1\nwind=0\nsize_mode=2\nsize_min=62\nsize_max=10\nwind_min=50\nwind_max=12\nlamp_count=8000\nlamp_px=-20\nreserve=356\ntree_path=3\nbranch_color=7");
    assert_eq!(
        (c.wind_mode, c.wind_min, c.wind_max, c.size_range()),
        (1, 12, 12, (10, 10))
    );
    assert_eq!((c.lamp_count, c.lamp_px, c.reserve), (500, 3, 300));
    c.set_size_min(60);
    c.set_wind_min(90);
    assert_eq!((c.size_max, c.wind_max), (60, 90));
    c.set_size_max(11);
    c.set_wind_max(2);
    assert_eq!((c.size_min, c.wind_min), (11, 2));
    assert_eq!(Cfg::parse(&c.encode()), c);
}
#[test]
fn pixel_sizes() {
    for size_px in [4, 5, 7, 16, 23, 32, 63, 64] {
        let c = Cfg {
            size_mode: 1,
            size_px,
            ..Default::default()
        };
        let imgs = flakes::sprites(&c);
        assert_eq!(imgs.len(), 16);
        for b in &imgs {
            assert_eq!((b.w, b.h), (size_px, size_px));
            assert!(b.p.iter().any(|v| v >> 24 > 5));
            for size in 4..=size_px {
                let small = flakes::sized(b, size);
                for (i, p) in small.p.iter().enumerate() {
                    if i as i32 % b.w >= size || i as i32 / b.w >= size {
                        assert_eq!(*p, 0);
                    }
                }
            }
        }
    }
}
#[test]
fn random_snow_only_changes_on_respawn() {
    let mut c = Cfg {
        size_mode: 2,
        size_min: 4,
        size_max: 64,
        speed: 4,
        fall_px: 180,
        ..Default::default()
    };
    let mut w = Weather::new(250, 600, 300);
    w.reset_sprites(&c);
    let mut seen = std::collections::HashSet::new();
    for _ in 0..180 {
        let before = w.drops.iter().map(|f| f.px).collect::<Vec<_>>();
        w.step(&c, 0.1, 600, 300);
        for (i, f) in w.drops.iter().enumerate() {
            assert!((4..=64).contains(&f.px));
            if f.px != before[i] {
                assert_eq!(f.y, -(f.px as f32));
                assert!(w.changes.contains(&(i, f.sprite)));
            }
            seen.insert(f.px);
        }
    }
    assert_eq!(seen.len(), 61);
    c.size_min = 64;
    w.reset_sprites(&c);
    w.step(&c, 0.1, 600, 300);
    assert!(w.drops.iter().all(|f| f.px == 64) && w.changes.is_empty());
}
#[test]
fn steady_and_timed_wind() {
    let mut c = Cfg {
        wind_mode: 0,
        wind_px: 40,
        wind_every: 2,
        wind_turn: 0,
        sway: 0,
        fall_spread: 0,
        speed: 4,
        fall_px: 30,
        ..Default::default()
    };
    let mut w = Weather::new(5, 4000, 4000);
    w.drops[0].x = 500.;
    w.drops[0].y = 100.;
    w.step(&c, 0.1, 4000, 4000);
    assert_eq!((w.drops[0].x, w.drops[0].y), (500., 103.));
    for dir in [0, 1] {
        c.wind_mode = 1;
        c.wind_dir = dir;
        for _ in 0..60 {
            let x = w.drops[0].x;
            w.step(&c, 0.1, 4000, 4000);
            assert_eq!(w.drops[0].x - x, if dir == 0 { 4. } else { -4. });
        }
    }
    c.wind_mode = 2;
    c.wind_dir = 0;
    for tick in 1..=100 {
        let x = w.drops[0].x;
        w.step(&c, 0.1, 4000, 4000);
        assert_eq!(
            w.drops[0].x - x,
            if (tick / 20) % 2 == 0 { 4. } else { -4. }
        );
    }
    c.wind_mode = 3;
    c.wind_min = 1;
    c.wind_max = 3;
    let mut last = 0;
    let mut right = true;
    let mut intervals = std::collections::HashSet::new();
    for tick in 1..=600 {
        let x = w.drops[0].x;
        w.step(&c, 0.1, 4000, 4000);
        let dx = w.drops[0].x - x;
        assert!(dx.abs() <= 4.01);
        if right != (dx > 0.) {
            assert!((10..=30).contains(&(tick - last)));
            right = !right;
            intervals.insert(tick - last);
            last = tick;
        }
    }
    assert!(intervals.len() > 4);
}
#[test]
fn monitor_taskbar() {
    use taskbar::{area, measure};
    let s = [-1920, -100, 0, 980];
    for (bar, expected) in [
        ([-1920, 932, 0, 980], [-1920, -100, 0, 932]),
        ([-1920, -100, 0, -52], [-1920, -52, 0, 980]),
        ([-1920, -100, -1872, 980], [-1872, -100, 0, 980]),
        ([-48, -100, 0, 980], [-1920, -100, -48, 980]),
    ] {
        let shown = measure(s, bar, true);
        assert_eq!(area(s, 0, 90, shown), expected);
        assert_eq!(area(s, 1, 90, shown), s);
        let hidden = measure(s, bar, false);
        assert_eq!(area(s, 0, 90, hidden), s);
        assert_eq!(area(s, 2, 0, hidden), expected);
    }
    let strip = measure(s, [-1920, 978, 0, 1026], true);
    assert_eq!(area(s, 0, 0, strip), s);
    assert_eq!(area(s, 2, 64, strip), [-1920, -100, 0, 916]);
    assert_eq!(area(s, 2, 0, strip), [-1920, -100, 0, 932]);
    assert_eq!(measure(s, [0, 932, 1920, 980], true), None);
    assert_eq!(area(s, 2, 72, None), [-1920, -100, 0, 908]);
    assert_eq!(area(s, 0, 72, None), s);
}
#[test]
fn exact_lights_and_spacing() {
    for garland_kind in 0..6 {
        for side in 0..4 {
            for (n, w, sag, px) in [
                (1, 1, 0, 3),
                (37, 333, 150, 20),
                (50, 1234, 40, 32),
                (500, 1650, 0, 6),
            ] {
                let c = Cfg {
                    lamp_mode: 1,
                    lamp_count: n,
                    sides: 15,
                    garland: garland_kind,
                    bulb_size: 3,
                    lamp_px: px,
                    sag,
                    ..Default::default()
                };
                let a = garland(&c, w, side);
                assert_eq!(a.lamps.len(), n as usize);
                assert!(a
                    .lamps
                    .iter()
                    .all(|p| p.x >= 0 && p.y >= 0 && p.x < a.base.w && p.y < a.base.h));
            }
        }
    }
    let mut c = Cfg::default();
    c.beads(0);
    c.sag = 0;
    for px in [3, 8, 16, 32] {
        c.lamp_px = px;
        let a = garland(&c, 1600, 0);
        assert_eq!(a.lamps.len(), 100);
        assert!(a.lamps.windows(2).all(|p| p[1].x - p[0].x == 16));
    }
    c.sag = 80;
    assert!(garland(&c, 1600, 0).lamps.len() > 100);
}
#[test]
fn branch_layouts() {
    for model in 0..16 {
        for path in 1..=5 {
            let mut c = Cfg {
                model,
                tree_path: path,
                tree_px: 10,
                tree_count: 55,
                tree_rows: 7,
                branch_color: 7,
                branches: 6,
                ..Default::default()
            };
            let a = tree(&c, 160, 260);
            assert_eq!(a.lamps.len(), 56, "model {model} path {path}");
            assert_eq!(a.lamps.iter().filter(|l| l.star).count(), 1);
            let mut seen = std::collections::HashSet::new();
            for form in 0..=5 {
                c.tree_form = form;
                let mut img = a.base.clone();
                a.paint(&mut img, &c, 0.42, true);
                assert!(seen.insert(img.p));
            }
        }
    }
}
#[test]
fn ui_modes() {
    for lang in 1..=2 {
        locale::apply(lang);
        let mut e = ui::Editor::new();
        for tab in [3, 9, 10, 11, 12, 4] {
            e.tab = tab;
            for v in 0..8 {
                let c = Cfg {
                    lang,
                    wind_mode: v % 4,
                    size_mode: v % 3,
                    lamp_mode: v % 3,
                    taskbar: v % 3,
                    tree_path: v % 6,
                    clock_style: v,
                    countdown: 1,
                    speed: v % 5,
                    ..Default::default()
                };
                e.layout(&c, false, false, 1, "", 0.);
                e.animate(&c, 0.1, 0.1);
            }
        }
    }
}
