use macroquad::prelude::*;

#[macroquad::main("TETRIS")]
async fn main() {
    let mut rect_x: f32 = 100.0;
    let mut rect_y: f32 = 25.0;
    let mut half_second_timer = 0.0;
    
    let block_size = 50.0;

    loop {
        clear_background(DARKGRAY);
        request_new_screen_size(600.0, 1020.0);

        draw_rectangle_lines(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            100.0,
            GRAY
        );

        half_second_timer += get_frame_time();
        if half_second_timer >= 0.5 {
            half_second_timer = 0.0;
            rect_y += 50.0 as f32;
        }

        draw_rectangle(rect_x, rect_y, 150.0, 50.0, GREEN);

        let key = get_last_key_pressed();
        if let Some(key) = key {
            println!("key: {:?}", key);
            if key == KeyCode::Right {
                rect_x += 50.0 as f32;
            }else if key == KeyCode::Left {
                rect_x -= 50.0 as f32;
            }
        }
        //draw_text("Hello, Macroquad!", 20.0, 20.0, 30.0, DARKGRAY);

        next_frame().await
    }
}
