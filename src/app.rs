//! Module for all raylib-layer interaction with chess games

use raylib::{
    RaylibHandle, RaylibThread,
    color::Color,
    drawing::{RaylibDraw, RaylibDrawHandle},
    ffi::{KeyboardKey, MouseButton, MouseCursor, Rectangle, TextureFilter, Vector2},
    texture::{RaylibTexture2D, Texture2D},
};

use crate::game::*;

pub enum TextureKind {
    WhiteKing,
    WhiteQueen,
    WhiteRook,
    WhiteBishop,
    WhiteKnight,
    WhitePawn,
    BlackKing,
    BlackQueen,
    BlackRook,
    BlackBishop,
    BlackKnight,
    BlackPawn,
    LightSquare,
    DarkSquare,
}
// The order these paths are declared in must match the order of enum variants in TextureKind
const TEXTURE_PATHS: [&str; NUM_TEXTURES] = [
    "assets/w_king.png",
    "assets/w_queen.png",
    "assets/w_rook.png",
    "assets/w_bishop.png",
    "assets/w_knight.png",
    "assets/w_pawn.png",
    "assets/b_king.png",
    "assets/b_queen.png",
    "assets/b_rook.png",
    "assets/b_bishop.png",
    "assets/b_knight.png",
    "assets/b_pawn.png",
    "assets/square_brown_light.png",
    "assets/square_brown_dark.png",
];
const NUM_TEXTURES: usize = 14;
// below is nightly only, i'll manually track the number until i possibly decide to go to nightly
// const NUM_TEXTURES: usize = std::mem::variant_count::<TextureKind>();

#[derive(Debug)]
pub struct TextureArray(Box<[Texture2D; NUM_TEXTURES]>);

impl std::ops::Index<TextureKind> for TextureArray {
    type Output = Texture2D;
    fn index(&self, index: TextureKind) -> &Self::Output {
        &self.0[index as usize]
    }
}

#[derive(Debug)]
pub struct App {
    textures: TextureArray,
    square_width: f32,
    board_offset: (f32, f32),
    game: Game,
    perspective: Player,
    // TODO: need to save computed moves so they are not recomputed every frame
    selected_piece: Option<Square>,
}

impl App {
    pub fn new(rl: &mut RaylibHandle, rl_thread: &RaylibThread) -> Self {
        let mut new = Self {
            textures: App::load_textures(rl, rl_thread),
            square_width: 0.,
            board_offset: (0., 0.),
            game: Game::new(Player::White),
            perspective: Player::White,
            selected_piece: None,
        };
        new.window_resized(rl);
        new
    }

    pub fn handle_input(&mut self, rl: &RaylibHandle) {
        if rl.is_window_resized() {
            self.window_resized(rl);
        }

        // TODO: for testing, remove later
        if rl.is_key_pressed(KeyboardKey::KEY_SPACE) {
            self.perspective = !self.perspective;
            println!("perspective: {:?}", self.perspective);
        }

        if self.game.to_move != self.game.player {
            return;
        }

        // TODO: for testing, remove later
        if rl.is_key_pressed(KeyboardKey::KEY_ENTER) {
            self.game.make_move_assume_legal(Move {
                from: Square::from_name("e2").unwrap(),
                to: Square::from_name("e4").unwrap(),
            });
            println!("moves: {:?}", self.game.moves)
        }

        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT) {
            self.selected_piece = None;
        }

        let Vector2 { x: mouse_x, y: mouse_y } = rl.get_mouse_position();
        if let Some(square) = self.screen_to_coords(mouse_x, mouse_y) {
            if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
                println!("clicked on {}", square.name());

                if let Some(piece) = &self.game.board[square.to_index()]
                    && piece.owner == self.game.player
                {
                    self.selected_piece = Some(square);
                }
            }

            // NOTE: this code changes the cursor when hovering a movable piece, but running
            //       through WSL it is extremely slow and causes weird freezes, so it is disabled
            //       for now
            // if let Some(piece) = &self.game.board[square.to_index()] {
            //     if piece.owner == self.game.player {
            //         rl.set_mouse_cursor(MouseCursor::MOUSE_CURSOR_POINTING_HAND);
            //     } else {
            //         rl.set_mouse_cursor(MouseCursor::MOUSE_CURSOR_DEFAULT);
            //     }
            // }
        }
    }

    /// Callback for whenever the window is resized
    fn window_resized(&mut self, rl: &RaylibHandle) {
        let width = rl.get_screen_width();
        let height = rl.get_screen_height();
        if width <= height {
            self.board_offset.0 = 0.;
            self.board_offset.1 = (height - width) as f32 / 2.;
            self.square_width = (width as f32) / 8.;
        } else {
            self.board_offset.0 = (width - height) as f32 / 2.;
            self.board_offset.1 = 0.;
            self.square_width = (height as f32) / 8.;
        }
    }

    /// Convert the given (0-indexed) rank and file into screen pixel coordinates
    fn coords_to_screen(&self, rank: u8, file: u8) -> (f32, f32) {
        let (offset_rank, offset_file) = match self.perspective {
            Player::White => (7 - rank, file),
            Player::Black => (rank, 7 - file),
        };

        let x = offset_file as f32 * self.square_width + self.board_offset.0;
        let y = offset_rank as f32 * self.square_width + self.board_offset.1;
        (x, y)
    }

    fn screen_to_coords(&self, x: f32, y: f32) -> Option<Square> {
        if x < self.board_offset.0 || x > self.board_offset.0 + self.square_width * 8. {
            return None;
        }
        if y < self.board_offset.1 || y > self.board_offset.1 + self.square_width * 8. {
            return None;
        }

        let y = self.board_offset.1 * 2. + self.square_width * 8. - y;
        let rank = ((y - self.board_offset.1) / self.square_width) as u32 % 8;
        let file = ((x - self.board_offset.0) / self.square_width) as u32 % 8;
        let (offset_rank, offset_file) = match self.perspective {
            Player::White => (rank, file),
            Player::Black => (7 - rank, 7 - file),
        };

        Some(Square::new(offset_rank as u8, offset_file as u8))
    }

    /// Render the entire frame onto the given canvas
    pub fn render(&self, canvas: &mut RaylibDrawHandle) {
        self.render_board(canvas);
        self.render_pieces(canvas);
        self.render_moves_for_selected(canvas);
    }

    /// Render the background board squares onto the given canvas
    fn render_board(&self, canvas: &mut RaylibDrawHandle) {
        let light_tex = &self.textures[TextureKind::LightSquare];
        let dark_tex = &self.textures[TextureKind::DarkSquare];

        let w = self.square_width;
        let src = Rectangle { x: 0., y: 0., width: w, height: w };
        const ROT_ORIGIN: Vector2 = Vector2 { x: 0., y: 0. };
        const ROT_ANGLE: f32 = 0.;

        let mut is_light = true;
        for rank in 0..8u8 {
            is_light = !is_light;

            for file in 0..8u8 {
                is_light = !is_light;

                let texture = match is_light {
                    true => light_tex,
                    false => dark_tex,
                };

                let (x, y) = self.coords_to_screen(rank, file);
                let dst = Rectangle { x, y, width: w, height: w };
                canvas.draw_texture_pro(texture, src, dst, ROT_ORIGIN, ROT_ANGLE, Color::WHITE);
            }
        }

        // highlight squares for the last move played
        if let Some(last_move) = self.game.moves.last() {
            for mov in [last_move.from, last_move.to] {
                let (x, y) = self.coords_to_screen(mov.rank(), mov.file());
                let dst = Rectangle { x, y, width: w, height: w };
                canvas.draw_rectangle_pro(dst, ROT_ORIGIN, ROT_ANGLE, Color::SKYBLUE);
            }
        }
    }

    /// Render all the pieces onto the given canvas
    fn render_pieces(&self, canvas: &mut RaylibDrawHandle) {
        const ROT_ORIGIN: Vector2 = Vector2 { x: 0., y: 0. };
        const ROT_ANGLE: f32 = 0.;

        for rank in 0..8u8 {
            for file in 0..8u8 {
                if let Some(piece) = &self.game.board[coords_to_index(rank, file)] {
                    let texture = &self.textures[piece.texture_kind()];
                    let src = Rectangle {
                        x: 0.,
                        y: 0.,
                        width: texture.width as f32,
                        height: texture.height as f32,
                    };
                    let (x, y) = self.coords_to_screen(rank, file);
                    let dst =
                        Rectangle { x, y, width: self.square_width, height: self.square_width };

                    canvas.draw_texture_pro(texture, src, dst, ROT_ORIGIN, ROT_ANGLE, Color::WHITE);
                }
            }
        }
    }

    /// Render the legal moves for the selected piece
    fn render_moves_for_selected(&self, canvas: &mut RaylibDrawHandle) {
        let Some(selected) = self.selected_piece else {
            return;
        };

        // TODO: we should not be computing the moves here, they should be stored
        for mov in self.game.legal_moves(selected) {
            let (x, y) = self.coords_to_screen(mov.to.rank(), mov.to.file());
            // TODO: big ugly red circle needs to go soon
            canvas.draw_circle(
                (x + self.square_width / 2.) as i32,
                (y + self.square_width / 2.) as i32,
                25.,
                Color::RED,
            );
        }
    }

    /// Panics if texture fails to load for now
    fn load_textures(rl: &mut RaylibHandle, rl_thread: &RaylibThread) -> TextureArray {
        let mut textures = Vec::with_capacity(NUM_TEXTURES);
        for path in TEXTURE_PATHS {
            let mut texture = rl.load_texture(rl_thread, path).expect("texture to load");
            texture.gen_texture_mipmaps();
            texture.set_texture_filter(rl_thread, TextureFilter::TEXTURE_FILTER_TRILINEAR);
            textures.push(texture);
        }

        let slice: Box<[Texture2D; 14]> = textures.try_into().expect("");
        TextureArray(slice)
    }
}

impl Piece {
    pub fn texture_kind(&self) -> TextureKind {
        match (&self.owner, &self.kind) {
            (Player::White, PieceKind::King) => TextureKind::WhiteKing,
            (Player::White, PieceKind::Queen) => TextureKind::WhiteQueen,
            (Player::White, PieceKind::Rook) => TextureKind::WhiteRook,
            (Player::White, PieceKind::Bishop) => TextureKind::WhiteBishop,
            (Player::White, PieceKind::Knight) => TextureKind::WhiteKnight,
            (Player::White, PieceKind::Pawn) => TextureKind::WhitePawn,
            (Player::Black, PieceKind::King) => TextureKind::BlackKing,
            (Player::Black, PieceKind::Queen) => TextureKind::BlackQueen,
            (Player::Black, PieceKind::Rook) => TextureKind::BlackRook,
            (Player::Black, PieceKind::Bishop) => TextureKind::BlackBishop,
            (Player::Black, PieceKind::Knight) => TextureKind::BlackKnight,
            (Player::Black, PieceKind::Pawn) => TextureKind::BlackPawn,
        }
    }
}
