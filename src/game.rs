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

    pub fn reset(self: &mut Self) {
        self.moves.clear();

        // reset all to None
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
                kind: STARTING_PIECE_ORDER[file as usize].clone(),
            });
            self.board[coords_to_index(7, file)] = Some(Piece {
                owner: Player::Black,
                kind: STARTING_PIECE_ORDER[file as usize].clone(),
            });

            // set up pawns
            self.board[coords_to_index(1, file)] =
                Some(Piece { owner: Player::White, kind: PieceKind::Pawn });
            self.board[coords_to_index(6, file)] =
                Some(Piece { owner: Player::Black, kind: PieceKind::Pawn });
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Piece {
    pub owner: Player,
    pub kind: PieceKind,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum Player {
    White,
    Black,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub enum PieceKind {
    King,
    Queen,
    Rook,
    Bishop,
    Knight,
    Pawn,
}

#[derive(Debug, PartialEq, Eq, Clone)]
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

    #[inline(always)]
    pub fn rank(self: Square) -> u8 {
        (self.0.get() & 0b0111_0000) >> 4
    }

    #[inline(always)]
    pub fn file(self: Square) -> u8 {
        self.0.get() & 0b0000_0111
    }

    #[inline(always)]
    pub fn to_index(self: Square) -> usize {
        coords_to_index(self.rank(), self.file())
    }

    pub fn name(self: Square) -> &'static str {
        SQUARE_NAMES[self.to_index()]
    }
}

impl Default for Square {
    fn default() -> Self {
        Square::new(0, 0)
    }
}

/// Convert the given (0-based) rank and file to an index into the game board array
#[inline(always)]
pub fn coords_to_index(rank: u8, file: u8) -> usize {
    rank as usize * 8 + file as usize
}

#[rustfmt::skip]
static SQUARE_NAMES: [&'static str; 64] = [
    "a1", "b1", "c1", "d1", "e1", "f1", "g1", "h1",
    "a2", "b2", "c2", "d2", "e2", "f2", "g2", "h2",
    "a3", "b3", "c3", "d3", "e3", "f3", "g3", "h3",
    "a4", "b4", "c4", "d4", "e4", "f4", "g4", "h4",
    "a5", "b5", "c5", "d5", "e5", "f5", "g5", "h5",
    "a6", "b6", "c6", "d6", "e6", "f6", "g6", "h6",
    "a7", "b7", "c7", "d7", "e7", "f7", "g7", "h7",
    "a8", "b8", "c8", "d8", "e8", "f8", "g8", "h8",
];
