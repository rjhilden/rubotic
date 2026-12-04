//! Module for representing a chess game independent of how it is used

use std::num::NonZeroU8;

#[derive(Debug)]
pub struct Game {
    pub board: Box<[Option<Piece>; 64]>,
    pub moves: Vec<Move>,
    pub player: Player,
    pub to_move: Player,
}

impl Game {
    pub fn new(player: Player) -> Self {
        let mut new = Self {
            board: Box::new([const { None }; 64]),
            moves: Vec::new(),
            player,
            to_move: Player::White,
        };
        new.reset();
        new
    }

    /// Reset the game to the starting state
    pub fn reset(&mut self) {
        self.moves.clear();

        // reset all pieces to None
        for square in self.board.each_mut() {
            *square = None;
        }

        const STARTING_PIECE_ORDER: [PieceKind; 8] = [
            PieceKind::Rook,
            PieceKind::Knight,
            PieceKind::Bishop,
            PieceKind::Queen,
            PieceKind::King,
            PieceKind::Bishop,
            PieceKind::Knight,
            PieceKind::Rook,
        ];

        for file in 0..8 {
            // set up major pieces
            self.board[coords_to_index(0, file)] = Some(Piece {
                owner: Player::White,
                kind: STARTING_PIECE_ORDER[file as usize],
            });
            self.board[coords_to_index(7, file)] = Some(Piece {
                owner: Player::Black,
                kind: STARTING_PIECE_ORDER[file as usize],
            });

            // set up pawns
            self.board[coords_to_index(1, file)] =
                Some(Piece { owner: Player::White, kind: PieceKind::Pawn });
            self.board[coords_to_index(6, file)] =
                Some(Piece { owner: Player::Black, kind: PieceKind::Pawn });
        }
    }

    pub fn make_move_assume_legal(&mut self, mov: Move) {
        let from_index = mov.from.to_index();
        let moved_piece = self.board[from_index].clone();
        self.board[from_index] = None;
        self.board[mov.to.to_index()] = moved_piece.clone();

        self.moves.push(mov);
        self.to_move = !self.to_move;
        if self.to_move == !self.player {
            self.make_opponent_move();
        }
    }

    /// Returns whether the move was made
    pub fn make_move_if_legal(&mut self, mov: Move) -> bool {
        if !self.is_move_legal(mov) {
            return false;
        }
        self.make_move_assume_legal(mov);
        true
    }

    fn make_opponent_move(&mut self) {
        let mov = self.all_legal_moves_for_player(!self.player);
        self.make_move_assume_legal(mov[0]);
    }

    fn is_opponent_piece_on_square(&self, player: Player, square: Square) -> bool {
        if let Some(diagonal_piece) = &self.board[square.to_index()]
            && diagonal_piece.owner != player
        {
            return true;
        }
        false
    }

    // TODO: maybe this should be an iterator so they can be filtered for legality with fewer allocations
    /// Gets all potential moves for a piece, they need to be checked for legality.
    fn potential_moves(&self, from: Square) -> Vec<Move> {
        let mut moves = Vec::new();
        let Some(piece) = &self.board[from.to_index()] else {
            return moves;
        };

        let (from_rank, from_file) = (from.rank(), from.file());
        match (piece.owner, piece.kind) {
            (Player::White, PieceKind::King) => todo!(),
            (Player::White, PieceKind::Queen) => todo!(),
            (Player::White, PieceKind::Rook) => todo!(),
            (Player::White, PieceKind::Bishop) => todo!(),
            (Player::White, PieceKind::Knight) => todo!(),
            (Player::White, PieceKind::Pawn) => {
                if from_rank == 1 {
                    moves.push(Move { from, to: Square::new(3, from_file) });
                }
                moves.push(Move { from, to: Square::new(2, from_file) });

                if from_file > 0
                    && self.is_opponent_piece_on_square(
                        piece.owner,
                        Square::new(from_rank + 1, from_file - 1),
                    )
                {
                    moves.push(Move { from, to: Square::new(from_rank + 1, from_file - 1) });
                }
                if from_file < 7
                    && self.is_opponent_piece_on_square(
                        piece.owner,
                        Square::new(from_rank + 1, from_file + 1),
                    )
                {
                    moves.push(Move { from, to: Square::new(from_rank + 1, from_file + 1) });
                }

                // TODO: en passant
            }
            (Player::Black, PieceKind::King) => todo!(),
            (Player::Black, PieceKind::Queen) => todo!(),
            (Player::Black, PieceKind::Rook) => todo!(),
            (Player::Black, PieceKind::Bishop) => todo!(),
            (Player::Black, PieceKind::Knight) => todo!(),
            (Player::Black, PieceKind::Pawn) => {
                if from.rank() == 6 {
                    moves.push(Move { from, to: Square::new(4, from.file()) });
                }
                moves.push(Move { from, to: Square::new(5, from.file()) });
            }
        }

        moves
    }

    fn is_move_legal(&self, mov: Move) -> bool {
        // TODO: implement
        _ = mov;
        true
    }

    /// Return all legal moves for the piece on a given square
    pub fn legal_moves(&self, from: Square) -> Vec<Move> {
        // TODO: bad algorithm, unnecessary allocations
        let mut moves = self.potential_moves(from);
        let mut to_remove = Vec::new();
        for (i, mov) in moves.iter().enumerate() {
            if !self.is_move_legal(*mov) {
                to_remove.push(i);
            }
        }

        for i in to_remove.into_iter().rev() {
            moves.swap_remove(i);
        }
        moves
    }

    fn all_legal_moves_for_player(&self, player: Player) -> Vec<Move> {
        // TODO: remove hack for opponent moves
        if player == self.player {
            let mut moves = Vec::new();
            self.piece_iter(player)
                .for_each(|(_, square)| moves.append(&mut self.legal_moves(square)));
            moves
        } else {
            vec![Move { from: Square::new(1, 2), to: Square::new(3, 4) }]
        }
    }

    fn piece_iter(&self, player: Player) -> PieceIterator<'_> {
        PieceIterator { player, board: &self.board, index: 0 }
    }
}

struct PieceIterator<'a> {
    player: Player,
    board: &'a [Option<Piece>; 64],
    index: usize,
}

impl<'a> Iterator for PieceIterator<'a> {
    type Item = (Piece, Square);
    fn next(&mut self) -> Option<Self::Item> {
        while self.index < 64 {
            if let Some(piece) = &self.board[self.index]
                && piece.owner == self.player
            {
                // SAFETY: Square::from_index returns None iff index > 64, which cannot be the
                // value of self.index due to the while loop bounds
                return Some((piece.clone(), unsafe {
                    Square::from_index(self.index).unwrap_unchecked()
                }));
            }
            self.index += 1;
        }
        None
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Piece {
    pub owner: Player,
    pub kind: PieceKind,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Player {
    White,
    Black,
}

impl std::ops::Not for Player {
    type Output = Player;
    fn not(self) -> Self::Output {
        match self {
            Player::White => Player::Black,
            Player::Black => Player::White,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum PieceKind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Move {
    pub from: Square,
    pub to: Square,
}

/// Represents a square on the board as (0-indexed) rank + file packed into a u8
// This type wraps NonZeroU8 to allow the optimization of Option<Square> not
// having any size overhead.
//
// The layout is as follows:
//   0b1000_1000
//      ^^^  ^^^
//     rank  file
//
// where the leading 1 in each nibble is completely unused, only set to keep the value nonzero
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
#[repr(transparent)]
pub struct Square(NonZeroU8);

impl Square {
    /// Create a new Square from (0-indexed) rank and file
    pub fn new(rank: u8, file: u8) -> Self {
        let rank_masked = (0b0000_0111 & rank) << 4;
        let file_masked = 0b0000_0111 & file;
        const BASE_VAL: NonZeroU8 = NonZeroU8::new(0b1000_1000).expect("literal is non-zero");
        Square(BASE_VAL | rank_masked | file_masked)
    }

    pub fn from_index(index: usize) -> Option<Self> {
        (index <= 64).then(|| Square::new(index as u8 / 8, index as u8 % 8))
    }

    /// Create a new Square from its name, e.g. "e4"
    pub fn from_name(name: &str) -> Option<Self> {
        if name.len() != 2 {
            return None;
        }

        let mut maybe_index = None;
        // lookup can be much faster than linear but this is fine for now
        for (i, square_name) in SQUARE_NAMES.iter().enumerate() {
            if name == *square_name {
                maybe_index = Some(i as u8);
                break;
            }
        }

        let index = maybe_index?;
        Some(Square::new(index / 8, index % 8))
    }

    #[inline(always)]
    pub fn rank(self) -> u8 {
        (self.0.get() & 0b0111_0000) >> 4
    }

    #[inline(always)]
    pub fn file(self) -> u8 {
        self.0.get() & 0b0000_0111
    }

    #[inline(always)]
    pub fn to_index(self) -> usize {
        coords_to_index(self.rank(), self.file())
    }

    pub fn name(self) -> &'static str {
        SQUARE_NAMES[self.to_index()]
    }
}

impl Default for Square {
    fn default() -> Self {
        Square::new(0, 0)
    }
}

impl std::fmt::Display for Square {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name())
    }
}

/// Convert the given (0-based) rank and file to an index into the game board array
#[inline(always)]
pub fn coords_to_index(rank: u8, file: u8) -> usize {
    rank as usize * 8 + file as usize
}

#[rustfmt::skip]
static SQUARE_NAMES: [&str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];
