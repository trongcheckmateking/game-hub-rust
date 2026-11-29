//! Selection, legal destinations and turn handling shared by the two chess boards.
use super::table::*;
use crate::core::{game::*, input::PlayerFrame};
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub from: usize,
    pub to: usize,
    pub choice: u8,
}
impl Step {
    pub fn new(from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            choice: 0,
        }
    }
}
pub trait Position: Default {
    const WIDTH: usize;
    const HEIGHT: usize;
    const RIVER: bool;
    fn actor(&self) -> usize;
    fn stone(&self, at: usize) -> Option<(usize, usize)>;
    fn legal(&self) -> Vec<Step>;
    fn apply(&mut self, m: Step);
    fn check(&self) -> bool;
    fn draw(&self) -> bool;
    fn weight(&self, at: usize) -> i32;
}
pub struct Duel<P: Position> {
    pos: P,
    round: Round,
    cursor: usize,
    selected: Option<usize>,
    moves: Vec<Step>,
    choice: Option<(usize, u8)>,
    frame: PlayerFrame,
    tap: Option<usize>,
    delay: f32,
    seed: u64,
    last: Option<Step>,
    animation: f32,
    in_check: bool,
    sprites: std::cell::OnceCell<Texture2D>,
}
const PROMOS: [&str; 4] = ["Q", "R", "B", "N"];
impl<P: Position> Default for Duel<P> {
    fn default() -> Self {
        Self {
            pos: P::default(),
            round: Round::default(),
            cursor: 0,
            selected: None,
            moves: Vec::new(),
            choice: None,
            frame: PlayerFrame::default(),
            tap: None,
            delay: 0.,
            seed: 0,
            last: None,
            animation: 0.,
            in_check: false,
            sprites: Default::default(),
        }
    }
}
impl<P: Position> Duel<P> {
    fn layout() -> (f32, f32, f32) {
        if P::RIVER {
            (253., 50., 48.)
        } else {
            (222., 30., 59.)
        }
    }
    fn center(i: usize) -> Vec2 {
        let (x, y, s) = Self::layout();
        vec2(
            x + (i % P::WIDTH) as f32 * s + s * 0.5,
            y + (i / P::WIDTH) as f32 * s + s * 0.5,
        )
    }
    fn act(&mut self, m: Step) {
        let mover = self.pos.actor();
        self.pos.apply(m);
        self.last = Some(m);
        self.animation = 0.15;
        self.selected = None;
        self.choice = None;
        self.moves = self.pos.legal();
        self.in_check = self.pos.check();
        if self.moves.is_empty() && (P::RIVER || self.in_check) {
            if let Some(score) = self.round.score.get_mut(mover) {
                *score = 1;
            }
            finish(&mut self.round, mover);
        } else if self.moves.is_empty() || self.pos.draw() {
            self.round.result = ResultState::Draw;
        }
        self.round.cues.push(Fx::Tick);
        self.cursor = self.moves.first().map_or(m.to, |v| v.from);
        self.delay = 0.55;
    }
    fn pick(&mut self, at: usize) {
        if let Some(m) = self
            .moves
            .iter()
            .copied()
            .find(|m| Some(m.from) == self.selected && m.to == at)
        {
            if m.choice != 0 {
                self.choice = Some((at, 1));
            } else {
                self.act(m);
            }
        } else if self
            .pos
            .stone(at)
            .is_some_and(|(p, _)| p == self.pos.actor())
        {
            self.selected = Some(at);
        } else {
            self.selected = None;
        }
    }
    fn promote(&mut self, to: usize, choice: u8) {
        if let Some(m) = self
            .moves
            .iter()
            .copied()
            .find(|m| Some(m.from) == self.selected && m.to == to && m.choice == choice)
        {
            self.act(m);
        }
    }
    fn cpu(&mut self) {
        let mut best = None;
        let mut high = i32::MIN;
        for &m in &self.moves {
            let file = m.to % P::WIDTH;
            let center = P::WIDTH as i32 - (2 * file as i32 + 1 - P::WIDTH as i32).abs();
            let score = self.pos.weight(m.to) * 100
                + center * 3
                + if m.choice == 1 { 900 } else { 0 }
                + (next_random(&mut self.seed) % 25) as i32;
            if score > high {
                high = score;
                best = Some(m);
            }
        }
        if let Some(m) = best {
            self.act(m);
        }
    }
    fn draw_piece(&self, p: Vec2, owner: usize, kind: usize, size: f32) {
        {
            let tex = self.sprites.get_or_init(|| {
                let t = Texture2D::from_file_with_format(
                    if P::RIVER {
                        include_bytes!("../../assets/art/xiangqi-men.png")
                    } else {
                        include_bytes!("../../assets/art/chess-men.png")
                    },
                    Some(ImageFormat::Png),
                );
                t.set_filter(FilterMode::Linear);
                t
            });
            draw_texture_ex(
                tex,
                p.x - size / 2.,
                p.y - size / 2.,
                WHITE,
                DrawTextureParams {
                    source: Some(Rect::new(kind as f32 * 64., owner as f32 * 64., 64., 64.)),
                    dest_size: Some(vec2(size, size)),
                    ..Default::default()
                },
            );
        }
    }
}
impl<P: Position> MiniGame for Duel<P> {
    fn init(&mut self, n: usize, c: Config) {
        *self = Self {
            round: Round::new(n),
            seed: c.seed,
            ..Self::default()
        };
        self.moves = self.pos.legal();
        self.cursor = if P::RIVER { 58 } else { 52 };
    }
    fn round(&self) -> &Round {
        &self.round
    }
    fn round_mut(&mut self) -> &mut Round {
        &mut self.round
    }
    fn handle_input(&mut self, f: &[PlayerFrame]) {
        self.frame = f.get(self.pos.actor()).copied().unwrap_or_default();
    }
    fn pointer(&mut self, p: Vec2) {
        if self.pos.actor() >= self.round.score.len() {
            return;
        }
        if let Some((to, _)) = self.choice {
            for i in 0..4 {
                if Rect::new(
                    729. + (i % 2) as f32 * 86.,
                    220. + (i / 2) as f32 * 58.,
                    76.,
                    49.,
                )
                .contains(p)
                {
                    self.promote(to, i as u8 + 1);
                    return;
                }
            }
        } else {
            let (x, y, s) = Self::layout();
            if Rect::new(x, y, P::WIDTH as f32 * s, P::HEIGHT as f32 * s).contains(p) {
                self.tap = Some(((p.y - y) / s) as usize * P::WIDTH + ((p.x - x) / s) as usize);
            }
        }
    }
    fn update(&mut self, dt: f32) {
        if !self.round.running() {
            return;
        }
        self.animation = (self.animation - dt).max(0.);
        if self.pos.actor() >= self.round.score.len() {
            self.delay -= dt;
            if self.delay <= 0. {
                self.cpu()
            }
            return;
        }
        if let Some((to, mut pick)) = self.choice {
            if self.frame.pressed[2] || self.frame.pressed[0] {
                pick = (pick + 2) % 4 + 1;
            }
            if self.frame.pressed[3] || self.frame.pressed[1] {
                pick = pick % 4 + 1;
            }
            self.choice = Some((to, pick));
            if self.frame.pressed[5] {
                self.choice = None;
            } else if self.frame.pressed[4] {
                self.promote(to, pick);
            }
            return;
        }
        if let Some(at) = self.tap.take() {
            self.cursor = at;
            self.pick(at);
            return;
        }
        for (i, (dx, dy)) in DIRECTIONS.iter().enumerate() {
            if self.frame.pressed[i] {
                let x = (self.cursor % P::WIDTH) as i32;
                let y = (self.cursor / P::WIDTH) as i32;
                self.cursor = (y + dy).clamp(0, P::HEIGHT as i32 - 1) as usize * P::WIDTH
                    + (x + dx).clamp(0, P::WIDTH as i32 - 1) as usize;
            }
        }
        if self.frame.pressed[5] {
            self.selected = None;
        } else if self.frame.pressed[4] {
            self.pick(self.cursor);
        }
    }
    fn render(&self) {
        let (x, y, s) = Self::layout();
        let ink = Color::from_hex(0x715642);
        bg(if P::RIVER { 0x163933 } else { 0x272837 });
        turn(self.pos.actor(), self.round.score.len() == 1);
        caption(
            if P::RIVER { "XIANGQI" } else { "CHESS" },
            29.,
            99.,
            27.,
            WHITE,
        );
        if self.in_check {
            caption("CHECK !", 29., 145., 25., GOLD);
        }
        if P::RIVER {
            draw_rectangle(
                x,
                y,
                P::WIDTH as f32 * s,
                P::HEIGHT as f32 * s,
                Color::from_hex(0xdfbc82),
            );
            let line = |a, b| {
                let p = Self::center(a);
                let q = Self::center(b);
                draw_line(p.x, p.y, q.x, q.y, 2., ink);
            };
            for r in 0..10 {
                line(r * 9, r * 9 + 8);
            }
            for c in 0..9 {
                line(c, c + 36);
                line(c + 45, c + 81);
                if c == 0 || c == 8 {
                    line(c + 36, c + 45);
                }
            }
            for b in [0, 63] {
                line(b + 3, b + 23);
                line(b + 5, b + 21);
            }
            caption("S O N G", x + 168., y + s * 5. + 6., 18., ink);
        }
        for at in 0..P::WIDTH * P::HEIGHT {
            let p = Self::center(at);
            if !P::RIVER {
                draw_rectangle(
                    p.x - s / 2.,
                    p.y - s / 2.,
                    s,
                    s,
                    Color::from_hex(if (at / P::WIDTH + at % P::WIDTH) % 2 == 0 {
                        0xddcdaa
                    } else {
                        0x73948c
                    }),
                );
            }
            if self.last.is_some_and(|m| m.to == at || m.from == at) {
                draw_rectangle(
                    p.x - s / 2.,
                    p.y - s / 2.,
                    s,
                    s,
                    Color::new(1., 0.82, 0.32, 0.24),
                );
            }
        }
        for at in 0..P::WIDTH * P::HEIGHT {
            let p = Self::center(at);
            if let Some((owner, kind)) = self.pos.stone(at) {
                let start = self
                    .last
                    .filter(|m| m.to == at)
                    .map(|m| Self::center(m.from))
                    .unwrap_or(p);
                let t = (self.animation / 0.15).clamp(0., 1.);
                self.draw_piece(p.lerp(start, t * t), owner, kind, s * 0.95);
            }
            if self.selected == Some(at) || at == self.cursor {
                draw_rectangle_lines(
                    p.x - s / 2. + 2.,
                    p.y - s / 2. + 2.,
                    s - 4.,
                    s - 4.,
                    4.,
                    if self.selected == Some(at) {
                        GOLD
                    } else {
                        Color::from_hex(0x2c6960)
                    },
                );
            }
        }
        if let Some(sel) = self.selected {
            for m in self.moves.iter().filter(|m| m.from == sel && m.choice <= 1) {
                let p = Self::center(m.to);
                draw_circle(p.x, p.y, 5., Color::from_hex(0x1a7b64));
            }
        }
        if let Some((_, current)) = self.choice {
            caption("PROMOTE", 730., 195., 24., WHITE);
            for (i, name) in PROMOS.iter().enumerate() {
                let px = 729. + (i % 2) as f32 * 86.;
                let py = 220. + (i / 2) as f32 * 58.;
                draw_rectangle(
                    px,
                    py,
                    76.,
                    49.,
                    if current as usize == i + 1 {
                        GOLD
                    } else {
                        LIGHTGRAY
                    },
                );
                caption(name, px + 26., py + 34., 32., BLACK);
            }
        } else {
            caption("A  Select / Move", 726., 140., 21., WHITE);
            caption("B  Cancel", 726., 173., 21., LIGHTGRAY);
            if P::RIVER {
                for (i, t) in ["Tuong", "Si", "Tuong voi", "Ma", "Xe", "Phao", "Binh"]
                    .iter()
                    .enumerate()
                {
                    let y = 220. + i as f32 * 32.;
                    self.draw_piece(vec2(741., y - 5.), self.pos.actor(), i, 28.);
                    caption(t, 766., y + 2., 21., Color::from_hex(0xf1dcac));
                }
            }
        }
    }
}
