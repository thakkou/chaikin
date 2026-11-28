use macroquad::prelude::*;

#[macroquad::main("Chaikin")]
async fn main() {
    let width = screen_width() as u16;
    let height = screen_height() as u16;
    let mut points: Vec<(u32, u32)> = Vec::new();
    // clear_background(BLACK);

    loop {
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            let x = mouse_x as u32;
            let y = mouse_y as u32;

            if x < width as u32 && y < height as u32 {
                points.push((x, y));
                println!("Clicked at: ({}, {})", x, y);
            }
        }

        if is_key_pressed(KeyCode::Enter) {
            println!("Enter key was pressed!");
            // chaikin logic here !
        }

        for point in &points {
            draw_circle(point.0 as f32, point.1 as f32, 2., WHITE);
        }
        next_frame().await
    }
}