// The editor owns its textures only while open. Shared by Win32 and the visual tests.
use crate::{
    art::{self, Art, Img},
    config::Cfg,
    weather::Weather,
};
use fontdue::Font;
pub const W: i32 = 1080;
pub const H: i32 = 710;
const PW: i32 = 388;
const PH: i32 = 450;
const BG: u32 = 0x0c1220;
const CARD: u32 = 0x161f31;
const MUTED: u32 = 0xaabbd0;
const FG: u32 = 0xeff6ff;
const ACC: u32 = 0x63ead9;
const BORDER: u32 = 0x2b394e;
const NAMES: [&str; 16] = [
    "Подарки",
    "Серебряная лента",
    "Лесная ель",
    "Плюшевая",
    "Розовый иней",
    "Пуансеттия",
    "Деревянная",
    "Леденцы",
    "Снежная шапка",
    "Лунная ночь",
    "Оригами",
    "Пряники",
    "Бордо",
    "Лёд и сапфир",
    "Шампань",
    "Северное сияние",
];
#[derive(Clone, Copy)]
pub enum Action {
    Id(u32),
    Set(fn(&mut Cfg, i32), i32),
    Tab(i32),
    Group(i32),
    Slide(fn(&mut Cfg, i32), i32, i32, i32),
    Close,
}
type Rect = (i32, i32, i32, i32);
struct Hit(Rect, Action);
struct Canvas {
    im: Img,
    font: [Font; 2],
    hits: Vec<Hit>,
}
fn png(bytes: &[u8]) -> Img {
    let mut read = png::Decoder::new(bytes).read_info().unwrap();
    let mut raw = vec![0; read.output_buffer_size()];
    let info = read.next_frame(&mut raw).unwrap();
    let mut d = Img::new(info.width as i32, info.height as i32);
    for (p, q) in d.p.iter_mut().zip(raw.chunks_exact(4)) {
        let a = q[3] as u32;
        *p = (a << 24)
            | ((a * q[0] as u32 / 255) << 16)
            | ((a * q[1] as u32 / 255) << 8)
            | (a * q[2] as u32 / 255);
    }
    d
}
fn paste(dst: &mut Img, s: &Img, x: i32, y: i32) {
    for j in (-y).max(0)..s.h.min(dst.h - y) {
        for i in (-x).max(0)..s.w.min(dst.w - x) {
            let v = s.p[(j * s.w + i) as usize];
            let a = 255 - (v >> 24);
            if a == 255 {
                continue;
            }
            let d = &mut dst.p[((j + y) * dst.w + x + i) as usize];
            if a == 0 {
                *d = v;
                continue;
            }
            let comp = |k: u32| (((v >> k & 255) + (*d >> k & 255) * a / 255).min(255)) << k;
            *d = 0xff000000 | comp(0) | comp(8) | comp(16)
        }
    }
}
fn rounded(im: &mut Img, (x, y, w, h): Rect, r: i32, color: u32) {
    let r = r.min(w / 2).min(h / 2);
    for j in 0..h {
        let a = (r - 1 - j.min(h - 1 - j)).max(0);
        let off = if a == 0 {
            0
        } else {
            r - ((r * r - a * a) as f32).sqrt().round() as i32
        };
        let start = ((j + y) * im.w + x + off) as usize;
        im.p[start..start + (w - 2 * off) as usize].fill(0xff000000 | color);
    }
}
impl Canvas {
    fn new() -> Self {
        let load =
            |b: &'static [u8]| Font::from_bytes(b, fontdue::FontSettings::default()).unwrap();
        Self {
            im: Img::new(W, H),
            font: [
                load(include_bytes!("../assets/400Regular.ttf")),
                load(include_bytes!("../assets/700Bold.ttf")),
            ],
            hits: vec![],
        }
    }
    fn txt(
        &mut self,
        x: i32,
        cy: i32,
        w: i32,
        s: &str,
        sz: i32,
        col: u32,
        bold: bool,
        center: bool,
    ) {
        let f = &self.font[bold as usize];
        let mut size = sz as f32;
        let measure = |size: f32| {
            s.chars()
                .map(|c| f.metrics(c, size).advance_width)
                .sum::<f32>()
        };
        let mut width = measure(size);
        if width > w as f32 {
            size *= w as f32 / width;
            width = measure(size)
        }
        let mut xx = x as f32 + if center { (w as f32 - width) / 2. } else { 0. };
        let base = cy + (size * 0.36).round() as i32;
        for c in s.chars() {
            let (m, img) = f.rasterize(c, size);
            for j in 0..m.height {
                for i in 0..m.width {
                    self.im.dot(
                        xx.round() as i32 + m.xmin + i as i32,
                        base - m.ymin - m.height as i32 + j as i32,
                        col,
                        img[j * m.width + i] as f32 / 255.,
                    );
                }
            }
            xx += m.advance_width;
        }
    }
    fn label(&mut self, x: i32, y: i32, w: i32, t: &str) {
        self.txt(x, y, w, t, 14, FG, false, false)
    }
    fn rect(&mut self, r: Rect, radius: i32, c: u32) {
        rounded(&mut self.im, r, radius, c)
    }
    fn bind(&mut self, r: Rect, a: Action) {
        self.hits.push(Hit(r, a))
    }
    fn btn(&mut self, r: Rect, s: &str, sel: bool, a: Action) {
        let (x, y, w, h) = r;
        self.rect(r, 8, if sel { 0x20464e } else { 0x1e293e });
        self.txt(
            x + 7,
            y + h / 2,
            w - 14,
            s,
            14,
            if sel { ACC } else { FG },
            sel,
            true,
        );
        self.bind(r, a)
    }
    fn toggle(&mut self, x: i32, y: i32, w: i32, s: &str, v: bool, a: Action) {
        self.label(x, y, w - 48, s);
        self.rect(
            (x + w - 38, y - 11, 38, 22),
            11,
            if v { ACC } else { 0x455168 },
        );
        self.im.ellipse(
            (x + w - if v { 11 } else { 27 }) as f32,
            y as f32,
            7.5,
            7.5,
            if v { 0x0e2732 } else { FG },
            1.,
        );
        self.bind((x, y - 17, w, 34), a)
    }
    fn choice(&mut self, r: Rect, s: &str, v: i32, func: fn(i32) -> Action) {
        let (x, y, w, h) = r;
        let n = s.split('|').count() as i32;
        for (k, name) in s.split('|').enumerate() {
            let i = k as i32;
            self.btn(
                (x + i * w / n, y, (i + 1) * w / n - i * w / n - 5, h),
                name,
                v == i,
                func(i),
            );
        }
    }
    fn slide(
        &mut self,
        y: i32,
        title: &str,
        value: i32,
        lo: i32,
        hi: i32,
        step: i32,
        set: fn(&mut Cfg, i32),
    ) {
        self.label(438, y, 178, title);
        let x = 622;
        let width = 308;
        let u = (value.clamp(lo, hi) - lo) * width / (hi - lo);
        self.rect((x, y - 2, width, 5), 2, 0x394761);
        self.rect((x, y - 2, u, 5), 2, ACC);
        self.im.ellipse((x + u) as f32, y as f32, 8., 8., ACC, 1.);
        self.bind((x, y - 15, width + 1, 30), Action::Slide(set, lo, hi, step));
        self.btn(
            (946, y - 15, 28, 30),
            "−",
            false,
            Action::Set(set, (value - step).clamp(lo, hi)),
        );
        self.txt(974, y, 52, &value.to_string(), 15, FG, true, true);
        self.btn(
            (1027, y - 15, 29, 30),
            "+",
            false,
            Action::Set(set, (value + step).clamp(lo, hi)),
        );
    }
    fn tile(&mut self, r: Rect, on: bool, name: &str, act: Action) {
        let (x, y, w, h) = r;
        self.rect(r, 11, if on { ACC } else { BORDER });
        let s = if on { 2 } else { 1 };
        self.rect(
            (x + s, y + s, w - s * 2, h - s * 2),
            10,
            if on { 0x17353f } else { CARD },
        );
        self.txt(
            x + 7,
            y + h - 17,
            w - 14,
            name,
            13,
            if on { ACC } else { FG },
            on,
            true,
        );
        self.bind(r, act);
        if on {
            let (a, b) = ((x + w - 17) as f32, (y + 16) as f32);
            self.im.ellipse(a, b, 8., 8., ACC, 1.);
            for i in [0., 1.] {
                self.im.line(a - 4., b + i, a - 1., b + 3. + i, BG, 1.);
                self.im.line(a - 1., b + 3. + i, a + 4., b - 3. + i, BG, 1.);
            }
        }
    }
}
struct Sprite {
    art: Art,
    buf: Img,
    x: i32,
    y: i32,
    tree: bool,
}
impl Sprite {
    fn new(a: Art, x: i32, y: i32, tree: bool) -> Self {
        Self {
            x: x - a.offset.0,
            y: y - a.offset.1,
            buf: a.base.clone(),
            art: a,
            tree,
        }
    }
    fn draw(&mut self, o: &mut Img, c: &Cfg, t: f32) {
        self.art.paint(&mut self.buf, c, t, self.tree);
        paste(o, &self.buf, self.x, self.y);
    }
}
struct Scene {
    wall: Img,
    bg: Img,
    frame: Img,
    tree: Option<Sprite>,
    edges: Vec<Sprite>,
    weather: Weather,
    flakes: Vec<Img>,
    last: Option<Cfg>,
}
impl Scene {
    fn new() -> Self {
        let mut wall = png(include_bytes!("../assets/scene.png"));
        for p in &mut wall.p {
            let k = |b: u32| (((*p >> b) & 255) * 63 / 100) << b;
            *p = 0xff000000 | k(0) | k(8) | k(16);
        }
        Self {
            bg: wall.clone(),
            frame: wall.clone(),
            wall,
            tree: None,
            edges: vec![],
            weather: Weather::new(0, PW, PH),
            flakes: vec![],
            last: None,
        }
    }
    fn sync(&mut self, c: &Cfg) {
        let old = self.last.as_ref();
        if old.map(|v| (v.model, v.height.min(371), v.tree))
            != Some((c.model, c.height.min(371), c.tree))
        {
            let h = (c.height * 2 / 3 + 86).clamp(96, 333);
            let (_, _, w, h) = Cfg {
                height: h,
                ..c.clone()
            }
            .geometry(PW, PH);
            self.tree = (c.tree == 1)
                .then(|| Sprite::new(art::tree(c, w, h), (PW - w) / 2, PH - h - 38, true));
        }
        if old.map(|v| {
            (
                v.garland,
                v.edges,
                v.lights,
                v.bulb_size,
                v.color,
                v.density,
            )
        }) != Some((
            c.garland,
            c.edges,
            c.lights,
            c.bulb_size,
            c.color,
            c.density,
        )) {
            self.edges.clear();
            if c.lights == 1 {
                for side in match c.edges {
                    1 => 0..2,
                    2 => 0..4,
                    3 => 2..4,
                    _ => 0..1,
                } {
                    let a = art::garland(c, if side < 2 { PW } else { PH }, side);
                    let x = if side == 3 { PW - a.base.w } else { 0 };
                    let y = if side == 1 { PH - a.base.h } else { 0 };
                    self.edges.push(Sprite::new(a, x, y, false));
                }
            }
        }
        if old.map(|v| (v.kind, v.size, v.alpha, v.count, v.snow))
            != Some((c.kind, c.size, c.alpha, c.count, c.snow))
        {
            self.flakes = (0..12).map(|i| art::snowflake(c, i)).collect();
            self.weather = Weather::new(if c.snow == 1 { (c.count / 2).max(4) } else { 0 }, PW, PH)
        }
        self.bg.p.copy_from_slice(&self.wall.p);
        if c.frost != 0 {
            let n = c.frost * 64;
            for i in 0..4 {
                paste(
                    &mut self.bg,
                    &art::frost(n, i),
                    if i % 2 == 0 { 0 } else { PW - n },
                    if i < 2 { 0 } else { PH - n },
                )
            }
        }
        if c.drift != 0 && c.snow != 0 {
            paste(&mut self.bg, &art::drift(PW, 7), 0, PH - 38)
        }
        self.last = Some(c.clone())
    }
    fn frame(&mut self, d: &mut Img, c: &Cfg, t: f32, dt: f32) {
        let o = &mut self.frame;
        o.p.copy_from_slice(&self.bg.p);
        for a in &mut self.edges {
            a.draw(o, c, t)
        }
        self.weather.step(c, dt, PW, PH);
        for (i, f) in self.weather.drops.iter().enumerate() {
            if f.y >= c.margin as f32 * 0.36 {
                paste(o, &self.flakes[i % 12], f.x as i32, f.y as i32)
            }
        }
        if let Some(a) = &mut self.tree {
            a.draw(o, c, t)
        }
        for y in 0..PH {
            let dy = (15 - y.min(PH - y - 1)).max(0);
            let left = 16 - ((256 - dy * dy) as f32).sqrt().round() as i32;
            let off = ((92 + y) * W + 24) as usize;
            let row = (y * PW) as usize;
            d.p[off + left as usize..off + (PW - left) as usize]
                .copy_from_slice(&o.p[row + left as usize..row + (PW - left) as usize]);
        }
    }
}
pub struct Editor {
    canvas: Canvas,
    logo: Img,
    thumbs: Vec<Img>,
    scene: Scene,
    pub tab: i32,
    pub group: i32,
    pub selected: Option<usize>,
    pub dragging: Option<usize>,
}
impl Editor {
    pub fn new() -> Self {
        let thumbs = (0..16)
            .map(|model| {
                let c = Cfg {
                    model,
                    height: 68,
                    ..Default::default()
                };
                let (_, _, w, h) = c.geometry(140, 106);
                let a = art::tree(&c, w, h);
                let mut o = a.base.clone();
                a.paint(&mut o, &c, 0., true);
                o
            })
            .collect();
        Self {
            canvas: Canvas::new(),
            logo: png(include_bytes!("../assets/logo.png")),
            thumbs,
            scene: Scene::new(),
            tab: 0,
            group: 0,
            selected: None,
            dragging: None,
        }
    }
    pub fn image(&self) -> &Img {
        &self.canvas.im
    }
    pub fn at(&self, x: i32, y: i32) -> Option<usize> {
        self.canvas
            .hits
            .iter()
            .position(|Hit((a, b, w, h), _)| x >= *a && y >= *b && x < a + w && y < b + h)
    }
    pub fn pick(&mut self, k: usize, x: Option<i32>) -> Action {
        let Some(&Hit((l, _, w, _), a)) = self.canvas.hits.get(k) else {
            return Action::Id(0);
        };
        if let Action::Slide(set, lo, hi, step) = a {
            if x.is_some() {
                self.dragging = Some(k);
            }
            let p = (x.unwrap_or(l + w / 2) - l).clamp(0, w - 1);
            let raw = lo + (hi - lo) * p / (w - 1);
            return Action::Set(
                set,
                if p == 0 {
                    lo
                } else if p == w - 1 {
                    hi
                } else {
                    ((raw + step / 2) / step * step).clamp(lo, hi)
                },
            );
        }
        a
    }
    pub fn focus(&mut self, reverse: bool) {
        let count = self.canvas.hits.len();
        self.selected = Some(
            self.selected
                .map_or(if reverse { count - 1 } else { 0 }, |i| {
                    (i + if reverse { count - 1 } else { 1 }) % count
                }),
        );
    }
    pub fn animate(&mut self, c: &Cfg, t: f32, dt: f32) {
        self.scene.frame(&mut self.canvas.im, c, t, dt)
    }
    pub fn layout(&mut self, c: &Cfg, paused: bool, auto: bool, screens: i32, info: &str, t: f32) {
        use Action::*;
        let d = &mut self.canvas;
        d.hits.clear();
        d.im.p.fill(0xff000000 | BG);
        d.rect((0, 0, W, 70), 0, 0x101928);
        d.rect((0, 69, W, 1), 0, BORDER);
        paste(&mut d.im, &self.logo, 24, 15);
        d.txt(78, 35, 215, "Wanned Christmas", 21, FG, true, false);
        let mut x = 318;
        for (i, (name, w)) in [
            ("Ёлки", 84),
            ("Гирлянды", 126),
            ("Подсветка", 130),
            ("Снег", 90),
            ("Эффекты", 120),
            ("Система", 116),
        ]
        .into_iter()
        .enumerate()
        {
            let on = self.tab == i as i32;
            d.txt(x, 35, w, name, 16, if on { ACC } else { MUTED }, on, true);
            if on {
                d.rect((x + 10, 66, w - 20, 3), 1, ACC)
            }
            d.bind((x, 6, w, 62), Tab(i as i32));
            x += w + 9;
        }
        d.rect((24, 557, PW, 76), 12, CARD);
        for (i, (name, val, f)) in [
            (
                "Ёлка",
                c.tree,
                (|s: &mut Cfg, v| s.tree = v) as fn(&mut Cfg, i32),
            ),
            ("Гирлянда", c.lights, |s, v| s.lights = v),
            ("Снег", c.snow, |s, v| s.snow = v),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 24 + i as i32 * 129;
            d.txt(x, 578, 129, name, 14, FG, true, true);
            d.rect(
                (x + 44, 594, 42, 23),
                11,
                if val == 1 { ACC } else { 0x43516a },
            );
            d.im.ellipse(
                (x + if val == 1 { 74 } else { 55 }) as f32,
                605.,
                8.,
                8.,
                if val == 1 { BG } else { FG },
                1.,
            );
            d.bind((x, 558, 128, 73), Set(f, 1 - val));
        }
        let title = [
            "Модель ёлки",
            "Гирлянда",
            "Настройки света",
            "Снег и ветер",
            "Дополнительные эффекты",
            "Система",
        ][self.tab as usize];
        d.txt(438, 106, 360, title, 23, FG, true, false);
        if self.tab == 5 {
            d.btn((875, 89, 181, 34), "Выйти из программы", false, Id(8));
        }
        macro_rules! toggle {
            ($x:expr,$y:expr,$w:expr,$title:expr,$field:ident) => {
                d.toggle(
                    $x,
                    $y,
                    $w,
                    $title,
                    c.$field == 1,
                    Set(|s, v| s.$field = v, 1 - c.$field),
                )
            };
        }
        macro_rules! bar {
            ($y:expr,$title:expr,$field:ident,$lo:expr,$hi:expr,$step:expr) => {
                d.slide($y, $title, c.$field, $lo, $hi, $step, |s, v| s.$field = v)
            };
        }
        macro_rules! choices {
            ($y:expr,$title:expr,$field:ident,$names:expr) => {{
                d.label(438, $y, 147, $title);
                d.choice((586, $y - 18, 475, 36), $names, c.$field, |i| {
                    Set(|s, v| s.$field = v, i)
                })
            }};
        }
        macro_rules! palette {
            ($y:expr,$field:ident) => {{
                d.label(438, $y, 140, "Палитра");
                for i in 0..7 {
                    let x = 586 + i * 68;
                    d.rect(
                        (x, $y - 20, 62, 40),
                        9,
                        if c.$field == i { ACC } else { BORDER },
                    );
                    d.rect((x + 2, $y - 18, 58, 36), 8, CARD);
                    for j in 0..3 {
                        d.im.ellipse(
                            (x + 16 + j * 15) as f32,
                            $y as f32,
                            6.,
                            6.,
                            art::COLORS[i as usize][j as usize],
                            1.,
                        )
                    }
                    d.bind((x, $y - 20, 62, 40), Set(|s, v| s.$field = v, i));
                }
            }};
        }
        macro_rules! mode {
            ($y:expr,$field:ident) => {{
                d.label(438, $y, 135, "Анимация");
                for (i, name) in [
                    "Нет",
                    "Свет",
                    "Волна",
                    "Дыхание",
                    "Мерцание",
                    "Чередование",
                    "Перелив",
                ]
                .iter()
                .enumerate()
                {
                    let i = i as i32;
                    let (x, y, w) = if i < 4 {
                        (586 + i * 119, $y - 18, 113)
                    } else {
                        (586 + (i - 4) * 159, $y + 24, 152)
                    };
                    d.btn(
                        (x, y, w, 36),
                        name,
                        c.$field == i,
                        Set(|s, v| s.$field = v, i),
                    );
                }
            }};
        }
        match self.tab {
            0 => {
                toggle!(821, 106, 235, "Случайная при запуске", shuffle);
                for i in 0..16 {
                    let k = (i + 12) % 16;
                    let x = 438 + i % 4 * 157;
                    let y = 134 + i / 4 * 116;
                    d.tile(
                        (x, y, 147, 108),
                        k == c.model,
                        NAMES[k as usize],
                        Set(
                            |c, v| {
                                c.model = v;
                                c.tree = 1;
                                c.shuffle = 0
                            },
                            k,
                        ),
                    );
                    let a = &self.thumbs[k as usize];
                    paste(&mut d.im, a, x + (147 - a.w) / 2, y + 4);
                }
                bar!(618, "Высота, пкс", height, 64, 1600, 16);
            }
            1 => {
                for (i, name) in ["Лампочки", "Хвойные ветки", "Световая бахрома", "Шарики"]
                    .into_iter()
                    .enumerate()
                {
                    let i = i as i32;
                    let x = 438 + i % 2 * 313;
                    let y = 135 + i / 2 * 113;
                    d.tile(
                        (x, y, 305, 104),
                        c.garland == i,
                        name,
                        Set(
                            |s, v| {
                                s.garland = v;
                                s.lights = 1
                            },
                            i,
                        ),
                    );
                    let q = Cfg {
                        garland: i,
                        bulb_size: 1,
                        pattern: c.pattern.max(1),
                        ..c.clone()
                    };
                    let a = art::garland(&q, 248, 0);
                    let mut b = a.base.clone();
                    a.paint(&mut b, &q, 0.7, false);
                    paste(&mut d.im, &b, x + 26, y + 3);
                }
                choices!(
                    392,
                    "Положение",
                    edges,
                    "Сверху|Верх и низ|Все 4 стороны|По бокам"
                );
                choices!(447, "Размер", bulb_size, "Мини|Обычный|Крупный");
                palette!(504, color);
                bar!(558, "Плотность, %", density, 25, 250, 5);
                d.btn(
                    (438, 592, 618, 41),
                    "Анимация, яркость и скорость гирлянды",
                    false,
                    Group(2),
                );
            }
            2 => {
                d.choice(
                    (438, 145, 623, 43),
                    "Огоньки на ёлке|Звезда|Гирлянда",
                    self.group,
                    Group,
                );
                macro_rules! glow{($mode:ident,$pal:ident,$brightness:ident,$speed:ident)=>{{
 mode!(243,$mode);palette!(359,$pal);
 choices!(428,"Яркость",$brightness,"25%|50%|75%|100%");
 choices!(490,"Скорость",$speed,"Медленно|Умеренно|Быстро");
 }}}
                match self.group {
                    0 => glow!(branches, branch_color, branch_level, branch_speed),
                    1 => glow!(star, star_color, star_level, star_speed),
                    _ => glow!(pattern, color, level, rate),
                }
                d.txt(
                    438,
                    564,
                    610,
                    "Для перелива выберите палитру с несколькими цветами.",
                    14,
                    MUTED,
                    false,
                    false,
                );
            }
            3 => {
                choices!(163, "Снежинки", kind, "Смесь|Кристаллы|Хлопья|Пушистые");
                choices!(219, "Размер", size, "Мелкий|Обычный|Крупный");
                choices!(275, "Падение", speed, "Медленно|Обычно|Быстро|Метель");
                choices!(331, "Порывы ветра", wind, "Штиль|Слабые|Умеренные|Сильные");
                bar!(396, "Количество", count, 5, 250, 5);
                bar!(449, "Непрозрачность", alpha, 30, 255, 5);
                bar!(502, "Отступ сверху, пкс", margin, 0, 1080, 10);
                choices!(556, "Иней по углам", frost, "Нет|Лёгкий|Густой");
                toggle!(438, 612, 310, "Сугробы у нижней границы", drift);
            }
            4 => {
                choices!(164, "За курсором", cursor, "Нет|Снежинки|Золото|Цветные");
                choices!(
                    224,
                    "Отсчёт",
                    countdown,
                    "Нет|Новый год|7 января|25 декабря"
                );
                choices!(
                    284,
                    "Где показать",
                    corner,
                    "Слева внизу|Справа внизу|Слева вверху|Справа вверху"
                );
                d.txt(438, 352, 580, "Рабочий стол", 19, FG, true, false);
                toggle!(438, 403, 300, "Ёлка под окнами", desktop);
                d.btn(
                    (762, 383, 294, 40),
                    "Вернуть ёлку в правый угол",
                    false,
                    Id(4),
                );
                d.label(438, 467, 615, "Обои Windows");
                for (i, n) in ["Установить «Сахалин»", "Выбрать файл…", "Вернуть прежние"]
                    .iter()
                    .enumerate()
                {
                    d.btn(
                        (438 + i as i32 * 208, 494, 202, 40),
                        n,
                        false,
                        Id(61 + i as u32),
                    );
                }
                d.txt(
                    438,
                    580,
                    606,
                    "Обои изменятся только после выбора одной из этих команд.",
                    14,
                    MUTED,
                    false,
                    false,
                );
            }
            _ => {
                d.label(438, 155, 170, "Монитор");
                d.btn(
                    (620, 137, 40, 36),
                    "−",
                    false,
                    Set(|s, v| s.monitor = v, (c.monitor - 1).max(0)),
                );
                d.txt(
                    670,
                    155,
                    140,
                    &format!("{} из {}", (c.monitor + 1).min(screens), screens),
                    15,
                    FG,
                    true,
                    true,
                );
                d.btn(
                    (820, 137, 40, 36),
                    "+",
                    false,
                    Set(|s, v| s.monitor = v, (c.monitor + 1).min(screens - 1)),
                );
                bar!(211, "FPS снега", fps, 5, 60, 1);
                bar!(261, "FPS подсветки", refresh, 2, 15, 1);
                toggle!(
                    438,
                    318,
                    618,
                    "Пауза в полноэкранных приложениях",
                    pause_full
                );
                toggle!(438, 364, 618, "Пауза во время заставки", pause_saver);
                toggle!(438, 410, 618, "Режим совместимости для снега", compat);
                d.toggle(438, 456, 618, "Запускать с Windows", auto, Id(6));
                d.btn(
                    (438, 494, 303, 40),
                    "Экономный режим для табло",
                    false,
                    Id(5),
                );
                d.btn((753, 494, 303, 40), "Поднять поверх окон", false, Id(9));
                d.txt(438, 563, 618, info, 14, MUTED, false, false);
                d.txt(
                    438,
                    603,
                    618,
                    "Ctrl+Alt+F10 открывает настройки. Esc закрывает окно.",
                    14,
                    MUTED,
                    false,
                    false,
                );
            }
        }
        d.rect((0, 650, W, 1), 0, BORDER);
        toggle!(24, 680, 238, "Закрепить ёлку", locked);
        d.btn(
            (282, 662, 130, 36),
            if paused {
                "Продолжить"
            } else {
                "Пауза"
            },
            paused,
            Id(1),
        );
        d.txt(
            438,
            680,
            420,
            "Изменения сохраняются автоматически",
            14,
            MUTED,
            false,
            false,
        );
        d.rect((910, 660, 146, 40), 10, ACC);
        d.txt(910, 680, 146, "Готово", 16, BG, true, true);
        d.bind((910, 660, 146, 40), Close);
        if let Some(Hit((x, y, w, h), _)) = self.selected.and_then(|i| d.hits.get(i)) {
            d.rect((*x, *y + *h - 2, *w, 2), 0, 0xffcf72);
        }
        self.scene.sync(c);
        self.animate(c, t, 0.);
    }
}
