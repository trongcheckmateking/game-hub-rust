//! Wind-up tanks in an original same-screen arcade arena.
use crate::core::{game::*, input::PlayerFrame};
use macroquad::prelude::*;
const START: [Vec2; 4] = [
    Vec2::new(105., 110.),
    Vec2::new(855., 430.),
    Vec2::new(855., 110.),
    Vec2::new(105., 430.),
];
const COVER: [(f32, f32, f32, f32); 8] = [
    (220., 70., 36., 120.),
    (704., 350., 36., 120.),
    (220., 350., 36., 120.),
    (704., 70., 36., 120.),
    (350., 225., 95., 26.),
    (515., 289., 95., 26.),
    (455., 97., 50., 43.),
    (455., 400., 50., 43.),
];
#[derive(Clone, Copy, Default)]
struct Car {
    pos: Vec2,
    prev: Vec2,
    aim: Vec2,
    shield: f32,
    cool: f32,
}
#[derive(Clone, Copy)]
struct Ball {
    p: Vec2,
    old: Vec2,
    v: Vec2,
    owner: usize,
}
#[derive(Clone, Copy)]
struct Flash {
    p: Vec2,
    age: f32,
    tint: Color,
}
#[derive(Default)]
pub struct Tanks {
    round: Round,
    cars: Vec<Car>,
    inputs: [PlayerFrame; 4],
    balls: Vec<Ball>,
    flashes: Vec<Flash>,
    time: f32,
}
fn blocked(p: Vec2, r: f32) -> bool {
    p.x < 24. + r
        || p.x > 936. - r
        || p.y < 24. + r
        || p.y > 516. - r
        || COVER.iter().any(|&(x, y, w, h)| {
            p.distance_squared(p.clamp(vec2(x, y), vec2(x + w, y + h))) <= r * r
        })
}
impl Tanks {
    fn reset_car(&mut self, i: usize) {
        let origin = START
            .iter()
            .copied()
            .max_by_key(|s| {
                let min = self
                    .cars
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, c)| c.pos.distance_squared(*s) as u32)
                    .min()
                    .unwrap_or(0);
                (min, *s == START[i])
            })
            .unwrap();
        self.cars[i] = Self::car(origin);
    }
    fn car(p: Vec2) -> Car {
        Car {
            pos: p,
            prev: p,
            aim: (vec2(480., 270.) - p).normalize(),
            shield: 1.,
            cool: 0.25,
        }
    }
    fn paint(&self, alpha: f32) {
        let c = Color::from_hex;
        draw_rectangle(0., 0., 960., 540., c(0x15383b));
        draw_rectangle(22., 22., 916., 496., c(0x204a49));
        for i in 1..23 {
            draw_line(
                i as f32 * 40. + 22.,
                24.,
                i as f32 * 40. + 22.,
                516.,
                1.,
                c(0x285451),
            );
        }
        for i in 1..13 {
            draw_line(
                24.,
                i as f32 * 40. + 22.,
                936.,
                i as f32 * 40. + 22.,
                1.,
                c(0x285451),
            );
        }
        for (x, y, w, h) in COVER {
            draw_rectangle(x + 3., y + 5., w, h, c(0x163534));
            draw_rectangle(x, y, w, h, c(0x538278));
            draw_rectangle(x + 3., y + 3., w - 6., 4., c(0x78a89a));
        }
        for (i, v) in self.cars.iter().enumerate() {
            let p = v.prev.lerp(v.pos, alpha);
            let normal = vec2(-v.aim.y, v.aim.x);
            for sign in [-1., 1.] {
                let side = p + normal * sign * 11.;
                let a = side - v.aim * 13.;
                let b = side + v.aim * 13.;
                draw_line(a.x, a.y, b.x, b.y, 9., c(0x162f35));
                for q in [a, b] {
                    draw_circle(q.x, q.y, 4.5, c(0x162f35));
                }
            }
            draw_circle(p.x, p.y, 14., super::color(i));
            let tip = p + v.aim * 23.;
            draw_line(p.x, p.y, tip.x, tip.y, 9., super::color(i));
            draw_circle(tip.x, tip.y, 4.5, super::color(i));
            draw_circle(p.x, p.y, 8., c(0x436b62));
            if v.shield > 0. {
                draw_circle_lines(
                    p.x,
                    p.y,
                    23.,
                    2.,
                    Color::new(0.86, 1., 0.85, v.shield.min(0.85)),
                );
            }
            super::caption(["1", "2", "3", "4"][i], p.x - 4., p.y + 5., 16., WHITE);
        }
        for b in &self.balls {
            let p = b.old.lerp(b.p, alpha);
            let tail = p - b.v * 0.018;
            draw_line(tail.x, tail.y, p.x, p.y, 5., super::color(b.owner));
            draw_circle(p.x, p.y, 5., c(0xffe8a8));
        }
        for fx in &self.flashes {
            let mut tint = fx.tint;
            tint.a = (1. - fx.age / 0.25).max(0.);
            draw_circle_lines(fx.p.x, fx.p.y, 6. + fx.age * 82., 3., tint);
        }
        super::caption(
            &format!("{} s", (90. - self.time).ceil().max(0.)),
            450.,
            19.,
            20.,
            WHITE,
        );
    }
}
impl MiniGame for Tanks {
    fn init(&mut self, n: usize, _: Config) {
        *self = Self {
            round: Round::new(n),
            cars: START[..n].iter().map(|&s| Self::car(s)).collect(),
            balls: Vec::with_capacity(44),
            flashes: Vec::with_capacity(20),
            ..Default::default()
        };
    }
    fn round(&self) -> &Round {
        &self.round
    }
    fn round_mut(&mut self) -> &mut Round {
        &mut self.round
    }
    fn handle_input(&mut self, f: &[PlayerFrame]) {
        self.inputs[..f.len()].copy_from_slice(f);
    }
    fn update(&mut self, dt: f32) {
        if !self.round.running() {
            return;
        }
        self.time += dt;
        for fx in &mut self.flashes {
            fx.age += dt;
        }
        self.flashes.retain(|f| f.age < 0.25);
        for i in 0..self.cars.len() {
            let f = self.inputs[i];
            let mut v = self.cars[i];
            v.prev = v.pos;
            v.cool = (v.cool - dt).max(0.);
            v.shield = (v.shield - dt).max(0.);
            let dir = vec2(
                (f.held[3] as i8 - f.held[2] as i8) as f32,
                (f.held[1] as i8 - f.held[0] as i8) as f32,
            )
            .normalize_or_zero();
            if dir != Vec2::ZERO && !f.held[5] {
                v.aim = dir;
            }
            for delta in [vec2(dir.x, 0.), vec2(0., dir.y)] {
                let trial = v.pos + delta * 172. * dt;
                if !blocked(trial, 17.)
                    && !self
                        .cars
                        .iter()
                        .enumerate()
                        .any(|(j, o)| i != j && trial.distance_squared(o.pos) < 34. * 34.)
                {
                    v.pos = trial;
                }
            }
            if v.cool == 0. && (f.held[4] || f.pressed[4]) {
                // Start at the hull so a barrel overlapping cover cannot fire through it.
                let p = v.pos + v.aim * 15.;
                self.balls.push(Ball {
                    p,
                    old: p,
                    v: v.aim * 415.,
                    owner: i,
                });
                v.cool = 0.36;
                self.round.cues.push(Fx::Tick);
            }
            self.cars[i] = v;
        }
        let mut index = 0;
        while index < self.balls.len() {
            let b = &mut self.balls[index];
            b.old = b.p;
            b.p += b.v * dt;
            let p = b.p;
            let owner = b.owner;
            let wall = blocked(p, 4.);
            let hit = if wall {
                None
            } else {
                self.cars.iter().enumerate().position(|(i, c)| {
                    i != owner && c.shield <= 0. && p.distance_squared(c.pos) <= 20. * 20.
                })
            };
            if wall || hit.is_some() {
                self.balls.swap_remove(index);
                self.flashes.push(Flash {
                    p,
                    age: 0.,
                    tint: super::color(owner),
                });
                if let Some(target) = hit {
                    self.round.score[owner] += 1;
                    self.round.cues.push(Fx::Explode);
                    self.reset_car(target);
                }
            } else {
                index += 1;
            }
        }
        if self.time >= 90. || self.round.score.iter().any(|s| *s >= 5) {
            self.round.timed_finish(&[0, 1, 2, 3][..self.cars.len()]);
        }
    }
    fn render(&self) {
        self.paint(1.);
    }
    fn render_interpolated(&self, a: f32) {
        self.paint(a);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_hits_and_cover_stops_shots() {
        let mut g = Tanks::default();
        g.init(2, Config { seed: 1 });
        g.cars[1].shield = 0.;
        g.cars[1].pos = vec2(380., 200.);
        g.balls.push(Ball {
            p: vec2(374., 200.),
            old: Vec2::ZERO,
            v: vec2(410., 0.),
            owner: 0,
        });
        g.update(1. / 60.);
        assert_eq!(g.round.score, [1, 0]);
        assert!(g.cars[1].shield > 0.);
        g.balls.push(Ball {
            p: vec2(215., 100.),
            old: Vec2::ZERO,
            v: vec2(410., 0.),
            owner: 0,
        });
        g.update(1. / 60.);
        assert!(g.balls.is_empty());
    }
}
