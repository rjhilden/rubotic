use raylib::{color::Color, drawing::RaylibDraw};

mod app;
mod game;
use app::*;

fn main() {
    let (mut rl, rl_thread) = raylib::init()
        .size(800, 800)
        .title("Chess")
        .resizable()
        .msaa_4x()
        .always_run()
        .build();
    let mut app = App::new(&mut rl, &rl_thread);

    while !rl.window_should_close() {
        app.handle_input(&rl);
        rl.draw(&rl_thread, |mut canvas| {
            canvas.clear_background(Color::RAYWHITE);
            app.render(&mut canvas);
        });
    }
}
