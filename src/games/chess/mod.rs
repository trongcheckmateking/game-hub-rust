//! Orthodox chess. Convert the engine's rook-square castling notation at the UI boundary.
use super::duel::{Duel, Position, Step};
use cozy_chess::{BitBoard, Board, Move, Piece, Square};
pub type Chess = Duel<ChessBoard>;
#[derive(Default)]
pub struct ChessBoard {
    board: Board,
    history: Vec<Board>,
}
const PROMOTIONS: [Piece; 4] = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];
fn square(i: usize) -> Square {
    Square::index(i ^ 56)
}
fn view(s: Square) -> usize {
    s as usize ^ 56
}
impl ChessBoard {
    fn display(&self, m: Move) -> Step {
        let from = view(m.from);
        let mut to = view(m.to);
        if self.board.piece_on(m.from) == Some(Piece::King)
            && self.board.color_on(m.to) == Some(self.board.side_to_move())
        {
            to = from / 8 * 8 + if to > from { 6 } else { 2 };
        }
        Step {
            from,
            to,
            choice: m
                .promotion
                .and_then(|p| PROMOTIONS.iter().position(|v| *v == p))
                .map_or(0, |i| i as u8 + 1),
        }
    }
    fn insufficient(&self) -> bool {
        let board = &self.board;
        if [Piece::Pawn, Piece::Queen, Piece::Rook]
            .iter()
            .any(|&p| board.pieces(p) != BitBoard::EMPTY)
        {
            return false;
        }
        let minor = board.pieces(Piece::Knight) | board.pieces(Piece::Bishop);
        if minor.len() <= 1 {
            return true;
        }
        if board.pieces(Piece::Knight) != BitBoard::EMPTY {
            return false;
        }
        let mut colors = 0u8;
        for s in minor {
            let i = s as usize;
            colors |= 1 << ((i / 8 + i % 8) % 2);
        }
        colors != 3
    }
}
impl Position for ChessBoard {
    const WIDTH: usize = 8;
    const HEIGHT: usize = 8;
    const RIVER: bool = false;
    fn actor(&self) -> usize {
        self.board.side_to_move() as usize
    }
    fn stone(&self, at: usize) -> Option<(usize, usize)> {
        let s = square(at);
        Some((
            self.board.color_on(s)? as usize,
            self.board.piece_on(s)? as usize,
        ))
    }
    fn legal(&self) -> Vec<Step> {
        let mut result = Vec::with_capacity(40);
        self.board.generate_moves(|set| {
            result.extend(set.into_iter().map(|m| self.display(m)));
            false
        });
        result
    }
    fn apply(&mut self, m: Step) {
        let from = square(m.from);
        let mut to = square(m.to);
        let king = self.board.piece_on(from) == Some(Piece::King);
        if king && m.to.abs_diff(m.from) == 2 && m.to / 8 == m.from / 8 {
            to = square(m.from / 8 * 8 + if m.to > m.from { 7 } else { 0 });
        }
        if self.history.is_empty() {
            self.history.push(self.board.clone());
        }
        self.board.play(Move {
            from,
            to,
            promotion: m.choice.checked_sub(1).map(|n| PROMOTIONS[n as usize]),
        });
        if self.board.halfmove_clock() == 0 {
            self.history.clear();
        }
        self.history.push(self.board.clone());
    }
    fn check(&self) -> bool {
        self.board.checkers() != BitBoard::EMPTY
    }
    fn draw(&self) -> bool {
        self.board.halfmove_clock() >= 100
            || self.insufficient()
            || self
                .history
                .iter()
                .filter(|p| p.same_position(&self.board))
                .take(3)
                .count()
                == 3
    }
    fn weight(&self, at: usize) -> i32 {
        self.stone(at).map_or(0, |(_, p)| [1, 3, 3, 5, 9, 0][p])
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn board(fen: &str) -> ChessBoard {
        ChessBoard {
            board: fen.parse().unwrap(),
            history: vec![],
        }
    }
    #[test]
    fn castles_using_king_destination_and_rejects_attacked_transit() {
        let mut game = board("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let m = Step::new(60, 62);
        assert!(game.legal().contains(&m));
        game.apply(m);
        assert_eq!(game.stone(61), Some((0, Piece::Rook as usize)));
        assert!(!board("4kr2/8/8/8/8/8/8/4K2R w K - 0 1")
            .legal()
            .contains(&m));
    }
    #[test]
    fn all_promotion_choices_and_en_passant() {
        let mut g = board("7k/P7/8/8/8/8/8/7K w - - 0 1");
        assert_eq!(
            g.legal()
                .iter()
                .filter(|m| m.from == 8 && m.to == 0)
                .count(),
            4
        );
        g.apply(Step {
            from: 8,
            to: 0,
            choice: 4,
        });
        assert_eq!(g.stone(0).unwrap().1, Piece::Knight as usize);
        let mut ep = board("7k/8/8/3pP3/8/8/8/7K w - d6 0 2");
        let mv = Step::new(28, 19);
        assert!(ep.legal().contains(&mv));
        ep.apply(mv);
        assert!(ep.stone(27).is_none());
    }
    #[test]
    fn mate_stalemate_and_threefold() {
        let a = board("7k/6Q1/5K2/8/8/8/8/8 b - - 0 1");
        assert!(a.check() && a.legal().is_empty());
        let b = board("7k/5Q2/6K1/8/8/8/8/8 b - - 0 1");
        assert!(!b.check() && b.legal().is_empty());
        let mut g = ChessBoard::default();
        for _ in 0..2 {
            for (a, b) in [(62, 45), (6, 21), (45, 62), (21, 6)] {
                g.apply(Step::new(a, b));
            }
        }
        assert!(g.draw());
    }
}
