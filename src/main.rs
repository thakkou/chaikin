use macroquad::{input::KeyCode::X, prelude::*};

#[macroquad::main("Chaikin")]
async fn main() {
    let width = screen_width() as u16;
    let height = screen_height() as u16;
    let mut points: Vec<(u32, u32)> = Vec::new();
    // Store the original points and the 7 iterations
    let mut steps: Vec<Vec<(u32, u32)>> = Vec::new();

    let mut current_step = 0;
    let mut animating = false;
    let mut step_start = 0.0;
    let step_duration = 0.5;// Duration of each step in seconds
    // clear_background(BLACK);

    loop {
        clear_background(BLACK);
        if !animating && is_mouse_button_pressed(MouseButton::Left) {
            let (mouse_x, mouse_y) = mouse_position();
            let x = mouse_x as u32;
            let y = mouse_y as u32;

            if x < width as u32 && y < height as u32 {
                points.push((x, y));
                println!("Clicked at: ({}, {})", x, y);
            }
        }
        // start chaikin animation when Enter is pressed
        if is_key_pressed(KeyCode::Enter) {
            println!("Enter key was pressed!");
            // chaikin logic here !
            if points.len() >= 2 {
                steps.clear();
                steps.push(points.clone());
                
                let mut current_points = points.clone();
                steps.push(current_points.clone());
                for _ in 0..7 {
                    let mut new_points: Vec<(u32, u32)> = Vec::new();
                    new_points.push(current_points[0]);
                    for i in 0..current_points.len() - 1 {
                        let (x1 , y1) = current_points[i];
                        let (x2 , y2) = current_points[i + 1];
                        let qx = (0.75 * x1 as f32 + 0.25 * x2 as f32) as u32;
                        let qy = (0.75 * y1 as f32 + 0.25 * y2 as f32) as u32;

                        let rx = (0.25 * x1 as f32 + 0.75 * x2 as f32) as u32;
                        let ry = (0.25 * y1 as f32 + 0.75 * y2 as f32) as u32;
                        new_points.push((qx, qy));
                        new_points.push((rx, ry));
                    
                    }
                    new_points.push(*current_points.last().unwrap());
                    current_points = new_points;
                    steps.push(current_points.clone());
                }
                animating = true;
                current_step = 0;
                step_start = get_time();
            }
        }
        if animating && get_time() - step_start >= step_duration {
                current_step += 1;
                step_start = get_time();
                if current_step >= steps.len() {
                    current_step = steps.len() - 1;
                    points = steps[steps.len() - 1].clone();
                    animating = false;
                }
        }
        let visible_points = if animating {
                &steps[current_step]
            } else {
                &points
            };
        for i in 0..visible_points.len().saturating_sub(1) {
            let (x1, y1) = visible_points[i];
            let (x2, y2) = visible_points[i + 1];

            draw_line(
                x1 as f32,
                y1 as f32,
                x2 as f32,
                y2 as f32,
                1.0,
                WHITE,
            );
        }

        for &(x,y) in visible_points {
            draw_circle(x as f32, y as f32, 1., WHITE);
        }
        next_frame().await
    }
}



 
 
 
 
 
 
 
 
 
 
 
