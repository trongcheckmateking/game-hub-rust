use super::table::{bg, caption, circle};
use crate::core::{game::*, input::PlayerFrame};
use macroquad::prelude::*;
const FINISH: i8 = 44;
const GATES: [i8; 4] = [0, 20, 10, 30];
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Roll,
    Rolling,
    Pick,
    Run,
}
#[derive(Default)]
pub struct Horses {
    round: Round,
    pieces: [[i8; 4]; 4],
    actor: usize,
    die: i8,
    selected: usize,
    seed: u64,
    phase: Phase,
    timer: f32,
    travel: (i8, i8),
    frame: PlayerFrame,
}
impl Horses {
    fn shared(p: usize, step: i8) -> Option<i8> {
        (0..40).contains(&step).then(|| (GATES[p] + step) % 40)
    }
    fn occupying(&self, ring: i8) -> Option<(usize, usize)> {
        self.pieces[..self.round.score.len()]
            .iter()
            .enumerate()
            .find_map(|(p, h)| {
                h.iter()
                    .position(|&s| Self::shared(p, s) == Some(ring))
                    .map(|i| (p, i))
            })
    }
    fn target(&self, i: usize) -> Option<i8> {
        let start = self.pieces[self.actor][i];
        if start == FINISH || (start < 0 && self.die != 6) {
            return None;
        }
        let end = if start < 0 { 0 } else { start + self.die };
        if end > FINISH {
            return None;
        }
        for step in start + 1..=end {
            if let Some(ring) = Self::shared(self.actor, step) {
                if let Some((owner, _)) = self.occupying(ring) {
                    if owner == self.actor || step != end {
                        return None;
                    }
                }
            } else if step < FINISH && self.pieces[self.actor].contains(&step) {
                return None;
            }
        }
        Some(end)
    }
    fn next(&mut self) {
        if self.die != 6 {
            self.actor = (self.actor + 1) % self.round.score.len();
        }
        self.phase = Phase::Roll;
    }
    fn roll(&mut self) {
        self.die = (next_random(&mut self.seed) % 6 + 1) as i8;
        self.timer = 0.32;
        self.phase = Phase::Rolling;
        self.round.cues.push(Fx::Tick);
    }
    fn start_run(&mut self, i: usize) {
        if let Some(to) = self.target(i) {
            self.selected = i;
            self.travel = (self.pieces[self.actor][i], to);
            self.timer = 0.;
            self.phase = Phase::Run;
        }
    }
    fn settle(&mut self) {
        let to = self.travel.1;
        if let Some(ring) = Self::shared(self.actor, to) {
            if let Some((p, i)) = self.occupying(ring) {
                self.pieces[p][i] = -1;
                self.round.cues.push(Fx::Hit);
            }
        }
        self.pieces[self.actor][self.selected] = to;
        self.round.score[self.actor] = self.pieces[self.actor]
            .iter()
            .filter(|&&s| s == FINISH)
            .count() as u32;
        if self.round.score[self.actor] == 4 {
            self.round.result = ResultState::Winner(self.actor);
        } else {
            self.next();
        }
    }
    fn ring(i: i8) -> Vec2 {
        let a = std::f32::consts::TAU * i as f32 / 40. - std::f32::consts::FRAC_PI_2;
        vec2(410. + a.cos() * 201., 270. + a.sin() * 201.)
    }
    fn point(p: usize, i: usize, s: i8) -> Vec2 {
        let center = vec2(410., 270.);
        if s < 0 {
            let gate = Self::ring(GATES[p]);
            let dir = (gate - center).normalize();
            let normal = vec2(-dir.y, dir.x);
            return center
                + dir * (95. + (i / 2) as f32 * 28.)
                + normal * (-47. + (i % 2) as f32 * 28.);
        }
        if let Some(tile) = Self::shared(p, s) {
            return Self::ring(tile);
        }
        let exit = Self::ring((GATES[p] + 39) % 40);
        center
            + (exit - center) * (0.84 - (s - 40) as f32 * 0.155)
            + if s == FINISH {
                vec2((i % 2) as f32 * 9. - 4., (i / 2) as f32 * 9. - 4.)
            } else {
                Vec2::ZERO
            }
    }
    fn button() -> Rect {
        Rect::new(685., 357., 194., 60.)
    }
}
impl MiniGame for Horses {
    fn init(&mut self, n: usize, c: Config) {
        *self = Self {
            round: Round::new(n),
            pieces: [[-1; 4]; 4],
            seed: c.seed,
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
        self.frame = f[self.actor];
    }
    fn pointer(&mut self, p: Vec2) {
        if self.phase == Phase::Roll && Self::button().contains(p) {
            self.roll();
        } else if self.phase == Phase::Pick {
            if Self::button().contains(p) {
                self.start_run(self.selected);
                return;
            }
            for i in 0..4 {
                if Self::point(self.actor, i, self.pieces[self.actor][i]).distance_squared(p)
                    < 19. * 19.
                {
                    self.start_run(i);
                    break;
                }
            }
        }
    }
    fn update(&mut self, dt: f32) {
        if !self.round.running() {
            return;
        }
        match self.phase {
            Phase::Roll => {
                if self.frame.pressed[4] {
                    self.roll()
                }
            }
            Phase::Rolling => {
                self.timer -= dt;
                if self.timer <= 0. {
                    if let Some(i) = (0..4).find(|&i| self.target(i).is_some()) {
                        self.selected = i;
                        self.phase = Phase::Pick;
                    } else {
                        self.next();
                    }
                }
            }
            Phase::Pick => {
                let forward = self.frame.pressed[3] || self.frame.pressed[1];
                let back = self.frame.pressed[2] || self.frame.pressed[0];
                if forward || back {
                    for d in 1..=4 {
                        let i = (self.selected + if forward { d } else { 4 - d }) % 4;
                        if self.target(i).is_some() {
                            self.selected = i;
                            break;
                        }
                    }
                }
                if self.frame.pressed[4] {
                    self.start_run(self.selected);
                }
            }
            Phase::Run => {
                self.timer += dt * 8.;
                if self.timer >= (self.travel.1 - self.travel.0) as f32 {
                    self.settle();
                }
            }
        }
    }
    fn render(&self) {
        bg(0x283d37);
        for i in 0..40 {
            let p = Self::ring(i);
            circle(p.x, p.y, 13., Color::from_hex(0xe3d7b9));
        }
        for owner in 0..self.round.score.len() {
            let tint = super::color(owner);
            let gate = Self::ring(GATES[owner]);
            draw_circle_lines(gate.x, gate.y, 15., 4., tint);
            for step in 40..FINISH {
                let p = Self::point(owner, 0, step);
                draw_circle_lines(p.x, p.y, 10., 3., tint);
            }
            for (i, &step) in self.pieces[owner].iter().enumerate() {
                let mut p = Self::point(owner, i, step);
                if owner == self.actor && i == self.selected && self.phase == Phase::Run {
                    let progress = self.travel.0 as f32 + self.timer;
                    let base = (progress.floor() as i8).min(self.travel.1 - 1);
                    p = Self::point(owner, i, base)
                        .lerp(Self::point(owner, i, base + 1), progress.fract());
                    p.y -= 6. * (progress.fract() * std::f32::consts::PI).sin();
                }
                let r = if step == FINISH { 6. } else { 11. };
                circle(p.x, p.y, r, tint);
                if step != FINISH {
                    caption(["1", "2", "3", "4"][i], p.x - 4., p.y + 5., 16., BLACK);
                }
                if self.phase == Phase::Pick && owner == self.actor && self.target(i).is_some() {
                    draw_circle_lines(
                        p.x,
                        p.y,
                        if i == self.selected { 17. } else { 14. },
                        2.,
                        if i == self.selected { WHITE } else { tint },
                    );
                }
            }
        }
        caption("HORSE RACE", 685., 107., 31., WHITE);
        caption(
            &format!("P{}   {}/4", self.actor + 1, self.round.score[self.actor]),
            685.,
            167.,
            28.,
            super::color(self.actor),
        );
        let shown = if self.phase == Phase::Rolling {
            1 + (self.timer * 28.) as i8 % 6
        } else {
            self.die
        };
        caption(
            &format!("[ {} ]", shown),
            710.,
            264.,
            56.,
            Color::from_hex(0xffdc99),
        );
        let b = Self::button();
        draw_rectangle(b.x, b.y, b.w, b.h, Color::from_hex(0x527464));
        caption(
            match self.phase {
                Phase::Roll => "A   Roll",
                Phase::Rolling => "...",
                Phase::Pick => "A   Move",
                Phase::Run => "...",
            },
            b.x + 27.,
            b.y + 39.,
            28.,
            WHITE,
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn launch_capture_block_and_exact_finish() {
        let mut g = Horses::default();
        g.init(2, Config { seed: 9 });
        g.die = 1;
        assert_eq!(g.target(0), None);
        g.die = 6;
        assert_eq!(g.target(0), Some(0));
        g.pieces[1][0] = 20;
        g.start_run(0);
        g.settle();
        assert_eq!(g.pieces[1][0], -1);
        assert_eq!(g.actor, 0);
        g.pieces[1][0] = 21;
        g.die = 2;
        assert_eq!(g.target(0), None);
        g.pieces[0] = [43, 44, 44, 44];
        assert_eq!(g.target(0), None);
        g.die = 1;
        g.start_run(0);
        g.settle();
        assert_eq!(g.round.result, ResultState::Winner(0));
    }
}
