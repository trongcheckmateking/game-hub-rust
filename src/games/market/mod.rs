//! Phố Hội: an original, finite property market with twelve turns per player.
use super::table::{bg, caption, circle};
use crate::core::{game::*, input::PlayerFrame};
use macroquad::prelude::*;
#[derive(Clone, Copy)]
enum Lot {
    Start,
    Shop(&'static str, u32),
    Fair,
    Tax,
}
use Lot::*;
const MAP: [Lot; 20] = [
    Start,
    Shop("Tra", 70),
    Shop("Lua", 80),
    Fair,
    Shop("Den", 90),
    Tax,
    Shop("Sach", 100),
    Shop("Hoa", 110),
    Fair,
    Shop("Gom", 120),
    Shop("Tre", 90),
    Tax,
    Shop("Com", 110),
    Fair,
    Shop("Vai", 130),
    Shop("May", 140),
    Shop("Mut", 120),
    Tax,
    Fair,
    Shop("Sen", 145),
];
#[derive(Clone, Copy, Default)]
struct Holding {
    owner: Option<usize>,
    level: u32,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Roll,
    Travel,
    Offer,
    Summary,
}
#[derive(Default)]
pub struct Market {
    r: Round,
    actor: usize,
    seed: u64,
    pos: [usize; 4],
    cash: [u32; 4],
    out: [bool; 4],
    turns: [u8; 4],
    lots: [Holding; 20],
    phase: Phase,
    die: usize,
    left: usize,
    timer: f32,
    frame: PlayerFrame,
    note: String,
}
impl Market {
    fn wealth(&self, p: usize) -> u32 {
        if self.out[p] {
            return 0;
        }
        self.cash[p]
            + self
                .lots
                .iter()
                .enumerate()
                .filter(|(_, h)| h.owner == Some(p))
                .map(|(i, h)| {
                    if let Shop(_, price) = MAP[i] {
                        price + h.level * (price / 2)
                    } else {
                        0
                    }
                })
                .sum::<u32>()
    }
    fn sync(&mut self) {
        for i in 0..self.r.score.len() {
            self.r.score[i] = self.wealth(i);
        }
    }
    fn next(&mut self) {
        self.turns[self.actor] += 1;
        self.sync();
        let n = self.r.score.len();
        let live: Vec<_> = (0..n).filter(|&i| !self.out[i]).collect();
        if live.len() == 1 || live.iter().all(|&i| self.turns[i] >= 12) {
            self.r.timed_finish(&live);
            return;
        }
        self.actor = (1..=n)
            .map(|nxt| (self.actor + nxt) % n)
            .find(|&p| !self.out[p] && self.turns[p] < 12)
            .unwrap();
        self.phase = Phase::Roll;
    }
    fn pay(&mut self, amount: u32, recipient: Option<usize>) {
        let payer = self.actor;
        let amount_paid = self.cash[payer].min(amount);
        self.cash[payer] -= amount_paid;
        if let Some(owner) = recipient {
            self.cash[owner] += amount_paid;
        }
        if amount_paid < amount {
            self.out[payer] = true;
            for h in &mut self.lots {
                if h.owner == Some(payer) {
                    *h = Holding::default();
                }
            }
            self.note = format!("P{} out", payer + 1);
        }
    }
    fn arrive(&mut self) {
        let i = self.pos[self.actor];
        self.phase = Phase::Summary;
        match MAP[i] {
            Start => self.note = "Port  +45".into(),
            Fair => {
                let reward = 20 + (next_random(&mut self.seed) % 31) as u32;
                self.cash[self.actor] += reward;
                self.note = format!("Fair  +{reward}");
            }
            Tax => {
                self.note = "Fee  -35".into();
                self.pay(35, None);
            }
            Shop(_, price) => {
                let h = self.lots[i];
                match h.owner {
                    Some(owner) if owner != self.actor => {
                        let rent = (price / 4) * (1 + h.level);
                        self.note = format!("Rent  {rent}  > P{}", owner + 1);
                        self.pay(rent, Some(owner));
                    }
                    _ => {
                        let cost = if h.owner.is_some() { price / 2 } else { price };
                        if h.level < 2 && self.cash[self.actor] >= cost {
                            self.phase = Phase::Offer;
                            self.note = format!(
                                "{}  {cost}",
                                if h.owner.is_some() { "Upgrade" } else { "Buy" }
                            );
                        } else {
                            self.note = "Market visit".into();
                        }
                    }
                }
            }
        }
        if self.out[self.actor] {
            self.next();
        } else {
            self.sync();
        }
    }
    fn buy(&mut self) {
        let i = self.pos[self.actor];
        let Shop(_, price) = MAP[i] else { return };
        let h = &mut self.lots[i];
        let cost = if h.owner == Some(self.actor) {
            price / 2
        } else {
            price
        };
        if self.cash[self.actor] < cost || h.level >= 2 || h.owner.is_some_and(|p| p != self.actor)
        {
            return;
        }
        self.cash[self.actor] -= cost;
        if h.owner.is_some() {
            h.level += 1;
        } else {
            h.owner = Some(self.actor);
        }
        self.r.cues.push(Fx::Pickup);
        self.next();
    }
    fn action(&mut self, buy: bool) {
        match self.phase {
            Phase::Roll if buy => {
                self.die = next_random(&mut self.seed) % 6 + 1;
                self.left = self.die;
                self.timer = 0.;
                self.phase = Phase::Travel;
                self.r.cues.push(Fx::Tick);
            }
            Phase::Offer => {
                if buy {
                    self.buy()
                } else {
                    self.next()
                }
            }
            Phase::Summary if buy => self.next(),
            _ => {}
        }
    }
    fn tile(i: usize) -> Vec2 {
        let (x, y) = match i {
            0..=4 => (i, 0),
            5..=9 => (5, i - 5),
            10..=14 => (15 - i, 5),
            _ => (0, 20 - i),
        };
        vec2(112. + x as f32 * 80., 32. + y as f32 * 80.)
    }
    fn buttons() -> [Rect; 2] {
        [
            Rect::new(643., 388., 225., 53.),
            Rect::new(643., 453., 225., 47.),
        ]
    }
}
impl MiniGame for Market {
    fn init(&mut self, n: usize, c: Config) {
        *self = Self {
            r: Round::new(n),
            cash: [280; 4],
            seed: c.seed,
            ..Default::default()
        };
        self.sync();
    }
    fn round(&self) -> &Round {
        &self.r
    }
    fn round_mut(&mut self) -> &mut Round {
        &mut self.r
    }
    fn handle_input(&mut self, f: &[PlayerFrame]) {
        self.frame = f[self.actor];
    }
    fn pointer(&mut self, p: Vec2) {
        for (i, b) in Self::buttons().iter().enumerate() {
            if b.contains(p) {
                self.action(i == 0);
                break;
            }
        }
    }
    fn update(&mut self, dt: f32) {
        if !self.r.running() {
            return;
        }
        if self.phase == Phase::Travel {
            self.timer += dt * 7.5;
            while self.timer >= 1. && self.left > 0 {
                self.timer -= 1.;
                self.pos[self.actor] = (self.pos[self.actor] + 1) % 20;
                if self.pos[self.actor] == 0 {
                    self.cash[self.actor] += 45;
                }
                self.left -= 1;
                if self.left == 0 {
                    self.arrive();
                    break;
                }
            }
        } else if self.frame.pressed[4] {
            self.action(true)
        } else if self.frame.pressed[5] {
            self.action(false)
        }
    }
    fn render(&self) {
        bg(0x19343a);
        for (i, lot) in MAP.iter().enumerate() {
            let p = Self::tile(i);
            let (name, tint) = match lot {
                Start => ("PORT", 0xa6d4bc),
                Fair => ("FAIR", 0xcfb2d9),
                Tax => ("FEE", 0xf1ad93),
                Shop(s, _) => (*s, 0xe7cba0),
            };
            draw_rectangle(p.x, p.y, 76., 76., Color::from_hex(tint));
            caption(name, p.x + 6., p.y + 25., 21., Color::from_hex(0x233736));
            if let Shop(_, price) = lot {
                let h = self.lots[i];
                if let Some(o) = h.owner {
                    draw_rectangle(p.x + 2., p.y + 31., 72., 8., super::color(o));
                    caption(
                        &format!("P{} +{}", o + 1, h.level),
                        p.x + 5.,
                        p.y + 56.,
                        17.,
                        BLACK,
                    );
                } else {
                    caption(&price.to_string(), p.x + 6., p.y + 49., 17., DARKGRAY);
                }
            }
        }
        for i in 0..self.r.score.len() {
            if self.out[i] {
                continue;
            }
            let mut p = Self::tile(self.pos[i]);
            if self.phase == Phase::Travel && i == self.actor {
                p = p.lerp(Self::tile((self.pos[i] + 1) % 20), self.timer.clamp(0., 1.));
            }
            circle(p.x + 10. + i as f32 * 18., p.y + 66., 7., super::color(i));
        }
        caption("PHO HOI", 245., 198., 40., Color::from_hex(0xffdc9c));
        caption(
            &format!("P{}   {}/12", self.actor + 1, self.turns[self.actor] + 1),
            247.,
            247.,
            28.,
            super::color(self.actor),
        );
        caption(&format!("Die  [ {} ]", self.die), 246., 289., 26., WHITE);
        caption(&self.note, 208., 349., 21., LIGHTGRAY);
        caption("MARKET", 644., 72., 32., WHITE);
        for i in 0..self.r.score.len() {
            caption(
                &if self.out[i] {
                    format!("P{}   OUT", i + 1)
                } else {
                    format!("P{}   $ {}", i + 1, self.cash[i])
                },
                647.,
                126. + 44. * i as f32,
                25.,
                super::color(i),
            );
        }
        let btn = Self::buttons();
        let action = match self.phase {
            Phase::Roll => "A   Roll",
            Phase::Travel => "...",
            Phase::Offer => "A   Confirm",
            Phase::Summary => "A   Next",
        };
        for (i, text) in [action, "B   Pass"].iter().enumerate() {
            if i == 1 && self.phase != Phase::Offer {
                continue;
            }
            let b = btn[i];
            draw_rectangle(b.x, b.y, b.w, b.h, Color::from_hex(0x436960));
            caption(text, b.x + 18., b.y + 34., 25., WHITE);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn buying_upgrading_paying_rent_and_bankruptcy() {
        let mut g = Market::default();
        g.init(2, Config { seed: 3 });
        g.pos[0] = 1;
        g.arrive();
        g.buy();
        assert_eq!(g.lots[1].owner, Some(0));
        assert_eq!(g.cash[0], 210);
        g.actor = 0;
        g.arrive();
        g.buy();
        assert_eq!(g.lots[1].level, 1);
        g.pos[1] = 1;
        g.cash[1] = 7;
        g.arrive();
        assert!(g.out[1]);
        assert_eq!(g.cash[0], 182);
        assert_eq!(g.r.result, ResultState::Winner(0));
    }
    #[test]
    fn timed_game_can_draw() {
        let mut g = Market::default();
        g.init(2, Config { seed: 3 });
        g.turns = [12, 11, 0, 0];
        g.actor = 1;
        g.next();
        assert_eq!(g.r.result, ResultState::Draw);
    }
}
