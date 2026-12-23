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
    SampleBar,
    Side(i32),
    Group(i32),
    Slide(fn(&mut Cfg, i32), i32, i32, i32, i32),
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
        Self::sized(W, H)
    }
    fn sized(w: i32, h: i32) -> Self {
        let load =
            |b: &'static [u8]| Font::from_bytes(b, fontdue::FontSettings::default()).unwrap();
        Self {
            im: Img::new(w, h),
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
        let s = crate::locale::tr(s);
        #[cfg(test)]
        if !crate::locale::ru() {
            assert!(
                !s.chars().any(|x| ('А'..='я').contains(&x)) || s == "Русский",
                "missing translation: {s}"
            )
        }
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
        self.bind(
            (x, y - 15, width + 1, 30),
            Action::Slide(set, lo, hi, step, value),
        );
        self.btn(
            (946, y - 15, 28, 30),
            "−",
            false,
            Action::Set(set, (value - step).clamp(lo, hi)),
        );
        let display = if title == "Время поворота, с" {
            format!(
                "{}{}{}",
                value / 10,
                if crate::locale::ru() { "," } else { "." },
                value % 10
            )
        } else {
            value.to_string()
        };
        self.txt(974, y, 52, &display, 15, FG, true, true);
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
    tree_base: Option<(i32, Img)>,
    edges: Vec<Sprite>,
    weather: Weather,
    flakes: Vec<Img>,
    scaled: Vec<Img>,
    last: Option<Cfg>,
    bar: Option<bool>,
    timer: Option<Img>,
    timer_key: Option<(i32, i32, i32, Option<[i32; 3]>)>,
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
            tree_base: None,
            edges: vec![],
            weather: Weather::new(0, PW, PH),
            flakes: vec![],
            scaled: vec![],
            last: None,
            bar: None,
            timer: None,
            timer_key: None,
        }
    }
    fn sync(&mut self, c: &Cfg, bar: Option<bool>) {
        let old = self.last.as_ref();
        if old.map(Cfg::tree_key) != Some(c.tree_key()) {
            let h = (c.height * 2 / 3 + 86).clamp(96, 333);
            let (_, _, w, h) = Cfg {
                height: h,
                ..c.clone()
            }
            .geometry(PW, PH);
            self.tree = (c.tree == 1).then(|| {
                if !self
                    .tree_base
                    .as_ref()
                    .is_some_and(|(m, b)| (*m, b.w, b.h) == (c.model, w, h))
                {
                    self.tree_base = Some((c.model, art::tree_base(c, w, h)));
                }
                let art = art::decorate_tree(c, &self.tree_base.as_ref().unwrap().1);
                Sprite::new(art, (PW - w) / 2, PH - h - 38, true)
            });
        }
        if self.bar != bar || !old.is_some_and(|o| o.same_strands(c)) {
            self.bar = bar;
            let mut preview = c.clone();
            // Keep the full range of custom drops and waves visible on the small preview.
            preview.sag = preview.sag.min(24) + (preview.sag - 24).max(0) / 3;
            for v in [&mut preview.pendant, &mut preview.fringe, &mut preview.bead] {
                *v = (*v).min(36) + (*v - 36).max(0) / 4;
            }
            preview.span = (c.span / 2).max(64);
            let height = if let Some(visible) = bar {
                let dock = crate::taskbar::Bar {
                    edge: 3,
                    visible,
                    thickness: 32,
                };
                crate::taskbar::area(
                    [0, 0, PW, PH],
                    c.taskbar,
                    (c.reserve * 2 + 1) / 3,
                    Some(dock),
                )[3]
            } else {
                PH
            };
            self.edges = art::strands(&preview, PW, height)
                .into_iter()
                .map(|(a, x, y)| Sprite::new(a, x, y, false))
                .collect();
        }
        if old.map(|v| (v.snow_key(), v.count, v.snow)) != Some((c.snow_key(), c.count, c.snow)) {
            let n = if c.snow == 1 { (c.count / 2).max(4) } else { 0 };
            if n == 0 {
                self.flakes.clear()
            } else {
                self.flakes = crate::flakes::sprites(c)
            }
            if self.weather.drops.len() != n as usize {
                self.weather = Weather::new(n, PW, PH)
            }
            self.weather.reset_sprites(c);
            self.scaled.clear();
            if c.size_mode == 2 {
                self.scaled.extend(self.weather.drops.iter().map(|f| {
                    crate::flakes::sized(&self.flakes[f.sprite % self.flakes.len()], f.px)
                }));
            }
        }
        self.bg.p.copy_from_slice(&self.wall.p);
        if bar == Some(true) {
            rounded(&mut self.bg, (0, PH - 32, PW, 32), 0, 0x172a40);
            for (i, col) in [0x47aeff, 0xffce5d, 0x55dad2, 0xb294ff, 0xff927c]
                .iter()
                .enumerate()
            {
                let x = PW / 2 - 56 + i as i32 * 24;
                rounded(&mut self.bg, (x, PH - 23, 14, 14), 3, *col);
                rounded(&mut self.bg, (x + 4, PH - 20, 6, 6), 1, 0xd9f1ff);
            }
            for i in 0..3 {
                rounded(
                    &mut self.bg,
                    (PW - 50 + i * 6, PH - 13 - 3 * i, 3, 4 + 3 * i),
                    1,
                    0xc4d9ee,
                );
            }
        }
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
        self.refresh_clock(c);
        self.last = Some(c.clone())
    }
    fn refresh_clock(&mut self, c: &Cfg) -> bool {
        let key = (c.countdown != 0).then(|| {
            (
                c.countdown,
                c.clock_style,
                c.lang,
                crate::time_left(c.countdown),
            )
        });
        if key == self.timer_key {
            return false;
        }
        self.timer = key.map(|(_, _, _, time)| countdown_card(c, time));
        self.timer_key = key;
        true
    }
    fn frame(&mut self, d: &mut Img, c: &Cfg, t: f32, dt: f32) {
        let o = &mut self.frame;
        o.p.copy_from_slice(&self.bg.p);
        for a in &mut self.edges {
            a.draw(o, c, t)
        }
        self.weather.step(c, dt, PW, PH);
        if !self.scaled.is_empty() {
            for &(i, k) in &self.weather.changes {
                self.scaled[i] = crate::flakes::sized(
                    &self.flakes[k % self.flakes.len()],
                    self.weather.drops[i].px,
                );
            }
        }
        for (i, f) in self.weather.drops.iter().enumerate() {
            if f.y >= c.margin as f32 * 0.36 {
                paste(
                    o,
                    self.scaled
                        .get(i)
                        .unwrap_or_else(|| &self.flakes[f.sprite % self.flakes.len()]),
                    f.x as i32,
                    f.y as i32,
                )
            }
        }
        if let Some(a) = &mut self.tree {
            a.draw(o, c, t)
        }
        if let Some(card) = &self.timer {
            let x = if c.corner % 2 == 0 {
                12
            } else {
                PW - card.w - 12
            };
            let y = if c.corner < 2 { PH - card.h - 26 } else { 34 };
            paste(o, card, x, y)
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
    icons: Vec<Img>,
    scene: Scene,
    pub tab: i32,
    pub sample_bar: bool,
    pub side: i32,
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
            icons: Vec::new(),
            scene: Scene::new(),
            tab: 0,
            sample_bar: true,
            side: 0,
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
        if let Action::Slide(set, lo, hi, step, value) = a {
            if x.is_some() {
                self.dragging = Some(k);
            }
            let p = (x.unwrap_or(l + w / 2) - l).clamp(0, w - 1);
            if x.is_none() {
                return Action::Set(set, value);
            }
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
    pub fn adjust(&self, direction: i32) -> Option<Action> {
        let Hit(_, Action::Slide(set, lo, hi, step, value)) =
            *self.canvas.hits.get(self.selected?)?
        else {
            return None;
        };
        let v = match direction {
            -2 => lo,
            2 => hi,
            _ => (value + direction * step).clamp(lo, hi),
        };
        Some(Action::Set(set, v))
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
    pub fn refresh_clock(&mut self, c: &Cfg) -> bool {
        self.scene.refresh_clock(c)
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
            let on = self.tab == i as i32
                || matches!(self.tab, 6 | 9 | 10) && i == 3
                || self.tab == 12 && i == 2
                || matches!(self.tab, 7 | 8 | 11) && i == 1;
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
            "Формы снежинок",
            "Расположение",
            "Провод и подвесы",
            "Размер и падение",
            "Настройки ветра",
            "Лампы и панель",
            "Гирлянда на ёлке",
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
        macro_rules! lamp_slider {
            ($y:expr) => {
                match c.lamp_mode {
                    1 => bar!($y, "Ламп на сторону", lamp_count, 1, 500, 1),
                    2 => bar!($y, "Шаг ламп, пкс", lamp_step, 6, 160, 1),
                    _ => bar!($y, "Плотность, %", density, 25, 250, 5),
                }
            };
        }
        macro_rules! tree_colors {
            ($y:expr) => {{
                d.label(438, $y, 110, "Палитра");
                for i in 0..12 {
                    let x = 548 + i * 43;
                    let hit = (x, $y - 18, 36, 36);
                    d.rect(hit, 8, if c.branch_color == i { ACC } else { BORDER });
                    d.rect((x + 2, $y - 16, 32, 32), 6, CARD);
                    for j in 0..5 {
                        d.rect(
                            (x + 6 + j * 5, $y - 10, 5, 20),
                            1,
                            art::COLORS[i as usize][j as usize],
                        );
                    }
                    d.bind(hit, Set(|s, v| s.branch_color = v, i));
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
                for (i, name) in [
                    "Лампочки",
                    "Хвойные ветки",
                    "Световая бахрома",
                    "Шарики",
                    "Круглые огоньки",
                    "Звёздочки",
                ]
                .into_iter()
                .enumerate()
                {
                    let i = i as i32;
                    let x = 438 + i % 3 * 209;
                    let y = 135 + i / 3 * 113;
                    d.tile(
                        (x, y, 200, 104),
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
                        color: c.color,
                        pattern: c.pattern.max(1),
                        bulb_size: 1,
                        density: 115,
                        span: 165,
                        fringe: 46,
                        wire: c.wire,
                        wire_color: c.wire_color,
                        wire_alpha: c.wire_alpha,
                        wire_width: c.wire_width,
                        ..Cfg::default()
                    };
                    let a = art::garland(&q, 158, 0);
                    let mut b = a.base.clone();
                    a.paint(&mut b, &q, 0.7, false);
                    // Clip only this catalogue thumbnail. The live preview uses the full glow.
                    for j in 0..70 {
                        let yy = j + a.offset.1
                            - match i {
                                4 => 19,
                                5 => 10,
                                2 => 2,
                                _ => 7,
                            };
                        if yy < 0 || yy >= b.h {
                            continue;
                        }
                        for k in 0..182 {
                            let xx = k + a.offset.0 - 12;
                            if xx < 0 || xx >= b.w {
                                continue;
                            }
                            let pix = b.p[(yy * b.w + xx) as usize];
                            let alpha = pix >> 24;
                            if alpha != 0 {
                                let off = ((y + j + 5) * W + x + 9 + k) as usize;
                                let bg = d.im.p[off];
                                let f = |s: u32| {
                                    ((((bg >> s) & 255) * (255 - alpha) / 255 + ((pix >> s) & 255))
                                        .min(255))
                                        << s
                                };
                                d.im.p[off] = 0xff000000 | f(0) | f(8) | f(16);
                            }
                        }
                    }
                }
                d.label(438, 392, 147, "Положение");
                for (idx, (name, value)) in [
                    ("Сверху", 1),
                    ("Верх и низ", 3),
                    ("Все 4 стороны", 15),
                    ("По бокам", 12),
                ]
                .into_iter()
                .enumerate()
                {
                    d.btn(
                        (586 + idx as i32 * 119, 374, 114, 36),
                        name,
                        c.sides == value && c.lights == 1,
                        Set(Cfg::set_sides, value),
                    );
                }
                d.btn(
                    (767, 88, 289, 36),
                    "Лампы и панель задач   ›",
                    false,
                    Tab(11),
                );
                choices!(447, "Размер", bulb_size, "Мини|Обычный|Крупный|Свой");
                palette!(504, color);
                lamp_slider!(558);
                d.btn((438, 592, 200, 41), "Расположение", false, Tab(7));
                d.btn((647, 592, 200, 41), "Провод и подвесы", false, Tab(8));
                d.btn((856, 592, 200, 41), "Подсветка", false, Group(2));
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
                    0 => {
                        mode!(243, branches);
                        tree_colors!(359);
                        choices!(428, "Яркость", branch_level, "25%|50%|75%|100%");
                        choices!(490, "Скорость", branch_speed, "Медленно|Умеренно|Быстро");
                        d.btn(
                            (438, 593, 618, 39),
                            "Гирлянда на ёлке   ·   Форма, размер и расположение   ›",
                            false,
                            Tab(12),
                        );
                    }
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
                let picked = c.active_shapes();
                let desc = if picked.count_ones() == 1 {
                    crate::locale::tr(crate::flakes::NAMES[picked.trailing_zeros() as usize])
                        .to_owned()
                } else {
                    crate::locale::selected(picked.count_ones())
                };
                d.label(438, 163, 144, "Снежинки");
                d.btn(
                    (586, 143, 470, 40),
                    &format!("{}   ·   {desc}    ›", crate::locale::tr("Формы снежинок")),
                    true,
                    Tab(6),
                );
                d.label(438, 219, 144, "Размер");
                let px = crate::locale::tr("пкс");
                let size = match c.size_mode {
                    1 => format!("{} {px}", c.size_px),
                    2 => format!("{}–{} {px}", c.size_min, c.size_max),
                    _ => crate::locale::tr(["Мелкий", "Обычный", "Крупный"][c.size as usize])
                        .to_owned(),
                };
                d.btn(
                    (586, 199, 470, 40),
                    &format!("{}   ·   {size}   ›", crate::locale::tr("Размер и падение")),
                    false,
                    Tab(9),
                );
                choices!(275, "Падение", speed, "Медленно|Обычно|Быстро|Метель|Своя");
                d.label(438, 331, 144, "Ветер");
                let wind = crate::locale::tr(
                    ["Выкл.", "Постоянный", "По таймеру", "Случайный"][c.wind_mode as usize],
                );
                d.btn(
                    (586, 311, 470, 40),
                    &format!("{}   ·   {wind}   ›", crate::locale::tr("Настройки ветра")),
                    false,
                    Tab(10),
                );
                bar!(396, "Количество", count, 5, 250, 5);
                bar!(449, "Непрозрачность", alpha, 30, 255, 5);
                bar!(502, "Отступ сверху, пкс", margin, 0, 1080, 10);
                choices!(556, "Иней по углам", frost, "Нет|Лёгкий|Густой");
                toggle!(438, 612, 310, "Сугробы у нижней границы", drift);
            }
            9 => {
                d.btn((876, 88, 180, 36), "‹   Снег и ветер", false, Tab(3));
                choices!(158, "Размер", size_mode, "Пресеты|Точный|Случайный");
                match c.size_mode {
                    0 => {
                        choices!(216, "Пресеты", size, "Мелкий|Обычный|Крупный");
                    }
                    1 => bar!(216, "Диаметр, пкс", size_px, 4, 64, 1),
                    _ => {
                        d.slide(216, "Минимум, пкс", c.size_min, 4, 64, 1, Cfg::set_size_min);
                        d.slide(
                            267,
                            "Максимум, пкс",
                            c.size_max,
                            4,
                            64,
                            1,
                            Cfg::set_size_max,
                        );
                    }
                }
                d.txt(
                    438,
                    311,
                    618,
                    match c.size_mode {
                        0 => "Размер зависит от рисунка снежинки.",
                        1 => "У всех снежинок один размер, независимо от формы.",
                        _ => "Каждая снежинка сохраняет свой размер до конца падения.",
                    },
                    14,
                    MUTED,
                    false,
                    false,
                );
                d.rect((438, 343, 618, 1), 0, BORDER);
                choices!(385, "Падение", speed, "Медленно|Обычно|Быстро|Метель|Своя");
                d.slide(
                    443,
                    "Скорость, пкс/с",
                    c.fall_speed(),
                    5,
                    250,
                    1,
                    |s, v| {
                        s.speed = 4;
                        s.fall_px = v;
                    },
                );
                bar!(494, "Разброс скорости, %", fall_spread, 0, 90, 1);
                d.txt(
                    438,
                    544,
                    618,
                    "При нулевом разбросе все снежинки падают с одной скоростью.",
                    14,
                    MUTED,
                    false,
                    false,
                );
                d.btn((438, 588, 304, 42), "Формы снежинок", false, Tab(6));
                d.btn((752, 588, 304, 42), "Настройки ветра   ›", false, Tab(10));
            }
            10 => {
                d.btn((876, 88, 180, 36), "‹   Снег и ветер", false, Tab(3));
                choices!(
                    158,
                    "Ветер",
                    wind_mode,
                    "Выкл.|Постоянный|По таймеру|Случайный"
                );
                if c.wind_mode != 0 {
                    choices!(
                        211,
                        if c.wind_mode == 1 {
                            "Направление"
                        } else {
                            "Вначале"
                        },
                        wind_dir,
                        "Вправо|Влево"
                    );
                    bar!(262, "Сила, пкс/с", wind_px, 1, 250, 1);
                }
                if c.wind_mode == 2 {
                    bar!(316, "Интервал, с", wind_every, 1, 300, 1);
                } else if c.wind_mode == 3 {
                    d.slide(
                        316,
                        "Интервал от, с",
                        c.wind_min,
                        1,
                        300,
                        1,
                        Cfg::set_wind_min,
                    );
                    d.slide(
                        362,
                        "Интервал до, с",
                        c.wind_max,
                        1,
                        300,
                        1,
                        Cfg::set_wind_max,
                    );
                    bar!(408, "Разброс силы, %", gust_range, 0, 100, 1);
                }
                if c.wind_mode >= 2 {
                    bar!(454, "Время поворота, с", wind_turn, 0, 50, 1);
                    bar!(500, "Покачивание, пкс/с", sway, 0, 40, 1);
                }
                let note = match c.wind_mode {
                    0 => "Без ветра снежинки падают строго вниз.",
                    1 => "Ветер дует в одну сторону с постоянной скоростью.",
                    2 => {
                        "Направление меняется через равные интервалы. Нулевой поворот — мгновенно."
                    }
                    _ => "Ветер меняет направление через случайный интервал в заданных пределах.",
                };
                d.txt(438, 551, 618, note, 14, MUTED, false, false);
                d.label(438, 609, 145, "Быстрый выбор");
                d.choice(
                    (586, 591, 475, 36),
                    "Штиль|Слабые|Умеренные|Сильные",
                    -1,
                    |v| Set(Cfg::wind_preset, v),
                );
            }
            11 => {
                d.toggle(
                    695,
                    106,
                    165,
                    "Панель в примере",
                    self.sample_bar,
                    SampleBar,
                );
                d.btn((876, 88, 180, 36), "‹   Гирлянды", false, Tab(1));
                choices!(158, "Расстановка", lamp_mode, "Плотность|Количество|Шаг");
                lamp_slider!(212);
                d.txt(438,257,618,match c.lamp_mode{
                    1=>"Число огней задаётся для каждой стороны. На коротком проводе они могут перекрываться.",
                    2=>"Шаг вдоль провода между лампами или нитями бахромы.",
                    _=>"Число огней зависит от длины провода, стиля и размера ламп."
                },14,MUTED,false,false);
                choices!(313, "Размер", bulb_size, "Мини|Обычный|Крупный|Свой");
                let nominal = [9., 9., 5.4, 13., 8., 16.56][c.garland as usize];
                let px = if c.bulb_size == 3 {
                    c.lamp_px
                } else {
                    (nominal * [0.72f32, 1., 1.43][c.bulb_size as usize]).round() as i32
                };
                d.slide(363, "Диаметр, пкс", px, 3, 32, 1, |s, v| {
                    s.bulb_size = 3;
                    s.lamp_px = v;
                });
                d.btn(
                    (438, 413, 618, 42),
                    "Круглые огоньки   ·   6 пкс через каждые 16 пкс",
                    false,
                    Set(Cfg::beads, 0),
                );
                d.rect((438, 482, 618, 1), 0, BORDER);
                choices!(
                    529,
                    "Панель задач",
                    taskbar,
                    "Авто|Край экрана|Всегда над панелью"
                );
                if c.taskbar == 2 {
                    bar!(578, "Резерв, пкс", reserve, 0, 300, 1);
                }
                d.txt(438,619,618,match c.taskbar{
                    0=>"Если панель скрыта, гирлянда возвращается к краю экрана.",
                    1=>"Гирлянда остаётся у края экрана даже поверх панели задач.",
                    _=>"Резерв сохраняется при скрытой панели. 0 — определить её размер автоматически."
                },14,MUTED,false,false);
            }
            12 => {
                d.btn((876, 88, 180, 36), "‹   Подсветка", false, Group(0));
                d.choice(
                    (438, 139, 623, 37),
                    "Блики|Шары|Искры|Звёзды|Снежинки|Капли",
                    c.tree_form,
                    |v| {
                        Set(
                            |s, v| {
                                s.tree_form = v;
                                if v != 0 && s.tree_px == 0 {
                                    s.tree_px = 9;
                                }
                            },
                            v,
                        )
                    },
                );
                d.choice(
                    (438, 190, 623, 37),
                    "Исходный|Дуги|Спираль|Зигзаг|Россыпь|Контур",
                    c.tree_path,
                    |v| Set(|s, v| s.tree_path = v, v),
                );
                bar!(267, "Диаметр, пкс", tree_px, 0, 24, 1);
                if c.tree_path == 0 {
                    d.txt(
                        438,
                        323,
                        618,
                        "Выберите рисунок, чтобы менять число огней и их положение.",
                        14,
                        MUTED,
                        false,
                        false,
                    );
                } else {
                    bar!(315, "Количество ламп", tree_count, 1, 200, 1);
                    if c.tree_path <= 3 {
                        bar!(363, "Ряды / витки", tree_rows, 1, 12, 1);
                    }
                    bar!(411, "Ширина, %", tree_width, 20, 100, 1);
                    bar!(459, "Сдвиг по высоте, %", tree_shift, -10, 10, 1);
                }
                tree_colors!(513);
                d.btn(
                    (438, 558, 299, 37),
                    "Радужный перелив",
                    c.branch_color == 7 && c.branches == 6,
                    Set(
                        |s, _| {
                            s.branches = 6;
                            s.branch_color = 7;
                            s.tree = 1;
                        },
                        0,
                    ),
                );
                d.btn(
                    (746, 558, 310, 37),
                    "Яркость и анимация   ›",
                    false,
                    Group(0),
                );
                d.txt(
                    438,
                    620,
                    618,
                    "Диаметр 0 — по высоте ёлки. Свет звезды настраивается отдельно.",
                    14,
                    MUTED,
                    false,
                    false,
                );
            }
            7 => {
                d.btn((677, 88, 190, 36), "Панель задач   ›", false, Tab(11));
                d.btn((878, 88, 178, 36), "‹   Гирлянды", false, Tab(1));
                d.txt(
                    438,
                    152,
                    616,
                    "Включите нужные стороны. Каждую можно настроить отдельно.",
                    14,
                    MUTED,
                    false,
                    false,
                );
                let side_names = ["Сверху", "Снизу", "Слева", "Справа"];
                for (i, name) in side_names.iter().enumerate() {
                    let i = i as i32;
                    d.toggle(
                        438 + 157 * i,
                        195,
                        141,
                        name,
                        c.lights != 0 && c.sides & (1 << i) != 0,
                        Set(Cfg::toggle_side, i),
                    );
                }
                d.rect((438, 226, 618, 1), 0, BORDER);
                d.label(438, 255, 155, "Настроить");
                d.choice((568, 236, 493, 38), "Верх|Низ|Лево|Право", self.side, Side);
                macro_rules! position {
                    ($inset:ident,$len:ident,$pos:ident) => {
                        bar!(312, "Отступ от края, %", $inset, 0, 100, 1);
                        bar!(371, "Длина полосы, %", $len, 1, 100, 1);
                        bar!(430, "Сдвиг вдоль края, %", $pos, 0, 100, 1);
                    };
                }
                match self.side {
                    0 => {
                        position!(top_inset, top_len, top_pos);
                    }
                    1 => {
                        position!(bottom_inset, bottom_len, bottom_pos);
                    }
                    2 => {
                        position!(left_inset, left_len, left_pos);
                    }
                    _ => {
                        position!(right_inset, right_len, right_pos);
                    }
                }
                let enabled = c.lights != 0 && c.sides & (1 << self.side) != 0;
                let info = if !enabled {
                    "Эта сторона выключена. Включите её переключателем выше."
                } else if c.side_settings(self.side).1 == 100 {
                    "Уменьшите длину полосы, чтобы сдвинуть её вдоль края."
                } else if self.side < 2 {
                    "Сдвиг от левого края к правому. 50% — по центру."
                } else {
                    "Сдвиг от верхнего края к нижнему. 50% — по центру."
                };
                d.txt(
                    438,
                    479,
                    618,
                    info,
                    14,
                    if enabled { MUTED } else { 0xfbd488 },
                    false,
                    false,
                );
                for (i, (name, value)) in [
                    ("Сверху", 1),
                    ("Верх и низ", 3),
                    ("По бокам", 12),
                    ("Весь экран", 15),
                ]
                .into_iter()
                .enumerate()
                {
                    d.btn(
                        (438 + i as i32 * 157, 515, 147, 41),
                        name,
                        c.sides == value && c.lights != 0,
                        Set(Cfg::set_sides, value),
                    )
                }
                d.btn(
                    (438, 589, 304, 41),
                    "Сбросить отступы и длину",
                    false,
                    Set(Cfg::reset_position, 0),
                );
                d.btn((752, 589, 304, 41), "Провод и подвесы   ›", false, Tab(8));
            }
            8 => {
                d.btn((878, 88, 178, 36), "‹   Гирлянды", false, Tab(1));
                choices!(158, "Вид провода", wire, "Нет|Гладкий|Пунктир|Витой");
                d.label(438, 208, 143, "Цвет провода");
                for (i, &col) in art::WIRES.iter().enumerate() {
                    let x = 586 + i as i32 * 59;
                    let on = c.wire_color == i as i32;
                    d.rect((x, 190, 53, 36), 9, if on { ACC } else { BORDER });
                    d.rect((x + 2, 192, 49, 32), 8, CARD);
                    d.rect((x + 8, 201, 37, 14), 7, col);
                    d.bind((x, 190, 53, 36), Set(|s, v| s.wire_color = v, i as i32));
                }
                bar!(257, "Толщина, пкс", wire_width, 1, 6, 1);
                bar!(304, "Непрозрачность, %", wire_alpha, 5, 100, 5);
                bar!(351, "Провисание, пкс", sag, 0, 150, 1);
                bar!(398, "Шаг дуг, пкс", span, 80, 1600, 10);
                d.rect((438, 429, 618, 1), 0, BORDER);
                match c.garland {
                    2 => bar!(462, "Длина бахромы, пкс", fringe, 4, 240, 1),
                    4 => bar!(462, "Длина подвеса, пкс", bead, 0, 240, 1),
                    _ => bar!(462, "Длина подвеса, пкс", pendant, 0, 240, 1),
                }
                choices!(514, "Подвесы", lengths, "Обычные|Через один|Разные");
                d.txt(
                    438,
                    558,
                    618,
                    "Провисание изгибает провод. Подвесы задают расстояние от него до огней.",
                    13,
                    MUTED,
                    false,
                    false,
                );
                d.btn(
                    (438, 591, 304, 40),
                    "Сбросить провод и подвесы",
                    false,
                    Set(|s, _| s.copy_wire(&Cfg::default()), 0),
                );
                d.btn((752, 591, 304, 40), "Расположение   ›", false, Tab(7));
            }
            6 => {
                use crate::flakes::{self, ALL, CRYSTALS, SOFT};
                if self.icons.is_empty() {
                    self.icons = (0..flakes::NAMES.len())
                        .map(|id| flakes::render(id, if id >= 12 { 19 } else { 24 }, 0., 255))
                        .collect();
                }
                let mask = c.active_shapes();
                d.btn((876, 88, 180, 36), "‹   Снег и ветер", false, Tab(3));
                d.btn(
                    (438, 136, 170, 36),
                    "Одна форма",
                    c.solo != 0,
                    Set(|s, v| s.solo = v, mask.trailing_zeros() as i32 + 1),
                );
                d.btn(
                    (616, 136, 177, 36),
                    "Свой набор",
                    c.solo == 0,
                    Set(|s, _| s.solo = 0, 0),
                );
                if c.solo == 0 {
                    d.txt(
                        798,
                        154,
                        258,
                        &crate::locale::selected(mask.count_ones()),
                        14,
                        ACC,
                        true,
                        true,
                    );
                } else {
                    d.btn(
                        (801, 136, 255, 36),
                        "Начать набор с этой формы",
                        false,
                        Set(Cfg::set_mix, mask),
                    );
                }
                for (i, name) in flakes::NAMES.iter().enumerate() {
                    let x = 438 + (i % 4) as i32 * 157;
                    let y = 184 + (i / 4) as i32 * 100;
                    d.tile(
                        (x, y, 147, 93),
                        mask & (1 << i) != 0,
                        name,
                        Set(Cfg::choose, i as i32),
                    );
                    let img = &self.icons[i];
                    paste(&mut d.im, img, x + (147 - img.w) / 2, y + 33 - img.h / 2);
                }
                for (i, (name, pattern)) in [
                    ("Все формы", ALL),
                    ("Кристаллы", CRYSTALS),
                    ("Мягкий снег", SOFT),
                ]
                .into_iter()
                .enumerate()
                {
                    d.btn(
                        (438 + i as i32 * 209, 591, 200, 39),
                        name,
                        c.solo == 0 && mask == pattern,
                        Set(Cfg::set_mix, pattern),
                    );
                }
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
                d.label(438, 339, 145, "Стиль счётчика");
                for (i, name) in [
                    "Полярный",
                    "Янтарь",
                    "Лиловый",
                    "Компактный",
                    "Лёд",
                    "Рубин",
                    "Хвоя",
                    "Перекидной",
                ]
                .iter()
                .enumerate()
                {
                    let k = i as i32;
                    d.btn(
                        (586 + k % 4 * 119, 319 + k / 4 * 44, 113, 36),
                        name,
                        c.clock_style == k,
                        Set(|c, v| c.clock_style = v, k),
                    );
                }
                toggle!(438, 439, 300, "Ёлка под окнами", desktop);
                d.btn(
                    (762, 419, 294, 40),
                    "Вернуть ёлку в правый угол",
                    false,
                    Id(4),
                );
                d.label(438, 493, 615, "Обои Windows");
                for (i, n) in ["Установить «Сахалин»", "Выбрать файл…", "Вернуть прежние"]
                    .iter()
                    .enumerate()
                {
                    d.btn(
                        (438 + i as i32 * 208, 518, 202, 40),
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
                d.choice(
                    (866, 137, 195, 36),
                    "Авто|Русский|EN",
                    c.lang,
                    |v| Set(|s, v| s.lang = v, v),
                );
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
                    &format!("{} / {}", (c.monitor + 1).min(screens), screens),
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
        self.scene
            .sync(c, (self.tab == 11).then_some(self.sample_bar));
        self.animate(c, t, 0.);
    }
}

// Render once a minute, with the same dimensions for the holiday greeting.
pub fn countdown_card(c: &Cfg, time: Option<[i32; 3]>) -> Img {
    let compact = c.clock_style == 3;
    let (w, h) = if compact { (292, 50) } else { (334, 140) };
    let mut d = Canvas::sized(w, h);
    let (sky, base, tint, accent, fg) = match c.clock_style {
        1 => (0x622824, 0x240e18, 0xf47938, 0xffce77, 0xfff7de),
        2 => (0x452475, 0x160e37, 0xe861cf, 0xf6bbff, 0xfff4ff),
        4 => (0xf6fbff, 0x98cae9, 0x5794d2, 0x1d598b, 0x0d335a),
        5 => (0x8c1038, 0x380c1c, 0xe33251, 0xffcf89, 0xfff9e9),
        6 => (0x134639, 0x061f27, 0x2cac79, 0xffd484, 0xffffed),
        7 => (0x20254b, 0x070b17, 0x3d50b7, 0xb9d9ff, 0xf3f6ff),
        _ => (0x0e3857, 0x06122b, 0x1bd7ba, 0x89fff1, 0xf5ffff),
    };
    let ice = c.clock_style == 4;
    let flip = c.clock_style == 7;
    let forest = matches!(c.clock_style, 0 | 2 | 4 | 6);
    let opaque = |a, b, u: f32| art::mix(a, b, (u.clamp(0., 1.) * 255.) as u32) | 0xff000000;
    let radius = if compact { 23 } else { 19 };
    d.rect((1, 1, w - 2, h - 2), radius, accent);
    d.rect((2, 2, w - 4, h - 4), radius - 1, base);
    let cut = d.im.p.clone();
    let mut rng = art::Rng(4895);
    for x in 0..w {
        let u = x as f32 / w as f32;
        let side = (2. * u - 1.).abs();
        let ribbon = 24. + (u * 10.).sin() * 9. + (u * 21.).cos() * 4.;
        let peak = 50. - side * 17. + (u * 33.).cos() * 3. + (u * 77.).sin() * 1.4;
        for y in 0..h {
            let j = (x + y * w) as usize;
            let mut col = opaque(sky, base, (y as f32 / h as f32).sqrt());
            if forest && !compact {
                let curtain = (1. - (y as f32 - ribbon).abs() / 22.).max(0.).powi(2);
                col = opaque(col, tint, curtain * side * (0.55 + 0.25 * (u * 130.).cos()));
                if y as f32 > peak {
                    col = opaque(col, base, 0.62);
                }
            } else {
                col = opaque(col, tint, 0.4 * side.powi(2) * (1. - y as f32 / h as f32));
            }
            d.im.p[j] = col;
        }
    }
    for _ in 0..if compact { 13 } else { 73 } {
        let x = (rng.rand() * w as f32) as i32;
        let y = (rng.rand() * h as f32) as i32;
        if (x - w / 2).abs() > 94 || y > 43 {
            d.im.dot(x, y, 0xffffff, 0.3 + rng.rand() * 0.65);
            if !forest && !flip && !compact && rng.rand() < 0.45 {
                d.im.halo(x, y, (rng.rand() * 9.) as i32 + 2, accent, 0.3);
            }
        }
    }
    if forest {
        d.im.halo(50, 21, 20, 0xfff4cc, 0.34);
        d.im.ellipse(50., 21., 7., 7., 0xfff5cf, 1.);
        for side in [0, 1] {
            for i in 0..9 {
                let x = if side == 0 {
                    i * 11 - 3
                } else {
                    w - i * 11 + 3
                };
                let top = 12 + i * 4 + (rng.rand() * 12.) as i32;
                for y in top..59 {
                    let k = y - top;
                    let r = ((k as f32 * 0.22) + (k % 6) as f32 * 0.62) as i32;
                    for j in -r..=r {
                        d.im.dot(x + j, y, if ice { 0x3874a4 } else { 0x041329 }, 0.83);
                    }
                    if k % 6 == 5 {
                        d.im.dot(x - r, y, 0xffffff, 0.66);
                        if c.clock_style == 6 {
                            d.im.ellipse((x + r / 2) as f32, y as f32, 1.3, 1.3, accent, 1.);
                        }
                    }
                }
            }
        }
    } else if !compact && !flip {
        for x in [28, 49, w - 49, w - 28] {
            let y = if x == 28 || x == w - 28 { 28 } else { 17 };
            d.im.line(x as f32, 0., x as f32, y as f32, accent, 0.8);
            d.im.halo(x, y, 17, accent, 0.44);
            d.im.ellipse(x as f32, y as f32, 6., 6., accent, 1.);
            d.im.ellipse((x - 2) as f32, (y - 2) as f32, 2., 2., 0xffffff, 1.);
        }
    }
    let title = if c.countdown == 1 {
        "До Нового года"
    } else {
        "До Рождества"
    };
    let wish = if c.countdown == 1 {
        "С Новым годом!"
    } else {
        "С Рождеством!"
    };
    let spark = |im: &mut Img, x: i32, y: i32| {
        im.halo(x, y, 14, accent, 0.35);
        for i in -6i32..=6 {
            let a = 1. - (i.abs() as f32 / 7.).powi(2);
            im.dot(x + i, y, accent, a);
            im.dot(x, y + i, accent, a)
        }
        im.ellipse(x as f32, y as f32, 1.5, 1.5, 0xffffff, 1.);
    };
    for x in [
        if compact { 23 } else { 72 },
        if compact { w - 23 } else { w - 72 },
    ] {
        spark(&mut d.im, x, 25)
    }
    if let Some([days, hours, mins]) = time {
        if compact {
            d.txt(36, 25, 117, title, 13, fg, true, true);
            let mark = if crate::locale::ru() { "д" } else { "d" };
            d.txt(
                152,
                25,
                110,
                &format!("{days}{mark} {hours:02}:{mins:02}"),
                16,
                accent,
                true,
                true,
            );
        } else {
            d.txt(84, 25, 166, title, 18, fg, true, true);
            for (i, num) in [days, hours, mins].into_iter().enumerate() {
                let x = 14 + i as i32 * 105;
                let edge = opaque(base, accent, 0.40);
                let pane = opaque(
                    base,
                    if ice { 0xffffff } else { sky },
                    if ice { 0.83 } else { 0.44 },
                );
                if flip {
                    for y in [49, 79] {
                        d.rect((x, y, 96, 29), 5, if y == 49 { 0x343b59 } else { 0x232a45 });
                    }
                } else {
                    d.rect((x, 49, 96, 78), 12, edge);
                    d.rect((x + 1, 50, 94, 76), 11, pane);
                    d.rect((x + 21, 50, 54, 1), 0, opaque(pane, accent, 0.64));
                }
                d.txt(x + 3, 78, 90, &format!("{num:02}"), 37, fg, true, true);
                d.txt(
                    x,
                    if flip { 120 } else { 111 },
                    96,
                    crate::locale::unit(i, num),
                    11,
                    accent,
                    true,
                    true,
                );
                if flip {
                    d.im.line(x as f32, 78., (x + 95) as f32, 78., base, 0.62);
                }
            }
        }
    } else {
        if !compact {
            let flake = crate::flakes::render(2, 16, 0., 245);
            paste(&mut d.im, &flake, (w - flake.w) / 2, 4);
            for x in [w / 2 - 60, w / 2, w / 2 + 60] {
                spark(&mut d.im, x, 110);
            }
        }
        d.txt(
            30,
            if compact { 25 } else { 75 },
            w - 60,
            wish,
            if compact { 18 } else { 24 },
            fg,
            true,
            true,
        );
    }
    for (v, mask) in d.im.p.iter_mut().zip(cut) {
        if mask == 0 {
            *v = 0;
        } else if mask == 0xff000000 | accent {
            *v = opaque(base, accent, 0.6);
        }
    }
    d.im
}
