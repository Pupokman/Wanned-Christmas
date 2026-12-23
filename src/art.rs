// Software artwork is rendered at load / resize. All pixels are premultiplied BGRA.
use crate::config::Cfg;
use std::f32::consts::{PI, TAU};
use std::ops::DerefMut;
#[derive(Clone)]
pub struct Img<P = Vec<u32>> {
    pub w: i32,
    pub h: i32,
    pub p: P,
}
pub struct Rng(pub u32);
impl Rng {
    pub fn rand(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16777216.
    }
}
// Blend two pairs of colour channels per operation.
#[inline(always)]
pub(crate) fn mix(c: u32, b: u32, a: u32) -> u32 {
    const PAIR: u32 = 0x00ff00ff;
    let pair = |lo: u32, hi: u32| {
        let x = (lo & PAIR) * (255 - a) + (hi & PAIR) * a + 0x00800080;
        ((x + ((x >> 8) & PAIR)) >> 8) & PAIR
    };
    pair(c, b) | (pair(c >> 8, b >> 8) << 8)
}
// All lights in a strand use the same radius. Bake the two halos once.
// A small opacity table avoids repeated floating point work per pixel.
struct Mask {
    size: i32,
    bytes: Vec<u8>,
}
impl Mask {
    fn new(r: i32) -> Self {
        let size = r * 5;
        let mut bytes = Vec::new();
        for j in -size..=size {
            for i in -size..=size {
                let d = (i * i + j * j) as f32 / (r * r) as f32;
                let a = (1. - d / 25.).max(0.).powi(3) * 0.67;
                let b = (1. - d / 4.).max(0.).powi(3) * 0.92;
                bytes.push(((a + b - a * b) * 255.).round() as u8);
            }
        }
        Self { size, bytes }
    }
    fn blit(&self, img: &mut Img<impl DerefMut<Target = [u32]>>, x: i32, y: i32, c: u32, a: f32) {
        let gain = (256. * a).round() as u32;
        let n = self.size;
        let left = (x - n).max(0);
        let right = (x + n + 1).min(img.w);
        if left >= right {
            return;
        }
        for j in (y - n).max(0)..(y + n + 1).min(img.h) {
            let pos = ((j - y + n) * (2 * n + 1) + left - x + n) as usize;
            let row = &mut img.p[(j * img.w + left) as usize..(j * img.w + right) as usize];
            for (out, &v) in row.iter_mut().zip(&self.bytes[pos..]) {
                if v > 0 {
                    *out = mix(*out, 0xff000000 | c, (v as u32 * gain + 128) >> 8);
                }
            }
        }
    }
}
impl Img {
    pub fn new(w: i32, h: i32) -> Self {
        Self {
            w,
            h,
            p: vec![0; (w * h) as usize],
        }
    }
}
impl<P: DerefMut<Target = [u32]>> Img<P> {
    #[inline]
    pub fn dot(&mut self, x: i32, y: i32, c: u32, a: f32) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a < 0.002 {
            return;
        }
        let u = &mut self.p[(x + y * self.w) as usize];
        *u = mix(*u, c | 0xff000000, (a.min(1.) * 255. + 0.5) as u32)
    }
    pub fn ellipse(&mut self, x: f32, y: f32, rx: f32, ry: f32, c: u32, a: f32) {
        for j in (y - ry - 1.) as i32..=(y + ry + 1.) as i32 {
            for i in (x - rx - 1.) as i32..=(x + rx + 1.) as i32 {
                let r = ((i as f32 - x) / rx).powi(2) + ((j as f32 - y) / ry).powi(2);
                self.dot(
                    i,
                    j,
                    c,
                    a * ((1. - r) * rx.min(ry) * 0.5 + 0.5).clamp(0., 1.),
                )
            }
        }
    }
    pub fn line(&mut self, x: f32, y: f32, u: f32, v: f32, c: u32, a: f32) {
        let n = ((x - u).abs().max((y - v).abs()) + 1.) as i32;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let (x, y) = (x + (u - x) * t, y + (v - y) * t);
            let (l, b) = (x.floor() as i32, y.floor() as i32);
            let (dx, dy) = (x - l as f32, y - b as f32);
            self.dot(l, b, c, a * (1. - dx) * (1. - dy));
            self.dot(l + 1, b, c, a * dx * (1. - dy));
            self.dot(l, b + 1, c, a * (1. - dx) * dy);
            self.dot(l + 1, b + 1, c, a * dx * dy)
        }
    }
    pub(crate) fn halo(&mut self, x: i32, y: i32, r: i32, c: u32, a: f32) {
        let inv = 1. / (r * r).max(1) as f32;
        for dy in -r..=r {
            for dx in -r..=r {
                let q = 1. - (dx * dx + dy * dy) as f32 * inv;
                if q > 0. {
                    self.dot(x + dx, y + dy, c, a * q * q * q)
                }
            }
        }
    }
}
impl Img {
    pub fn orient(&self, side: i32) -> Self {
        let mut d = if side < 2 {
            Self::new(self.w, self.h)
        } else {
            Self::new(self.h, self.w)
        };
        for j in 0..self.h {
            for i in 0..self.w {
                let (x, y) = match side {
                    1 => (i, self.h - 1 - j),
                    2 => (j, i),
                    3 => (self.h - 1 - j, i),
                    _ => (i, j),
                };
                d.p[(x + y * d.w) as usize] = self.p[(i + j * self.w) as usize];
            }
        }
        d
    }
}
pub const COLORS: [[u32; 5]; 12] = [
    [0xff3348, 0xffbb36, 0x24df9a, 0x419bff, 0xf458ab],
    [0xffb533, 0xffd66a, 0xff971c, 0xffcd50, 0xffdc84],
    [0xa6ebff, 0x49bdff, 0xe3fbff, 0x678dff, 0x73e3ff],
    [0xff2146, 0xffc43d, 0xff3445, 0xffcf63, 0xff2a39],
    [0xff2234; 5],
    [0x22efbb; 5],
    [0xf2faff; 5],
    [0xff2546, 0xffbf18, 0x1ae976, 0x18afff, 0xc035ff],
    [0x53ffe2, 0x6277ff, 0xc360ff, 0x42cdff, 0x55ffae],
    [0xff4d93, 0xffabcd, 0xf5c087, 0xff7872, 0xffdfc9],
    [0xe34036, 0xffecd0, 0x26c755, 0xffc637, 0xf3f7ff],
    [0xac72ff, 0xf8b3ff, 0x7753ff, 0xdb88ff, 0xfff0fe],
];
pub struct Light {
    pub x: i32,
    pub y: i32,
    pub r: i32,
    pub k: usize,
    pub star: bool,
}
pub struct Art {
    pub base: Img,
    pub lamps: Vec<Light>,
    pub offset: (i32, i32),
    mask: Mask,
    star: Mask,
}
impl Art {
    fn new(base: Img, lamps: Vec<Light>) -> Self {
        let radius = lamps.first().map_or(1, |l| l.r);
        let star = lamps.last().filter(|l| l.star).map_or(1, |l| l.r);
        Self {
            base,
            lamps,
            offset: (0, 0),
            mask: Mask::new(radius),
            star: Mask::new(star),
        }
    }
    pub fn rotate(self, s: i32) -> Self {
        if s == 0 {
            return self;
        }
        let mut lamps = self.lamps;
        for l in &mut lamps {
            (l.x, l.y) = match s {
                1 => (l.x, self.base.h - 1 - l.y),
                2 => (l.y, l.x),
                _ => (self.base.h - 1 - l.y, l.x),
            }
        }
        Self {
            base: self.base.orient(s),
            lamps,
            ..self
        }
    }
    pub fn paint(&self, out: &mut Img<impl DerefMut<Target = [u32]>>, c: &Cfg, t: f32, tree: bool) {
        out.p.copy_from_slice(&self.base.p);
        for l in &self.lamps {
            let (m, p, b, s) = if l.star {
                (c.star, c.star_color, c.star_level, c.star_speed)
            } else if tree {
                (c.branches, c.branch_color, c.branch_level, c.branch_speed)
            } else {
                (c.pattern, c.color, c.level, c.rate)
            };
            if m == 0 {
                continue;
            }
            let (x, y, r) = (l.x, l.y, l.r);
            let k = l.k as f32;
            let f = t * [1.0, 2.1, 3.7][s as usize];
            let wave = match m {
                1 => 1.,
                2 => 0.5 + 0.5 * (f - k * 0.67).cos(),
                3 => 0.5 + 0.5 * f.cos(),
                4 => 0.5 + 0.5 * (f * (1. + 0.45 * (k * 8.73).sin()) + k * 2.67).sin(),
                5 => 0.5 + 0.5 * (f + k * PI).cos(),
                _ => 1.,
            };
            let power = [0.26, 0.48, 0.76, 1.][b as usize] * (0.13 + wave * 0.87);
            let pal = COLORS[p as usize];
            let mut col = pal[l.k % 5];
            if p == 7 {
                // Continuous spectrum. Only the color-fade effect moves the spectrum.
                let hue = (k * 0.094 + if m == 6 { f * 0.16 } else { 0. }).fract() * 6.;
                let rainbow = [
                    0xff2534, 0xffd821, 0x27ed5e, 0x20e7ff, 0x4756ff, 0xed32ff, 0xff2534,
                ];
                let i = hue as usize;
                col = mix(rainbow[i], rainbow[i + 1], (hue.fract() * 255.) as u32);
            } else if m == 6 {
                let g = f * 0.65 + k * 0.14;
                let j = g as usize % 5;
                col = mix(pal[j], pal[(j + 1) % 5], (255. * g.fract()) as u32)
            }
            if l.star {
                self.star.blit(out, x, y, col, power * 0.79)
            } else {
                self.mask.blit(out, x, y, col, power)
            }
            if tree && !l.star && c.tree_form != 0 {
                let r = if c.tree_px == 0 {
                    r as f32
                } else {
                    c.tree_px as f32 * 0.5
                };
                let (x, y) = (x as f32, y as f32);
                let tint = mix(col, 0xffffff, 72);
                let intensity = 0.32 + 0.68 * power;
                match c.tree_form {
                    1 => {
                        out.ellipse(x, y, r, r, tint, intensity);
                        out.ellipse(
                            x - r * 0.25,
                            y - r * 0.25,
                            r * 0.45,
                            r * 0.45,
                            0xfffdf4,
                            intensity,
                        );
                    }
                    2 => {
                        for (dx, dy) in [(1., 0.), (0., 1.), (-1., 0.), (0., -1.)] {
                            out.line(x, y, x + r * dx, y + r * dy, tint, intensity);
                            out.line(
                                x,
                                y,
                                x + 0.45 * r * (dx - dy),
                                y + 0.45 * r * (dx + dy),
                                0xffffff,
                                intensity,
                            );
                        }
                        out.ellipse(x, y, r * 0.4, r * 0.4, 0xffffff, intensity);
                    }
                    3 => {
                        for j in 0..5 {
                            let a = TAU * j as f32 / 5. - PI * 0.5;
                            let b = a + TAU * 2. / 5.;
                            out.line(
                                x + r * a.cos(),
                                y + r * a.sin(),
                                x + r * b.cos(),
                                y + r * b.sin(),
                                0xfffee9,
                                intensity,
                            );
                        }
                        out.ellipse(x, y, r * 0.46, r * 0.46, tint, intensity);
                    }
                    4 => {
                        for j in 0..6 {
                            let a = j as f32 * PI / 3.;
                            let (u, v) = (a.cos() * r, a.sin() * r);
                            out.line(x, y, x + u, y + v, 0xfffeff, intensity);
                            for dir in [-0.24, 0.24] {
                                out.line(
                                    x + u * 0.5,
                                    y + v * 0.5,
                                    x + u * 0.73 - v * dir,
                                    y + v * 0.73 + u * dir,
                                    tint,
                                    intensity,
                                );
                            }
                        }
                    }
                    _ => {
                        out.ellipse(x, y, r * 0.55, r, tint, intensity);
                        out.ellipse(x, y + r * 0.22, r * 0.35, r * 0.48, 0xfffee8, intensity);
                    }
                }
                continue;
            }
            let a = if l.star {
                0.29
            } else if tree {
                0.86
            } else {
                0.62
            };
            out.ellipse(
                x as f32,
                y as f32,
                r as f32 * a,
                r as f32 * a,
                0xfffcea,
                power * 1.3,
            );
            if tree || (c.garland != 4 && l.k % 3 == 0) {
                for i in 1..=r * 3 {
                    let v = power * (1. - i as f32 / (3 * r) as f32).powi(2);
                    for (u, z) in [(0, i), (0, -i), (i, 0), (-i, 0)] {
                        out.dot(x + u, y + z, 0xfff9df, v)
                    }
                }
            }
        }
    }
}
pub fn tree(c: &Cfg, w: i32, h: i32) -> Art {
    decorate_tree(c, &tree_base(c, w, h))
}
pub fn tree_base(c: &Cfg, w: i32, h: i32) -> Img {
    let bytes: &[u8] = match c.model {
        12 => include_bytes!("../assets/t12.png"),
        13 => include_bytes!("../assets/t13.png"),
        14 => include_bytes!("../assets/t14.png"),
        15 => include_bytes!("../assets/t15.png"),
        4 => include_bytes!("../assets/t4.png"),
        5 => include_bytes!("../assets/t5.png"),
        6 => include_bytes!("../assets/t6.png"),
        7 => include_bytes!("../assets/t7.png"),
        8 => include_bytes!("../assets/t8.png"),
        9 => include_bytes!("../assets/t9.png"),
        10 => include_bytes!("../assets/t10.png"),
        11 => include_bytes!("../assets/t11.png"),
        1 => include_bytes!("../assets/t1.png"),
        2 => include_bytes!("../assets/t2.png"),
        3 => include_bytes!("../assets/t3.png"),
        _ => include_bytes!("../assets/t0.png"),
    };
    let mut reader = png::Decoder::new(bytes).read_info().unwrap();
    let mut raw = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut raw).unwrap();
    let mut base = Img::new(w, h);
    // Supersample downscales in premultiplied space.
    let n = (info.height as i32 / h).clamp(2, 5);
    for y in 0..h {
        for x in 0..w {
            let mut a = [0u32; 4];
            for j in 0..n {
                let v = (2 * (y * n + j) + 1) * info.height as i32 / (2 * n * h);
                for i in 0..n {
                    let u = (2 * (x * n + i) + 1) * info.width as i32 / (2 * n * w);
                    let pix = &raw[((u + v * info.width as i32) * 4) as usize..];
                    let op = pix[3] as u32;
                    for b in 0..3 {
                        a[b] += pix[2 - b] as u32 * op
                    }
                    a[3] += op * 255;
                }
            }
            let mut val = 0;
            for b in 0..4 {
                val |= (a[b] / (255 * (n * n) as u32)) << (b * 8)
            }
            base.p[(x + y * w) as usize] = val
        }
    }
    base
}

pub fn decorate_tree(c: &Cfg, base: &Img) -> Art {
    let (w, h) = (base.w, base.h);
    let mut lamps = Vec::new();
    let mut rng = Rng(53245);
    let cx = [
        0.5, 0.475, 0.5, 0.53, 0.5, 0.5, 0.49, 0.49, 0.49, 0.495, 0.495, 0.495, 0.5, 0.5, 0.5, 0.5,
    ][c.model as usize];
    let opaque = |xx: i32, yy: i32| base.p[(xx + yy * w) as usize] >> 24 > 180;
    let mut add = |u: f32, v: f32| {
        let k = lamps.len();
        let x = (u * w as f32) as i32;
        let y = (v * h as f32) as i32;
        if opaque(x, y) {
            lamps.push(Light {
                x,
                y,
                r: if c.tree_px == 0 {
                    (h / 154).max(1)
                } else {
                    (c.tree_px + 1) / 2
                },
                k,
                star: false,
            })
        }
    };
    if c.tree_path != 0 {
        // Use the same opacity threshold as add(). Snap candidates to the nearest branch,
        // keeping lights off transparent gaps on all sixteen trees.
        let rows = c.tree_rows.min(c.tree_count);
        let mut row = 0;
        let mut first = 0;
        for i in 0..c.tree_count {
            // Wider rows near the base carry more lights.
            let end = |j: i32| j + (c.tree_count - rows) * j * (j + 3) / (rows * (rows + 3));
            while row + 1 < rows && i >= end(row + 1) {
                first = end(row + 1);
                row += 1;
            }
            let u = (i - first) as f32 + 0.5;
            let u = u / (end(row + 1) - first) as f32;
            let t = (i as f32 + 0.5) / c.tree_count as f32;
            let band = (row as f32 + 0.5) / rows as f32;
            let (x, y) = match c.tree_path {
                1 => (
                    2. * u - 1.,
                    band + 0.48 * ((u * PI).sin() - 0.5) / rows as f32,
                ),
                2 => ((t * TAU * rows as f32).sin(), t),
                3 => (
                    (2. * u - 1.) * if row % 2 == 0 { 1. } else { -1. },
                    (row as f32 + u) / rows as f32,
                ),
                4 => ((rng.rand() * 2. - 1.), rng.rand().sqrt()),
                _ => ((if i % 2 == 0 { -1. } else { 1. }), t),
            };
            let mut yy = ((0.16 + 0.63 * y + c.tree_shift as f32 * 0.01) * h as f32) as i32;

            let Some((a, b)) = (0..h).find_map(|delta| {
                for q in [yy + delta, yy - delta] {
                    if !(0..h).contains(&q) {
                        continue;
                    }
                    if let Some(a) = (0..w).find(|&v| opaque(v, q)) {
                        let b = (a..w).rev().find(|&v| opaque(v, q)).unwrap();
                        yy = q;
                        return Some((a, b));
                    }
                }
                None
            }) else {
                continue;
            };
            let wanted = ((a + b) as f32 * 0.5 + (b - a) as f32 * x * c.tree_width as f32 * 0.005)
                .round() as i32;
            let xx = (a..=b)
                .filter(|&q| opaque(q, yy))
                .min_by_key(|&q| (q - wanted).abs())
                .unwrap();
            add((xx as f32 + 0.5) / w as f32, (yy as f32 + 0.5) / h as f32);
        }
    } else if c.model == 0 {
        for (x, y) in [
            (372, 387),
            (438, 378),
            (650, 427),
            (727, 479),
            (209, 529),
            (286, 542),
            (521, 578),
            (732, 550),
            (753, 627),
            (402, 656),
            (516, 659),
            (606, 683),
            (680, 708),
            (201, 729),
            (396, 773),
            (547, 785),
            (811, 778),
            (150, 916),
            (317, 924),
            (609, 886),
            (714, 912),
            (228, 959),
            (367, 974),
            (532, 957),
            (682, 996),
            (852, 964),
            (164, 1141),
            (279, 1126),
            (430, 1102),
            (605, 1090),
            (778, 1117),
            (917, 1071),
            (97, 1195),
            (465, 1238),
            (644, 1243),
            (813, 1185),
        ] {
            add(x as f32 / 1024., y as f32 / 1536.)
        }
    } else {
        for row in 0..6 {
            let len = 5 + row * 2;
            for j in 0..len {
                let z = j as f32 / (len - 1) as f32 * 2. - 1.;
                let u = cx + z * (0.09 + 0.061 * row as f32);
                let v = 0.184
                    + 0.112 * row as f32
                    + 0.044 * (1. - z * z)
                    + 0.018 * z * (if row % 2 == 0 { 1. } else { -1. })
                    + rng.rand() * 0.015;
                add(u, v)
            }
        }
    }
    lamps.push(Light {
        x: (w as f32 * cx) as i32,
        y: (h as f32
            * if c.model == 0 {
                0.081
            } else if c.model >= 12 {
                0.052
            } else if c.model >= 8 {
                0.043
            } else {
                0.064
            }) as i32,
        r: (h / 36).max(2),
        k: 0,
        star: true,
    });
    // Coordinates stored in the INI refer to the visible tree. The halo may
    // extend beyond the source PNG, in particular above the star.
    let (mut left, mut top, mut right, mut bottom) = (1, 1, 1, 1);
    for l in &lamps {
        let extent = l.r * 5 + 2;
        left = left.max(extent - l.x);
        top = top.max(extent - l.y);
        right = right.max(l.x + extent - w + 1);
        bottom = bottom.max(l.y + extent - h + 1);
    }
    let mut padded = Img::new(w + left + right, h + top + bottom);
    for y in 0..h {
        let start = ((y + top) * padded.w + left) as usize;
        padded.p[start..start + w as usize]
            .copy_from_slice(&base.p[(y * w) as usize..((y + 1) * w) as usize]);
    }
    for light in &mut lamps {
        light.x += left;
        light.y += top;
    }
    let mut result = Art::new(padded, lamps);
    result.offset = (left, top);
    result
}
pub const WIRES: [u32; 8] = [
    0x174238, 0x10151d, 0xe9f4ff, 0xa6b5ca, 0xeeb85d, 0xc76d45, 0xb52e46, 0x4894c6,
];
fn cable(c: &Cfg, base: &mut Img, x: f32, y: f32, along: f32, vertical: bool) {
    if c.wire == 0 {
        return;
    }
    let width = c.wire_width as f32 * if vertical { 0.65 } else { 1. };
    let alpha = c.wire_alpha as f32 / 100.;
    let color = WIRES[c.wire_color as usize];
    let shift = if c.wire == 3 {
        (along * 0.65).sin() * width * 0.5
    } else {
        0.
    };
    let pixel = |img: &mut Img, d: f32, col, opacity| {
        let (xx, yy) = if vertical { (x + d, y) } else { (x, y + d) };
        img.ellipse(
            xx,
            yy,
            if vertical {
                (width * 0.5).max(0.6)
            } else {
                0.85
            },
            if vertical {
                0.85
            } else {
                (width * 0.5).max(0.6)
            },
            col,
            opacity,
        );
    };
    if c.wire == 2 && (along as i32) % 12 >= 8 {
        return;
    }
    if c.wire == 3 {
        pixel(base, -shift, mix(color, 0xeaf8ff, 125), alpha);
    }
    pixel(base, shift, color, alpha);
    if width >= 2. && !vertical {
        base.dot(
            x.round() as i32,
            (y + shift - width * 0.18).round() as i32,
            0xffffff,
            0.22 * alpha,
        )
    }
}

// Keep empty margins out of the actual Windows bitmaps, even for detached strands.
pub fn strands(c: &Cfg, w: i32, h: i32) -> Vec<(Art, i32, i32)> {
    let mut result = vec![];
    if c.lights == 0 {
        return result;
    }
    for side in 0..4 {
        if c.sides & (1 << side) == 0 {
            continue;
        }
        let (inset, len, pos) = c.side_settings(side);
        let (axis, cross) = if side < 2 { (w, h) } else { (h, w) };
        let length = ((axis * len + 50) / 100).max(1);
        let start = (axis - length) * pos / 100;
        let mut a = garland(c, length, side);
        let depth = if side < 2 { a.base.h } else { a.base.w };
        let (pad, outer) = a.offset;
        let distance = (cross - (depth - outer)).max(0) * inset / 100;
        let inward = if side % 2 == 0 {
            distance - outer
        } else {
            cross - depth + outer - distance
        };
        let (x, y) = if side < 2 {
            (start - pad, inward)
        } else {
            (inward, start - pad)
        };
        // Only discard pixels outside the selected monitor, never the halo
        // in a free margin or at the ends of a shortened wire.
        let left = (-x).max(0);
        let top = (-y).max(0);
        let width = (w - x).min(a.base.w) - left;
        let height = (h - y).min(a.base.h) - top;
        if width < 1 || height < 1 {
            continue;
        }
        if width != a.base.w || height != a.base.h {
            let mut cropped = Img::new(width, height);
            for row in 0..height {
                let src = ((row + top) * a.base.w + left) as usize;
                let dst = (row * width) as usize;
                cropped.p[dst..dst + width as usize]
                    .copy_from_slice(&a.base.p[src..src + width as usize]);
            }
            for lamp in &mut a.lamps {
                lamp.x -= left;
                lamp.y -= top;
            }
            a.base = cropped;
            a.offset = if side < 2 {
                (pad - left, outer - top)
            } else {
                (pad - top, outer - left)
            };
        }
        result.push((a, x + left, y + top))
    }
    result
}

pub fn garland(c: &Cfg, w: i32, side: i32) -> Art {
    let natural = [9., 9., 5.4, 13., 8., 16.56][c.garland as usize];
    let z: f32 = [0.72, 1., 1.43, c.lamp_px as f32 / natural][c.bulb_size as usize];
    let radius = match c.garland {
        2 => 2.7,
        3 => 6.5,
        4 => 4.,
        5 => 6.,
        _ => 4.5,
    } * z;
    let pad = (radius * 5.).ceil() as i32 + 5;
    let outer = pad.max(if c.garland == 1 { 32 } else { 0 });
    let anchor = outer as f32
        + if c.garland == 1 {
            15. * z
        } else {
            3.0_f32.max(c.wire_width as f32)
        };
    let drop = c.drop_length() as f32;
    let h = (anchor + c.sag as f32 + drop + 32. * z + pad as f32).ceil() as i32;
    let mut base = Img::new(w + pad * 2, h);
    let mut lamps = vec![];
    let mut rng = Rng(431);
    let span = w as f32 / (w as f32 / c.span as f32).round().max(1.);
    let cord = |x: f32| anchor + (1. - (x * TAU / span).cos()) * c.sag as f32 * 0.5;
    // Sampling along steep slopes avoids gaps even at maximum sag.
    let mut arc = Vec::new();
    if c.lamp_mode != 0 {
        arc.reserve(w as usize + 1);
        arc.push(0.);
    }
    let mut last_y = cord(0.);
    for i in 0..w {
        let x = (i + pad) as f32;
        let y = cord(i as f32);
        if i > 0 && !arc.is_empty() {
            arc.push(arc.last().unwrap() + ((y - last_y).powi(2) + 1.).sqrt());
        }
        let samples = (y - last_y).abs().ceil().max(1.) as i32;
        for j in 1..=samples {
            let f = j as f32 / samples as f32;
            cable(
                c,
                &mut base,
                x - 1. + f,
                last_y + (y - last_y) * f,
                i as f32,
                false,
            );
        }
        last_y = y;
        if c.garland == 1 {
            for a in [-1., 1.] {
                let u = x + (10. + rng.rand() * 11.) * z;
                let v = y + a * (4. + rng.rand() * 9.) * z;
                base.line(x, y, u, v, 0x113d31, 1.);
                for k in 0..10 {
                    let f = k as f32 / 10.;
                    let (s, t) = (x + (u - x) * f, y + (v - y) * f);
                    let tint = [
                        0x07422d, 0x0c6344, 0x225d41, 0x337856, 0x599575, 0x2b614d, 0x153e33,
                    ][(rng.rand() * 7.) as usize];
                    base.line(
                        s,
                        t,
                        s + (2. + rng.rand() * 6.) * z,
                        t + (rng.rand() - 0.5) * 12. * z,
                        tint,
                        0.88,
                    );
                }
            }
        }
    }
    let spacing = match c.garland {
        2 => 29.,
        4 => 26.,
        _ => 39.,
    };
    let corner = |near| {
        if side >= 2
            && w > 160
            && c.side_settings(side).1 == 100
            && c.side_settings(side).0 == 0
            && c.sides & (1 << near) != 0
            && c.side_settings(near).0 == 0
            && c.side_settings(near).1 == 100
        {
            (drop + 20. * z).min(w as f32 * 0.23)
        } else {
            0.
        }
    };
    let (start, end) = (corner(0), w as f32 - corner(1));
    let (n, first, pitch) = if c.lamp_mode == 0 {
        let n = (w as f32 * c.density as f32 / (100. * spacing * z))
            .round()
            .max(1.) as i32;
        (n, 0., w as f32 / n as f32)
    } else {
        // Measure along the wire, not its horizontal projection. Leave room for
        // adjacent strands before distributing the requested number of lamps.
        arc.push(arc.last().unwrap() + ((cord(w as f32) - last_y).powi(2) + 1.).sqrt());
        let a = arc[start.ceil() as usize];
        let length = arc[end.floor() as usize] - a;
        if c.lamp_mode == 1 {
            let per_drop = if c.garland == 2 {
                (drop * 0.65 / (14. * z)).round().clamp(1., 10.) as i32
            } else {
                1
            };
            let n = (c.lamp_count + per_drop - 1) / per_drop;
            (n, a, length / n as f32)
        } else {
            let gap = c.lamp_step as f32;
            let n = (length / gap).floor().max(1.) as i32;
            (n, a + (length - gap * n as f32) * 0.5, gap)
        }
    };
    let mut seg = 1;
    for i in 0..n {
        let distance = first + (i as f32 + 0.5) * pitch;
        let at = if c.lamp_mode == 0 {
            if distance < start || distance > end {
                continue;
            }
            distance
        } else {
            while seg < arc.len() - 1 && arc[seg] < distance {
                seg += 1;
            }
            (seg - 1) as f32 + (distance - arc[seg - 1]) / (arc[seg] - arc[seg - 1])
        };
        let x = at + pad as f32;
        let y = cord(at);
        let col = COLORS[c.color as usize][i as usize % 5];
        let factor = match c.lengths {
            1 => {
                if i % 2 == 0 {
                    1.
                } else {
                    0.50
                }
            }
            2 => 0.25 + 0.75 * rng.rand(),
            _ if c.garland == 2 => [1., 0.5, 0.75, 0.25, 0.75, 0.50][i as usize % 6],
            _ => 1.,
        };
        let length = drop * factor;
        let d = y + length + if c.garland == 1 { 5. * z } else { 0. };
        if d > y && c.wire != 0 {
            for j in 0..=(d - y).ceil() as i32 {
                cable(c, &mut base, x, y + j as f32, j as f32, true)
            }
        }
        if c.garland == 2 {
            let count = if c.lamp_mode == 1 {
                (i + 1) * c.lamp_count / n - i * c.lamp_count / n
            } else {
                (length / (14. * z)).round().clamp(1., 10.) as i32
            };
            for j in 1..=count {
                let yy = y + length * j as f32 / count as f32;
                base.ellipse(x, yy, 2. * z, 3. * z, col, 1.);
                lamps.push(Light {
                    x: x.round() as i32,
                    y: yy.round() as i32,
                    r: (2.7 * z).round() as i32,
                    k: i as usize,
                    star: false,
                });
            }
            continue;
        }
        if c.garland == 4 || c.garland == 5 {
            let r = radius;
            let (x, y) = (x.round(), d.round());
            if c.garland == 4 {
                base.ellipse(x, y, r + 0.7, r + 0.7, mix(col, 0x0b1324, 105), 1.);
                base.ellipse(x, y, r, r, col, 1.);
                base.ellipse(
                    x - r * 0.28,
                    y - r * 0.33,
                    r * 0.25,
                    r * 0.25,
                    0xfff9e8,
                    0.93,
                );
            } else {
                let t = 1.38 * r;
                for k in 0..10 {
                    let vertex = |i: i32| {
                        let a = i as f32 * PI / 5. - PI / 2.;
                        let d = if i % 2 == 0 { t } else { 0.47 * t };
                        (d * a.cos(), d * a.sin())
                    };
                    let (ax, ay) = vertex(k);
                    let (bx, by) = vertex(k + 1);
                    let color = mix(col, 0xfff2c3, if k % 2 == 0 { 45 } else { 145 });
                    for j in 0..=12 {
                        let f = j as f32 / 12.;
                        base.line(
                            x,
                            y,
                            x + ax + (bx - ax) * f,
                            y + ay + (by - ay) * f,
                            color,
                            1.,
                        );
                    }
                }
            }
            lamps.push(Light {
                x: x as i32,
                y: y as i32,
                r: r.round() as i32,
                k: i as usize,
                star: false,
            });
            continue;
        }
        let r = if c.garland == 3 { 6.5 * z } else { 4.5 * z };
        let ry = if c.garland == 3 { r } else { 7. * z };

        base.ellipse(x, d - 4. * z, 3.3 * z, 4. * z, 0x1c302c, 1.);
        for j in 0..3 {
            base.line(
                x - 2.6 * z,
                d - (j * 2) as f32 * z,
                x + 2.6 * z,
                d - (j * 2) as f32 * z,
                0xb4a476,
                0.95,
            );
        }
        let y = d + ry - 1.;
        base.ellipse(x, y, r + 0.6, ry + 0.6, 0x28171b, 0.8);
        for j in (0..=9).rev() {
            let f = j as f32 / 10.;
            base.ellipse(
                x - (1. - f) * z,
                y - (1. - f) * z,
                (r * f).max(0.6),
                (ry * f).max(0.6),
                mix(col, 0x201321, (160. * f * f) as u32),
                0.97,
            );
        }
        base.ellipse(
            x - r * 0.39,
            y - ry * 0.47,
            1.1 * z,
            1.75 * z,
            0xffffff,
            0.93,
        );
        base.ellipse(
            x + r * 0.47,
            y + ry * 0.25,
            0.75 * z,
            1.2 * z,
            0xffefde,
            0.65,
        );
        lamps.push(Light {
            x: x as i32,
            y: y as i32,
            r: r.round() as i32,
            k: i as usize,
            star: false,
        });
    }
    let depth = lamps
        .iter()
        .map(|l| l.y + l.r * 5 + 3)
        .max()
        .unwrap_or(1)
        .max((anchor + c.sag as f32 + if c.garland == 1 { 21. * z } else { 7. }).ceil() as i32);
    base.p.resize((base.w * depth) as usize, 0);
    base.h = depth;
    let mut result = Art::new(base, lamps).rotate(side);
    result.offset = (pad, outer);
    result
}
pub fn drift(w: i32, phase: i32) -> Img {
    let mut a = Img::new(w, 38);
    for x in 0..w {
        let t = x as f32;
        let h = (phase as f32
            * (2.5 + 0.57 * (t * 0.016).sin() + 0.4 * (t * 0.052).cos() + 0.39 * (t * 0.006).cos()))
            as i32;
        for j in 0..h {
            let f = j as f32 / h as f32;
            a.dot(
                x,
                37 - j,
                mix(0x7cacd0, 0xf7ffff, (f * 255.) as u32),
                0.66 + f * 0.32,
            );
        }
    }
    a
}
pub fn frost(n: i32, corner: i32) -> Img {
    let mut a = Img::new(n, n);
    let mut rng = Rng(8824 + corner as u32);
    a.halo(0, 0, n, 0xbbebff, 0.64);
    for i in 0..17 {
        let f = (i as f32 + 0.1) * 1.56 / 17.;
        let (v, u) = f.sin_cos();
        let len = n as f32 * (0.28 + rng.rand() * 0.71);
        a.line(0., 0., u * len, v * len, 0xf4ffff, 0.8);
        for j in 1..34 {
            let g = j as f32 / 34.;
            let x = g * len * u;
            let y = g * len * v;
            for d in [-1., 1.] {
                let (dy, dx) = (f + d * 0.7).sin_cos();
                let l = (1. - g) * len * 0.24 * rng.rand();
                a.line(x, y, x + dx * l, y + dy * l, 0xefffff, 0.7);
                for k in 1..8 {
                    let s = l * k as f32 / 8.;
                    a.line(
                        x + dx * s,
                        y + dy * s,
                        x + dx * s + u * l * 0.23,
                        y + dy * s + v * l * 0.23,
                        0xc1eeff,
                        0.56,
                    );
                }
            }
        }
    }
    if corner & 1 != 0 {
        for line in a.p.chunks_exact_mut(n as usize) {
            line.reverse()
        }
    }
    if corner & 2 != 0 {
        a = a.orient(1)
    }
    a
}
