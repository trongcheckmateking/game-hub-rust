use super::duel::{Duel, Position, Step};
pub type Xiangqi = Duel<RiverBoard>;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Man {
    General,
    Advisor,
    Elephant,
    Horse,
    Chariot,
    Cannon,
    Soldier,
}
use Man::*;
// A snapshot stores 90 two-byte squares, including empty squares.
type Army = [Option<(u8, Man)>; 90];
pub struct RiverBoard {
    cells: Army,
    actor: u8,
    history: Vec<(Army, u8)>,
}
impl Default for RiverBoard {
    fn default() -> Self {
        let mut cells = [None; 90];
        for owner in 0..2 {
            let at = |x: usize, y: usize| {
                if owner == 0 {
                    (9 - y) * 9 + x
                } else {
                    y * 9 + x
                }
            };
            for (i, p) in [
                Chariot, Horse, Elephant, Advisor, General, Advisor, Elephant, Horse, Chariot,
            ]
            .iter()
            .enumerate()
            {
                cells[at(i, 0)] = Some((owner, *p));
            }
            for x in [1, 7] {
                cells[at(x, 2)] = Some((owner, Cannon));
            }
            for x in [0, 2, 4, 6, 8] {
                cells[at(x, 3)] = Some((owner, Soldier));
            }
        }
        Self {
            cells,
            actor: 0,
            history: vec![(cells, 0)],
        }
    }
}
impl RiverBoard {
    fn xy(i: usize) -> (i32, i32) {
        ((i % 9) as i32, (i / 9) as i32)
    }
    fn reaches(b: &Army, from: usize, to: usize) -> bool {
        let Some((owner, kind)) = b[from] else {
            return false;
        };
        if from == to || b[to].is_some_and(|(p, _)| p == owner) {
            return false;
        }
        let (x, y) = Self::xy(from);
        let (tx, ty) = Self::xy(to);
        let (dx, dy) = (tx - x, ty - y);
        let (ax, ay) = (dx.abs(), dy.abs());
        let at = |x: i32, y: i32| b[(y * 9 + x) as usize];
        let palace = (3..=5).contains(&tx) && if owner == 0 { ty >= 7 } else { ty <= 2 };
        let screens = || {
            let len = ax.max(ay);
            (1..len)
                .filter(|&i| at(x + i * dx.signum(), y + i * dy.signum()).is_some())
                .count()
        };
        match kind {
            General => {
                palace && ax + ay == 1
                    || dx == 0 && b[to] == Some((1 - owner, General)) && screens() == 0
            }
            Advisor => palace && ax == 1 && ay == 1,
            Elephant => {
                ax == 2
                    && ay == 2
                    && (if owner == 0 { ty >= 5 } else { ty <= 4 })
                    && at(x + dx / 2, y + dy / 2).is_none()
            }
            Horse => {
                (ax == 2 && ay == 1 || ax == 1 && ay == 2) && at(x + dx / 2, y + dy / 2).is_none()
            }
            Chariot => (dx == 0 || dy == 0) && screens() == 0,
            Cannon => (dx == 0 || dy == 0) && screens() == usize::from(b[to].is_some()),
            Soldier => {
                dx == 0 && dy == if owner == 0 { -1 } else { 1 }
                    || ay == 0 && ax == 1 && (if owner == 0 { y <= 4 } else { y >= 5 })
            }
        }
    }
    fn general(&self) -> usize {
        self.cells
            .iter()
            .position(|m| *m == Some((self.actor, General)))
            .expect("general on board")
    }
    fn opponents(&self) -> u128 {
        self.cells.iter().enumerate().fold(0, |mask, (i, square)| {
            if square.is_some_and(|(owner, _)| owner != self.actor) {
                mask | (1u128 << i)
            } else {
                mask
            }
        })
    }
    fn attacked(b: &Army, general: usize, mut opponents: u128) -> bool {
        while opponents != 0 {
            let from = opponents.trailing_zeros() as usize;
            if Self::reaches(b, from, general) {
                return true;
            }
            opponents &= opponents - 1;
        }
        false
    }
}
impl Position for RiverBoard {
    const WIDTH: usize = 9;
    const HEIGHT: usize = 10;
    const RIVER: bool = true;
    fn actor(&self) -> usize {
        self.actor as usize
    }
    fn stone(&self, at: usize) -> Option<(usize, usize)> {
        self.cells[at].map(|(p, k)| (p as usize, k as usize))
    }
    fn legal(&self) -> Vec<Step> {
        let mut moves = Vec::with_capacity(48);
        let general = self.general();
        let opponents = self.opponents();
        let mut trial = self.cells;
        for (from, src) in self.cells.iter().enumerate() {
            if !src.is_some_and(|(p, _)| p == self.actor) {
                continue;
            }
            for to in 0..90 {
                if self.cells[to] == Some((1 - self.actor, General))
                    || !Self::reaches(&self.cells, from, to)
                {
                    continue;
                }
                let captured = trial[to];
                trial[to] = trial[from].take();
                let king = if from == general { to } else { general };
                if !Self::attacked(&trial, king, opponents & !(1u128 << to)) {
                    moves.push(Step::new(from, to));
                }
                trial[from] = trial[to];
                trial[to] = captured;
            }
        }
        moves
    }
    fn apply(&mut self, m: Step) {
        if self.cells[m.to].is_some()
            || (self.cells[m.from] == Some((self.actor, Soldier)) && m.from / 9 != m.to / 9)
        {
            self.history.clear();
        }
        self.cells[m.to] = self.cells[m.from].take();
        self.actor = 1 - self.actor;
        self.history.push((self.cells, self.actor));
    }
    fn check(&self) -> bool {
        Self::attacked(&self.cells, self.general(), self.opponents())
    }
    fn draw(&self) -> bool {
        self.history
            .iter()
            .filter(|(b, p)| *p == self.actor && b == &self.cells)
            .take(3)
            .count()
            == 3
            || self.history.len() > 120
    }
    fn weight(&self, at: usize) -> i32 {
        self.stone(at).map_or(0, |(_, k)| [0, 2, 2, 4, 9, 5, 1][k])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    // Reference search deliberately copies each candidate and scans every square.
    fn reference(board: &RiverBoard) -> Vec<Step> {
        let mut result = Vec::new();
        for from in 0..90 {
            if !board.cells[from].is_some_and(|(p, _)| p == board.actor) {
                continue;
            }
            for to in 0..90 {
                if board.cells[to] == Some((1 - board.actor, General))
                    || !RiverBoard::reaches(&board.cells, from, to)
                {
                    continue;
                }
                let mut cells = board.cells;
                cells[to] = cells[from].take();
                let king = cells
                    .iter()
                    .position(|v| *v == Some((board.actor, General)))
                    .unwrap();
                if !(0..90).any(|i| {
                    cells[i].is_some_and(|(p, _)| p != board.actor)
                        && RiverBoard::reaches(&cells, i, king)
                }) {
                    result.push(Step::new(from, to));
                }
            }
        }
        result
    }
    #[test]
    fn move_generation_agrees_with_reference_on_seeded_games() {
        use crate::core::game::next_random;
        for mut seed in [7, 31, 59, 97] {
            let mut board = RiverBoard::default();
            for _ in 0..80 {
                let moves = board.legal();
                assert_eq!(moves, reference(&board));
                if moves.is_empty() || board.draw() {
                    break;
                }
                board.apply(moves[next_random(&mut seed) % moves.len()]);
            }
        }
    }
    #[test]
    fn initial_position_has_44_legal_moves() {
        assert_eq!(RiverBoard::default().legal().len(), 44);
    }
    #[test]
    fn horse_leg_cannon_screen_and_elephant_eye() {
        let mut b = [None; 90];
        b[40] = Some((0, Horse));
        assert!(RiverBoard::reaches(&b, 40, 29));
        b[39] = Some((0, Soldier));
        assert!(!RiverBoard::reaches(&b, 40, 29));
        b[40] = Some((0, Cannon));
        b[36] = Some((1, Chariot));
        assert!(RiverBoard::reaches(&b, 40, 36));
        b[38] = Some((0, Advisor));
        assert!(!RiverBoard::reaches(&b, 40, 36));
        b[58] = Some((0, Elephant));
        b[48] = Some((0, Soldier));
        assert!(!RiverBoard::reaches(&b, 58, 38));
        assert!(!RiverBoard::reaches(&b, 58, 42));
    }
    #[test]
    fn cannot_expose_facing_generals() {
        let mut g = RiverBoard {
            cells: [None; 90],
            ..Default::default()
        };
        g.cells[85] = Some((0, General));
        g.cells[4] = Some((1, General));
        g.cells[49] = Some((0, Chariot));
        assert!(!g.legal().contains(&Step::new(49, 48)));
        assert!(g.legal().contains(&Step::new(49, 40)));
    }
}
