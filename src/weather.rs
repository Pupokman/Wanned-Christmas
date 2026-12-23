use crate::{art::Rng, config::Cfg};
pub struct Flake {
    pub x: f32,
    pub y: f32,
    fall: f32,
    theta: f32,
}
pub struct Weather {
    pub drops: Vec<Flake>,
    rng: Rng,
    gust: f32,
    target: f32,
    wait: f32,
    sign: f32,
}
impl Weather {
    pub fn new(n: i32, w: i32, h: i32) -> Self {
        let mut rng = Rng(577331);
        let drops = (0..n)
            .map(|_| Flake {
                x: rng.rand() * w as f32,
                y: rng.rand() * h as f32,
                fall: 0.48 + rng.rand() * 0.88,
                theta: rng.rand() * 6.28,
            })
            .collect();
        Self {
            drops,
            rng,
            gust: 0.,
            target: 0.,
            wait: 0.,
            sign: -1.,
        }
    }
    pub fn step(&mut self, c: &Cfg, dt: f32, w: i32, h: i32) {
        if c.wind == 0 {
            self.wait = 0.;
            self.target = 0.;
            self.gust = 0.;
        } else {
            self.wait -= dt;
        }
        if self.wait <= 0. && c.wind != 0 {
            self.sign = -self.sign;
            self.target =
                self.sign * [0., 20., 52., 105.][c.wind as usize] * (0.42 + self.rng.rand() * 0.76);
            self.wait = [12., 10., 6., 3.][c.wind as usize] + self.rng.rand() * 4.
        }
        self.gust += (self.target - self.gust) * (dt * 0.69).min(1.);
        let v = [18., 37., 65., 110.][c.speed as usize];

        for f in &mut self.drops {
            f.theta += dt * f.fall;
            f.x += dt * (self.gust * (0.4 + f.fall * 0.6) + f.theta.sin() * 6.);
            f.y += v * f.fall * dt;
            if f.y > h as f32 + 24. {
                f.y = -24.;
                f.x = self.rng.rand() * w as f32
            }
            if f.x < -24. {
                f.x += w as f32 + 48.
            } else if f.x > w as f32 + 24. {
                f.x -= w as f32 + 48.
            }
        }
    }
}
