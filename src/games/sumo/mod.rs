//! Wooden wrestlers share one shrinking ring. Resolve every ring-out in a tick together.
mod ring;
use super::{caption, color};
use crate::core::{game::*, input::PlayerFrame};
use macroquad::prelude::*;
use ring::Ring;

const CENTER: Vec2 = Vec2::new(480., 270.);
const BODY: f32 = 20.;
const START_RADIUS: f32 = 219.;
const SHRINK_START: f32 = 12.;
const LIMIT: f32 = 45.;
const RECHARGE: f32 = 1.4;
const LABELS: [&str; 4] = ["P1", "P2", "P3", "P4"];

fn ring_radius(time: f32) -> f32 {
    (START_RADIUS - 5.0 * (time - SHRINK_START).max(0.)).max(74.)
}

#[derive(Clone, Copy, Default)]
struct Wrestler {
    pos: Vec2,
    previous: Vec2,
    velocity: Vec2,
    facing: Vec2,
    cooldown: f32,
    braced: bool,
    alive: bool,
}

impl Wrestler {
    fn advance(&mut self, input: PlayerFrame, dt: f32) {
        self.previous = self.pos;
        self.cooldown = (self.cooldown - dt).max(0.);
        self.braced = input.held[5];
        let movement = vec2(
            (input.held[3] as i8 - input.held[2] as i8) as f32,
            (input.held[1] as i8 - input.held[0] as i8) as f32,
        )
        .normalize_or_zero();
        if movement != Vec2::ZERO {
            self.facing = movement;
        }
        let (speed, drag) = if self.braced { (48., 9.) } else { (163., 4.) };
        self.velocity += (movement * speed - self.velocity) * (drag * dt).min(1.);
        if input.pressed[4] && self.cooldown <= 0. && !self.braced {
            self.velocity += self.facing * 340.;
            self.cooldown = RECHARGE;
        }
        self.pos += self.velocity * dt;
    }

    /// Separate overlapping circles, then transfer closing momentum along their normal.
    fn contact(a: &mut Self, b: &mut Self) -> bool {
        let delta = b.pos - a.pos;
        let distance_sq = delta.length_squared();
        if distance_sq >= (BODY * 2.).powi(2) {
            return false;
        }
        let distance = distance_sq.sqrt();
        let normal = if distance > 0.0001 {
            delta / distance
        } else {
            Vec2::X
        };
        let inv_a = if a.braced { 0.32 } else { 1.0 };
        let inv_b = if b.braced { 0.32 } else { 1.0 };
        let total = inv_a + inv_b;
        let correction = normal * ((BODY * 2. - distance) / total);
        a.pos -= correction * inv_a;
        b.pos += correction * inv_b;
        let closing = (a.velocity - b.velocity).dot(normal);
        if closing > 0. {
            let impulse = normal * (1.5 * closing / total);
            a.velocity -= impulse * inv_a;
            b.velocity += impulse * inv_b;
        }
        closing > 85.
    }

    fn paint(&self, slot: usize, alpha: f32) {
        let p = self.previous.lerp(self.pos, alpha);
        let dir = self.facing;
        let side = vec2(-dir.y, dir.x);
        let c = Color::from_hex;
        draw_circle(p.x + 2., p.y + 5., BODY + 2., c(0x815330));
        if self.braced {
            draw_circle_lines(p.x, p.y, BODY + 5., 3., c(0xfff0ae));
        }
        let tail = p - dir * (BODY + (self.velocity.length() * 0.055).min(20.));
        if self.cooldown > RECHARGE - 0.23 {
            draw_line(tail.x, tail.y, p.x, p.y, 9., color(slot));
        }
        draw_circle(p.x, p.y, BODY + 1., c(0x493c32));
        draw_circle(p.x, p.y, BODY - 1., color(slot));
        let face = p + dir * 5.;
        draw_circle(face.x, face.y, 12., c(0xffe1b0));
        for sign in [-1., 1.] {
            let eye = face + side * (sign * 5.) + dir * 3.;
            draw_circle(eye.x, eye.y, 2., c(0x31302a));
        }
        let bun = p - dir * 12.;
        draw_circle(bun.x, bun.y, 6., c(0x463e38));
        caption(LABELS[slot], p.x - 10., p.y - BODY - 5., 17., c(0x3c3027));
    }
}

#[derive(Default)]
pub struct Sumo {
    round: Round,
    ring: Ring,
    fighters: [Wrestler; 4],
    input: [PlayerFrame; 4],
    elapsed: f32,
}

impl Sumo {
    fn settle(&mut self) {
        let n = self.round.score.len();
        let radius_sq = ring_radius(self.elapsed).powi(2);
        let mut out = 0;
        for fighter in &mut self.fighters[..n] {
            if fighter.alive && fighter.pos.distance_squared(CENTER) > radius_sq {
                fighter.alive = false;
                out += 1;
            }
        }
        if out > 0 {
            self.round.cues.push(Fx::Lose);
        }
        let mut alive = 0;
        let mut last = 0;
        for (i, fighter) in self.fighters[..n].iter().enumerate() {
            if fighter.alive {
                self.round.score[i] += out;
                alive += 1;
                last = i;
            }
        }
        self.round.result = match alive {
            1 => ResultState::Winner(last),
            0 => ResultState::Draw,
            _ if self.elapsed >= LIMIT => ResultState::Draw,
            _ => ResultState::Playing,
        };
    }
    fn paint(&self, alpha: f32) {
        let c = Color::from_hex;

        draw_rectangle(0., 0., 960., 540., c(0x153a3b));
        for i in 0..7 {
            let y = 21. + i as f32 * 85.;
            draw_line(0., y, 960., y, 2., c(0x1b4546));
        }
        self.ring.draw();
        for side in [-1., 1.] {
            let x = CENTER.x + 18. * side;
            draw_line(x, CENTER.y - 23., x, CENTER.y + 23., 4., c(0xffe9be));
        }
        caption("SUMO", 35., 50., 31., c(0xf4dfb8));
        caption(
            &format!("{:.0} s", (LIMIT - self.elapsed).max(0.).ceil()),
            840.,
            50.,
            27.,
            c(0xf4dfb8),
        );
        for (i, f) in self.fighters[..self.round.score.len()].iter().enumerate() {
            let x = if i % 2 == 0 { 37. } else { 821. };
            let y = 218. + 83. * (i / 2) as f32;
            caption(LABELS[i], x, y, 23., color(i));
            if f.alive {
                draw_rectangle(x, y + 9., 91., 5., c(0x436365));
                draw_rectangle(x, y + 9., 91. * (1. - f.cooldown / RECHARGE), 5., color(i));
                f.paint(i, alpha);
            } else {
                caption("OUT", x, y + 20., 17., c(0xafb8ad));
            }
        }
    }
}

impl MiniGame for Sumo {
    fn init(&mut self, n: usize, _: Config) {
        assert!((2..=4).contains(&n));
        *self = Self {
            round: Round::new(n),
            ..Default::default()
        };
        for (i, f) in self.fighters[..n].iter_mut().enumerate() {
            let angle = std::f32::consts::PI + i as f32 * std::f32::consts::TAU / n as f32;
            let outward = vec2(angle.cos(), angle.sin());
            let pos = CENTER + outward * 111.;
            *f = Wrestler {
                pos,
                previous: pos,
                facing: -outward,
                alive: true,
                ..Default::default()
            };
        }
    }
    fn round(&self) -> &Round {
        &self.round
    }
    fn round_mut(&mut self) -> &mut Round {
        &mut self.round
    }
    fn handle_input(&mut self, frames: &[PlayerFrame]) {
        self.input[..frames.len()].copy_from_slice(frames);
    }
    fn update(&mut self, dt: f32) {
        if !self.round.running() {
            return;
        }
        self.elapsed += dt;
        let active = &mut self.fighters[..self.round.score.len()];
        for (f, input) in active.iter_mut().zip(self.input) {
            if f.alive {
                f.advance(input, dt);
            }
        }
        let mut hit = false;
        for i in 1..active.len() {
            let (prior, rest) = active.split_at_mut(i);
            let b = &mut rest[0];
            if b.alive {
                for a in prior.iter_mut().filter(|f| f.alive) {
                    hit |= Wrestler::contact(a, b);
                }
            }
        }
        if hit {
            self.round.cues.push(Fx::Hit);
        }
        self.settle();
        self.ring.resize(ring_radius(self.elapsed));
    }
    fn render(&self) {
        self.paint(1.);
    }
    fn render_interpolated(&self, alpha: f32) {
        self.paint(alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::STEP;

    fn game(seats: usize) -> Sumo {
        let mut g = Sumo::default();
        g.init(seats, Config { seed: 1 });
        g
    }
    fn shove(braced: bool) -> f32 {
        let mut a = Wrestler {
            velocity: vec2(300., 0.),
            ..Default::default()
        };
        let mut b = Wrestler {
            pos: vec2(2. * BODY - 1., 0.),
            braced,
            ..Default::default()
        };
        assert!(Wrestler::contact(&mut a, &mut b));
        assert!((b.pos.distance(a.pos) - 2. * BODY).abs() < 0.001);
        b.velocity.x
    }
    #[test]
    fn brace_reduces_a_shove_and_separating_bodies_do_not_bounce() {
        assert!(shove(false) > shove(true));
        let mut a = Wrestler {
            velocity: -Vec2::X,
            ..Default::default()
        };
        let mut b = Wrestler {
            velocity: Vec2::X,
            ..Default::default()
        };
        assert!(!Wrestler::contact(&mut a, &mut b));
        assert_eq!(a.velocity, -Vec2::X);
        assert!(b.pos.is_finite());
    }
    #[test]
    fn dash_uses_last_heading_and_requires_recharge() {
        let mut f = game(2).fighters[0];
        let mut input = PlayerFrame::default();
        input.held[5] = true;
        input.pressed[4] = true;
        f.advance(input, STEP);
        assert_eq!(f.cooldown, 0.);
        input.held[5] = false;
        f.advance(input, STEP);
        let first = f.velocity.length();
        assert!(f.velocity.x > 300.);
        f.advance(input, STEP);
        assert!(f.velocity.length() < first);
        assert!(f.cooldown < RECHARGE);
        for _ in 0..85 {
            f.advance(PlayerFrame::default(), STEP);
        }
        assert_eq!(f.cooldown, 0.);
        f.advance(input, STEP);
        assert_eq!(f.cooldown, RECHARGE);
    }
    #[test]
    fn a_dash_can_push_an_opponent_out_through_normal_game_input() {
        let mut g = game(2);
        g.fighters[0].pos = CENTER + Vec2::X * (START_RADIUS - 46.);
        g.fighters[1].pos = CENTER + Vec2::X * (START_RADIUS - 4.);
        let mut frames = [PlayerFrame::default(); 2];
        frames[0].held[3] = true;
        for tick in 0..12 {
            frames[0].pressed[4] = tick == 0;
            g.handle_input(&frames);
            g.update(STEP);
        }
        assert_eq!(g.round.result, ResultState::Winner(0));
        assert_eq!(g.get_score(), [1, 0]);
    }
    #[test]
    fn simultaneous_ring_outs_score_once_for_each_survivor() {
        let mut g = game(4);
        g.fighters[0].pos = CENTER - Vec2::X * 225.;
        g.fighters[1].pos = CENTER + Vec2::X * 225.;
        g.update(STEP);
        assert_eq!(g.get_score(), [0, 0, 2, 2]);
        assert_eq!(g.round.result, ResultState::Playing);
        g.update(STEP);
        assert_eq!(g.get_score(), [0, 0, 2, 2]);
        g.fighters[2].pos = CENTER + Vec2::Y * 225.;
        g.update(STEP);
        assert_eq!(g.round.result, ResultState::Winner(3));
        assert_eq!(g.get_score(), [0, 0, 2, 3]);
    }
    #[test]
    fn simultaneous_final_exits_draw_and_restart_clears_the_round() {
        let mut g = game(2);
        g.fighters[0].pos = CENTER - Vec2::X * 225.;
        g.fighters[1].pos = CENTER + Vec2::X * 225.;
        g.update(STEP);
        assert_eq!(g.round.result, ResultState::Draw);
        assert_eq!(g.get_score(), [0, 0]);
        g.init(3, Config { seed: 5 });
        assert!(g.round.running());
        assert_eq!(g.get_score(), [0, 0, 0]);
        assert_eq!(g.fighters.iter().filter(|f| f.alive).count(), 3);
    }
    #[test]
    fn ring_shrinks_with_time_and_pause_freezes_the_deadline() {
        let mut g = game(2);
        assert_eq!(ring_radius(SHRINK_START), START_RADIUS);
        g.elapsed = LIMIT - STEP / 2.;
        g.fighters[0].pos = CENTER - Vec2::X * 45.;
        g.fighters[1].pos = CENTER + Vec2::X * 45.;
        let before = g.elapsed;
        g.pause();
        g.update(STEP);
        assert_eq!(g.elapsed, before);
        assert!(ring_radius(before) < 80.);
        g.resume();
        g.update(STEP);
        assert_eq!(g.round.result, ResultState::Draw);
    }
}
