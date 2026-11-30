//! Module for all raylib-layer interaction with chess games

use raylib::{
    RaylibHandle, RaylibThread,
    color::Color,
    drawing::{RaylibDraw, RaylibDrawHandle},
    ffi::{Rectangle, TextureFilter, Vector2},
    texture::{RaylibTexture2D, Texture2D},
};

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
}

impl App {
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread) -> Self {
        let mut new = Self {
            textures: App::load_textures(rl, thread),
            square_width: 0.,
            board_offset: (0., 0.),
        };
        new.window_resized(rl);
        new
    }

    pub fn handle_input(self: &mut Self, rl: &RaylibHandle) {
        if rl.is_window_resized() {
            self.window_resized(rl);
        }
    }

    fn window_resized(self: &mut Self, rl: &RaylibHandle) {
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

    pub fn coords_to_screen(self: &Self, row: u8, col: u8) -> (f32, f32) {
        let x = col as f32 * self.square_width + self.board_offset.0;
        let y = row as f32 * self.square_width + self.board_offset.1;
        (x, y)
    }

    pub fn render(self: &Self, canvas: &mut RaylibDrawHandle) {
        self.render_board(canvas);
    }

    fn render_board(self: &Self, canvas: &mut RaylibDrawHandle) {
        let light_tex = &self.textures[TextureKind::LightSquare];
        let dark_tex = &self.textures[TextureKind::DarkSquare];

        let mut is_light = true;
        for row in 0..8u8 {
            is_light = !is_light;
            for col in 0..8u8 {
                is_light = !is_light;

                let texture = match is_light {
                    true => light_tex,
                    false => dark_tex,
                };

                let w = self.square_width;
                let (x, y) = self.coords_to_screen(row, col);

                let src = Rectangle { x: 0., y: 0., width: w, height: w };
                let dst = Rectangle { x, y, width: w, height: w };
                canvas.draw_texture_pro(texture, src, dst, Vector2::default(), 0., Color::WHITE);
            }
        }
    }

    /// Panics if texture fails to load for now
    fn load_textures(rl: &mut RaylibHandle, thread: &RaylibThread) -> TextureArray {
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

        let mut textures = Vec::with_capacity(NUM_TEXTURES);
        for path in TEXTURE_PATHS {
            let mut texture = rl.load_texture(thread, path).expect("texture to load");
            texture.gen_texture_mipmaps();
            texture.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_TRILINEAR);
            textures.push(texture);
        }

        let slice: Box<[Texture2D; 14]> = textures.try_into().expect("");
        TextureArray(slice)
    }
}
