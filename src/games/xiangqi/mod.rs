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
type Army = [Option<(usize, Man)>; 90];
pub struct RiverBoard {
    cells: Army,
    actor: usize,
    history: Vec<(Army, usize)>,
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
    fn attacked(b: &Army, side: usize) -> bool {
        let king = b
            .iter()
            .position(|m| *m == Some((side, General)))
            .expect("general on board");
        b.iter()
            .enumerate()
            .any(|(i, m)| m.is_some_and(|(p, _)| p != side) && Self::reaches(b, i, king))
    }
}
impl Position for RiverBoard {
    const WIDTH: usize = 9;
    const HEIGHT: usize = 10;
    const RIVER: bool = true;
    fn actor(&self) -> usize {
        self.actor
    }
    fn stone(&self, at: usize) -> Option<(usize, usize)> {
        self.cells[at].map(|(p, k)| (p, k as usize))
    }
    fn legal(&self) -> Vec<Step> {
        let mut moves = Vec::with_capacity(48);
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
                let mut trial = self.cells;
                trial[to] = trial[from].take();
                if !Self::attacked(&trial, self.actor) {
                    moves.push(Step::new(from, to));
                }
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
        Self::attacked(&self.cells, self.actor)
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
        let mut g = RiverBoard::default();
        g.cells = [None; 90];
        g.cells[85] = Some((0, General));
        g.cells[4] = Some((1, General));
        g.cells[49] = Some((0, Chariot));
        assert!(!g.legal().contains(&Step::new(49, 48)));
        assert!(g.legal().contains(&Step::new(49, 40)));
    }
}
