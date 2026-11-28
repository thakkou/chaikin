use macroquad::{input::KeyCode::X, prelude::*};

#[macroquad::main("Chaikin")]
async fn main() {
    let width = screen_width() as u16;
    let height = screen_height() as u16;
    let mut points: Vec<(u32, u32)> = Vec::new();
    
    // clear_background(BLACK);

    loop {
        clear_background(BLACK);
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
            if points.len() >= 2 {
                let mut new_points: Vec<(u32, u32)> = Vec::new();
                new_points.push(points[0]);
                for i in 0..points.len() - 1 {
                    let (x1 , y1) = points[i];
                    let (x2 , y2) = points[i + 1];
                    let qx = (0.75 * x1 as f32 + 0.25 * x2 as f32) as u32;
                    let qy = (0.75 * y1 as f32 + 0.25 * y2 as f32) as u32;
                    let rx = (0.25 * x1 as f32 + 0.75 * x2 as f32) as u32;
                    let ry = (0.25 * y1 as f32 + 0.75 * y2 as f32) as u32;
                    new_points.push((qx, qy));
                    new_points.push((rx, ry));
                }
                new_points.push(points[points.len() - 1]);
                points = new_points;
            }
        }
        for i in 0..points.len().saturating_sub(1) {
            let (x1, y1) = points[i];
            let (x2, y2) = points[i + 1];

            draw_line(
                x1 as f32,
                y1 as f32,
                x2 as f32,
                y2 as f32,
                2.0,
                WHITE,
            );
        }

        for point in &points {
            draw_circle(point.0 as f32, point.1 as f32, 2., WHITE);
        }
        next_frame().await
    }
}