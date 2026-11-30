use raylib::{color::Color, drawing::RaylibDraw};

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(800, 800)
        .title("Chess")
        .resizable()
        .msaa_4x()
        .always_run()
        .build();

    while !rl.window_should_close() {
        rl.draw(&thread, |mut canvas| {
            canvas.clear_background(Color::RAYWHITE);
        });
    }
}
