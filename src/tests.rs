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
            .all(|p| p.y >= -24. && p.y <= 1104. && p.x >= -24. && p.x <= 1944.))
    }
    assert!(left && right);
}
#[test]
fn dates() {
    assert!(clock(2026, 12, 31, 23, 59, 1, 1, "").contains("0 дн.  00 ч  01 мин"));
    assert!(clock(2028, 1, 1, 12, 0, 1, 1, "").contains("Новым"));
    assert!(clock(2028, 1, 8, 0, 0, 1, 7, "").contains("365 дн."));
}
#[test]
fn effects() {
    for gar in 0..4 {
        for side in 0..4 {
            let c = Cfg {
                garland: gar,
                edges: side,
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
    for kind in 0..4 {
        for i in 0..12 {
            assert!(snowflake(
                &Cfg {
                    kind,
                    ..Default::default()
                },
                i
            )
            .p
            .iter()
            .any(|v| *v != 0))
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
            edges: [0, 2, 1, 2][k as usize % 4],
            density: [105, 125, 100, 90][k as usize % 4],
            color: [0, 2, 1, 0][k as usize % 4],
            branch_color: [1, 2, 1, 0][k as usize % 4],
            star_color: [1, 2, 1, 2][k as usize % 4],
            height: 360,
            alpha: 230,
            ..Default::default()
        };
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
        let mut strands: Vec<_> = (0..(1 << c.edges))
            .map(|side| {
                let g = garland(&c, if side < 2 { w } else { h }, side);
                let b = g.base.clone();
                (g, b, side)
            })
            .collect();
        let flakes: Vec<_> = (0..12).map(|n| snowflake(&c, n)).collect();
        c.branches = if k == 3 { 6 } else { 2 };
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
            for (_, b, side) in &strands {
                paste(
                    &mut dst,
                    b,
                    if *side == 3 { w - b.w } else { 0 },
                    if *side == 1 { h - b.h } else { 0 },
                );
            }
            paste(&mut dst, &a, 214 - tw / 2 - t.offset.0, 290 - t.offset.1);
            for (i, f) in s.drops.iter().enumerate() {
                paste(&mut dst, &flakes[i % 12], f.x as i32, f.y as i32)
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
    for garland_kind in 0..4 {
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
    let mut e = ui::Editor::new();
    let mut c = Cfg::default();
    for i in 0..6 {
        e.tab = i;
        c.edges = if i == 1 { 2 } else { 0 };
        e.layout(&c, false, false, 1, "ЦП  ·  ОЗУ", 1.0);
        e.animate(&c, 1.1, 0.1);
        let d = e.image();
        if std::env::var_os("EXPORT_UI").is_some() {
            let mut f = std::fs::File::create(format!("ui{i}.png")).unwrap();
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
                assert_eq!(q.edges, 2)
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
    let mut c = Cfg::default();
    for (page, model, style, edges, col) in [
        (0, 12, 0, 0, 0),
        (0, 13, 0, 0, 2),
        (1, 13, 1, 2, 2),
        (1, 14, 2, 2, 1),
        (1, 15, 3, 2, 0),
        (2, 15, 3, 2, 0),
    ] {
        e.tab = page;
        c.model = model;
        c.garland = style;
        c.density = [100, 140, 75, 175][style as usize];
        c.edges = edges;
        c.color = col;
        c.star_color = if col == 2 { 2 } else { 1 };
        c.branch_color = if col == 0 && model == 12 { 1 } else { col };
        e.layout(&c, false, false, 1, "", 0.);
        for k in 0..24 {
            e.animate(&c, k as f32 / 12., 1. / 12.);
            let pix = &e.image().p;
            out.write_all(unsafe {
                std::slice::from_raw_parts(pix.as_ptr().cast(), pix.len() * 4)
            })
            .unwrap();
        }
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
    for garland_kind in 0..4 {
        for side in 0..4 {
            for size in 0..3 {
                let mut prev = 0;
                for density in [25, 100, 250] {
                    let c = Cfg {
                        density,
                        garland: garland_kind,
                        edges: 2,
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
