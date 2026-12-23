use crate::{art::Rng, config::Cfg};
pub struct Flake {
    pub sprite: usize,
    pub x: f32,
    pub y: f32,
    // Zero uses the original texture size.
    pub px: i32,
    sample: f32,
    fall: f32,
    theta: f32,
}

#[derive(Default)]
struct Wind {
    key: Option<[i32; 7]>,
    elapsed: f64,
    period: f64,
    from: f32,
    target: f32,
    sign: f32,
}
impl Wind {
    fn next(&mut self, c: &Cfg, rng: &mut Rng) {
        let mut speed = c.wind_px as f32;
        self.period = if c.wind_mode == 3 {
            speed *= 1. - rng.rand() * c.gust_range as f32 * 0.01;
            c.wind_min as f64 + rng.rand() as f64 * (c.wind_max - c.wind_min) as f64
        } else {
            c.wind_every as f64
        };
        self.target = self.sign * speed;
    }
    fn advance(&mut self, c: &Cfg, dt: f32, rng: &mut Rng) -> f32 {
        let key = [
            c.wind_mode,
            c.wind_dir,
            c.wind_px,
            c.wind_every,
            c.wind_min,
            c.wind_max,
            c.gust_range,
        ];
        if self.key != Some(key) {
            self.key = Some(key);
            self.elapsed = 0.;
            self.sign = if c.wind_dir == 0 { 1. } else { -1. };
            self.next(c, rng);
            self.from = self.target;
        }
        match c.wind_mode {
            0 => return 0.,
            1 => return self.target,
            _ => {}
        }
        self.elapsed += dt as f64;
        // Keep sub-frame overshoot. The preset period does not drift with frame rate.
        while self.elapsed + 1e-7 >= self.period {
            self.elapsed = (self.elapsed - self.period).max(0.);
            self.sign = -self.sign;
            self.from = self.target;
            self.next(c, rng);
        }
        // Finish each turn well before the next one, even at a one-second interval.
        let turn = (c.wind_turn as f64 * 0.1).min(self.period * 0.5);
        if self.elapsed >= turn {
            return self.target;
        }
        let u = (self.elapsed / turn) as f32;
        self.from + (self.target - self.from) * u * u * (3. - 2. * u)
    }
}
pub struct Weather {
    pub drops: Vec<Flake>,
    pub changes: Vec<(usize, usize)>,
    next_sprite: usize,
    rng: Rng,
    wind_rng: Rng,
    wind: Wind,
    range: (i32, i32),
}
fn diameter((lo, hi): (i32, i32), sample: f32) -> i32 {
    lo + ((hi - lo + 1) as f32 * sample) as i32
}
impl Weather {
    pub fn new(n: i32, w: i32, h: i32) -> Self {
        #[cfg(test)]
        let seed = 577331;
        #[cfg(not(test))]
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .subsec_nanos();
        let mut rng = Rng(seed);
        let drops = (0..n)
            .map(|i| Flake {
                sprite: i as usize,
                x: rng.rand() * w as f32,
                y: rng.rand() * h as f32,
                sample: rng.rand(),
                px: 0,
                fall: rng.rand() * 2. - 1.,
                theta: rng.rand() * std::f32::consts::TAU,
            })
            .collect();
        Self {
            drops,
            changes: Vec::with_capacity(n as usize),
            next_sprite: n as usize,
            rng,
            wind_rng: Rng(seed ^ 0xa13f323f),
            wind: Wind::default(),
            range: (0, 0),
        }
    }
    pub fn reset_sprites(&mut self, c: &Cfg) {
        self.changes.clear();
        self.next_sprite = self.drops.len();
        self.range = c.size_range();
        for (i, f) in self.drops.iter_mut().enumerate() {
            f.sprite = i;
            f.px = diameter(self.range, f.sample);
        }
    }
    pub fn step(&mut self, c: &Cfg, dt: f32, w: i32, h: i32) {
        let wind = self.wind.advance(c, dt, &mut self.wind_rng);
        let dt = dt.min(0.25);
        let v = c.fall_speed() as f32;
        let spread = c.fall_spread as f32 * 0.01;
        let sway = if c.wind_mode >= 2 { c.sway as f32 } else { 0. };
        self.changes.clear();
        let designs = c.active_shapes().count_ones() as usize;
        let sparse = self.drops.len() < designs;
        let range = c.size_range();
        let resized = self.range != range;
        self.range = range;
        for (i, f) in self.drops.iter_mut().enumerate() {
            let fall = 1. + spread * f.fall;
            f.x += dt * wind;
            if sway != 0. {
                f.theta += dt * fall;
                f.x += dt * sway * f.theta.sin();
            }
            f.y += v * fall * dt;
            let mut changed = resized;
            if f.y > h as f32 {
                if sparse {
                    f.sprite = self.next_sprite % designs;
                    self.next_sprite = (f.sprite + 1) % designs;
                    changed = true;
                }
                f.sample = self.rng.rand();
                changed |= range.0 != range.1;
                f.x = self.rng.rand() * w as f32;
                f.y = -(if range.1 == 0 {
                    50
                } else {
                    diameter(range, f.sample)
                }) as f32;
            }
            if changed {
                f.px = diameter(range, f.sample);
                self.changes.push((i, f.sprite));
            }
            let pad = if f.px == 0 { 50. } else { f.px as f32 };
            if f.x < -pad || f.x >= w as f32 {
                f.x = (f.x + pad).rem_euclid(w as f32 + pad) - pad;
            }
        }
    }
}
