// Build once per settings change. The compositor reuses these textures at every tick.
use crate::{art::Img, config::Cfg};
use std::f32::consts::{FRAC_PI_2, TAU};

pub const NAMES: [&str; 16] = [
    "Классика",
    "Папоротник",
    "Кружево",
    "Льдинка",
    "Звезда",
    "Иголки",
    "Север",
    "Розетка",
    "Соты",
    "Корона",
    "Искра",
    "Компас",
    "Хлопья",
    "Пушистые",
    "Крупа",
    "Сияние",
];
pub const ALL: i32 = 0xffff;
pub const CRYSTALS: i32 = 0x0fff;
pub const SOFT: i32 = 0xf000;

impl Cfg {
    pub fn active_shapes(&self) -> i32 {
        if self.solo == 0 {
            self.shapes
        } else {
            1 << (self.solo - 1)
        }
    }
    pub fn set_mix(&mut self, bits: i32) {
        self.solo = 0;
        self.shapes = bits.clamp(1, ALL);
    }
    pub fn choose(&mut self, index: i32) {
        if self.solo != 0 {
            self.solo = index + 1;
        } else {
            let mask = self.shapes ^ (1 << index);
            if mask != 0 {
                self.shapes = mask;
            }
        }
    }
}

pub fn sprites(c: &Cfg) -> Vec<Img> {
    let max_px = c.size_range().1;
    let mask = c.active_shapes();
    let n = mask.count_ones() as usize;
    let variants = (12 / n).max(1);
    // Interleave all shapes before repeating any, so sparse snowfall stays varied.
    let mut out = Vec::with_capacity(n * variants);
    for v in 0..variants {
        for id in 0..NAMES.len() {
            if mask & (1 << id) == 0 {
                continue;
            }
            let seed = v * 7 + id * 3;
            let size = [0.72, 1., 1.55][c.size as usize];
            let radius = if id >= 12 {
                3.2 + (seed % 5) as f32 * 1.05
            } else {
                6.5 + (seed % 5) as f32 * 1.35
            };
            let a = (c.alpha as u32 * (77 + ((v * 3 + id) % 4) as u32 * 7)) / 100;
            let angle = seed as f32 * 0.413;
            if max_px == 0 {
                out.push(render(id, (size * radius).round() as i32, angle, a))
            } else {
                let src = render(id, (max_px * 2 / 3).max(5), angle, a);
                // Fit the actual drawing, including the glow, to the requested square.
                let mut border = src.w / 2;
                for (i, &pixel) in src.p.iter().enumerate() {
                    if pixel >> 24 != 0 {
                        let (x, y) = (i as i32 % src.w, i as i32 / src.w);
                        border = border.min(x).min(y).min(src.w - 1 - x).min(src.h - 1 - y);
                    }
                }
                out.push(resample(&src, border, max_px, max_px))
            }
        }
    }
    out
}

type Point = (f32, f32);
const ICE: u32 = 0xe2f6ff;
const WHITE: u32 = 0xffffff;

// Rounded, antialiased strokes. Take the maximum coverage at intersections.
fn stroke(dst: &mut Img, a: Point, b: Point, width: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let norm = 1. / (dx * dx + dy * dy).max(0.00001);
    let pad = width * 0.5 + 0.6;
    for y in
        (a.1.min(b.1) - pad).max(0.) as i32..=(a.1.max(b.1) + pad).min((dst.h - 1) as f32) as i32
    {
        for x in (a.0.min(b.0) - pad).max(0.) as i32
            ..=(a.0.max(b.0) + pad).min((dst.w - 1) as f32) as i32
        {
            let (px, py) = (x as f32 - a.0, y as f32 - a.1);
            let t = ((px * dx + py * dy) * norm).clamp(0., 1.);
            let d = ((px - t * dx).powi(2) + (py - t * dy).powi(2)).sqrt();
            let alpha = ((pad - d).clamp(0., 1.) * 255.).round() as u32;
            let p = &mut dst.p[(x + y * dst.w) as usize];
            if alpha > *p >> 24 {
                *p = alpha << 24 | (alpha * 226 / 255) << 16 | (alpha * 246 / 255) << 8 | alpha;
            }
        }
    }
}
pub fn render(id: usize, radius: i32, angle: f32, alpha: u32) -> Img {
    let r = radius as f32;
    let o = r + 4.;
    let n = 2 * radius + 9;
    let mut img = Img::new(n, n);
    let arms = match id {
        4 => 5,
        5 => 12,
        7 | 11 => 8,
        10 | 15 => 4,
        _ => 6,
    };
    let step = TAU / arms as f32;
    let w = (r * 0.077).clamp(0.85, 2.3);
    let center = (o, o);
    let polar = |a: f32, d: f32| (o + r * d * a.cos(), o + r * d * a.sin());
    if id >= 12 {
        img.halo(
            o as i32,
            o as i32,
            radius + 1,
            ICE,
            if id == 14 { 0.36 } else { 1. },
        );
        match id {
            12 => img.ellipse(o, o, r * 0.42, r * 0.42, WHITE, 0.91),
            13 => {
                for k in 0..7 {
                    let (x, y) = polar(angle + k as f32 * TAU / 7., 0.37);
                    img.halo(
                        x.round() as i32,
                        y.round() as i32,
                        (radius * 5 / 8).max(2),
                        WHITE,
                        0.46,
                    )
                }
            }
            14 => img.ellipse(o, o, r * 0.24, r * 0.24, WHITE, 1.),
            _ => {}
        }
    }
    if id < 12 || id == 15 {
        for k in 0..arms {
            let a = angle - FRAC_PI_2 + k as f32 * step;
            let p = |d: f32| polar(a, d);
            let tip = p(1.);
            let mut line = |a, b, t: f32| stroke(&mut img, a, b, t * w);
            match id {
                0 | 1 | 9 => {
                    line(center, tip, 1.1);
                    let forks: &[(f32, f32)] = match id {
                        0 => &[(0.34, 0.24), (0.65, 0.30)],
                        1 => &[
                            (0.18, 0.32),
                            (0.36, 0.30),
                            (0.53, 0.26),
                            (0.70, 0.20),
                            (0.85, 0.12),
                        ],
                        _ => &[(0.60, 0.36)],
                    };
                    for &(d, len) in forks {
                        for side in [-1., 1.] {
                            let t = if id == 9 { 1.13 } else { 0.85 };
                            let b = p(d);
                            line(
                                b,
                                (
                                    b.0 + r * len * (a + side * t).cos(),
                                    b.1 + r * len * (a + side * t).sin(),
                                ),
                                0.93,
                            )
                        }
                    }
                    if id == 9 {
                        line(p(0.44), polar(a + step, 0.44), 1.);
                        line(tip, tip, 2.3)
                    }
                }
                2 | 7 => {
                    let turn = step * 0.26;
                    for side in [-1., 1.] {
                        let q = polar(a + turn * side, 0.62);
                        line(p(0.22), q, 0.89);
                        line(q, tip, 0.89);
                        if id == 2 {
                            line(q, polar(a + side * step * 0.5, 0.46), 0.84)
                        }
                    }
                    if id == 2 {
                        line(p(0.22), polar(a + step, 0.22), 1.);
                    } else {
                        line(center, p(0.22), 1.);
                        line(p(0.62), p(0.62), 1.5);
                    }
                }
                3 | 8 => {
                    for d in if id == 3 { [0.38, 0.82] } else { [0.26, 0.60] } {
                        line(p(d), polar(a + step, d), 0.91);
                    }
                    if id == 3 {
                        line(center, tip, 1.05)
                    } else {
                        line(p(0.26), p(0.6), 1.);
                        for side in [-1., 1.] {
                            line(p(0.6), polar(a + step * side * 0.5, 0.93), 0.92);
                        }
                    }
                }
                4 | 10 | 11 => {
                    let d = match id {
                        4 => 0.43,
                        10 => 0.20,
                        _ => 0.30,
                    };
                    let end = if id == 11 && k % 2 == 1 { p(0.61) } else { tip };
                    for side in [-1., 1.] {
                        line(end, polar(a + side * step * 0.5, d), 1.1);
                    }
                    if id != 4 {
                        line(center, end, 0.82);
                    }
                }
                5 => line(center, p(if k % 2 == 1 { 0.65 } else { 1. }), 0.95),
                6 => {
                    line(center, tip, 1.05);
                    line(tip, tip, 2.9);
                    line(p(0.47), polar(a + step, 0.47), 0.92);
                    line(
                        polar(a + step * 0.5, 0.41),
                        polar(a + step * 0.5, 0.76),
                        0.9,
                    );
                }
                _ => line(center, tip, 0.84),
            }
        }
        img.halo(o as i32, o as i32, (radius / 2).max(2), WHITE, 0.78);
    }
    for pixel in &mut img.p {
        let scale = |shift: u32| (((*pixel >> shift) & 255) * alpha + 127) / 255 << shift;
        *pixel = scale(0) | scale(8) | scale(16) | scale(24)
    }
    img
}

// Area filtering of premultiplied pixels. Only done on a style change or
// when a new flake enters the CPU preview / compatibility renderer.
fn resample(src: &Img, border: i32, size: i32, canvas: i32) -> Img {
    let span = src.w - 2 * border;
    let area = (span * span) as u32;
    let mut out = Img::new(canvas, canvas);
    for y in 0..size {
        let (top, bottom) = (y * span, (y + 1) * span);
        for x in 0..size {
            let (left, right) = (x * span, (x + 1) * span);
            let mut sum = [0u32; 4];
            for j in top / size..=(bottom - 1) / size {
                let dy = bottom.min((j + 1) * size) - top.max(j * size);
                for i in left / size..=(right - 1) / size {
                    let dx = right.min((i + 1) * size) - left.max(i * size);
                    let pixel = src.p[((j + border) * src.w + i + border) as usize];
                    for (b, s) in sum.iter_mut().enumerate() {
                        *s += ((pixel >> (8 * b)) & 255) * (dx * dy) as u32;
                    }
                }
            }
            let dest = &mut out.p[(y * canvas + x) as usize];
            for (b, s) in sum.iter().enumerate() {
                *dest |= ((s + area / 2) / area) << (8 * b);
            }
        }
    }
    out
}
pub fn sized(src: &Img, px: i32) -> Img {
    if px == 0 || px == src.w {
        src.clone()
    } else {
        resample(src, 0, px, src.w)
    }
}
