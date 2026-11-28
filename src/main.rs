use macroquad::prelude::*;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut points: Vec<(f32, f32)> = Vec::new();

    loop {
        clear_background(BLACK);

        let width = screen_width();
        let height = screen_height();

        if is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();

            if x < width && y < height {
                points.push((x, y));
                println!("Clicked at: ({}, {})", x, y);
            }
        }

        if is_key_pressed(KeyCode::Enter) {
            println!("ANIMATION: START");
            loop {
                animate(&points).await;
            }
            // animate(&points).await;
        }

        // Draw original points
        for &(x, y) in &points {
            draw_circle(x, y, 2.0, WHITE);
        }

        next_frame().await;
    }
}

async fn animate(points: &[(f32, f32)]) {
    if points.len() < 2 {
        return;
    }

    let mut current = points.to_vec();

    for _ in 0..7 {
        let mut next: Vec<(f32, f32)> = Vec::new();

        next.push(current[0]);

        for i in 0..current.len() - 1 {
            let (x1, y1) = current[i];
            let (x2, y2) = current[i + 1];

            let qx = 0.75 * x1 + 0.25 * x2;
            let qy = 0.75 * y1 + 0.25 * y2;

            let rx = 0.25 * x1 + 0.75 * x2;
            let ry = 0.25 * y1 + 0.75 * y2;

            next.push((qx, qy));
            next.push((rx, ry));
        }

        next.push(*current.last().unwrap());

        current = next;

        let start = get_time();

        while get_time() - start < 1.0 {
            clear_background(BLACK);

            // Draw lines
            for i in 0..current.len().saturating_sub(1) {
                let (x1, y1) = current[i];
                let (x2, y2) = current[i + 1];

                draw_line(x1, y1, x2, y2, 1.0, WHITE);
            }

            // Draw points
            for &(x, y) in &current {
                draw_circle(x, y, 2.0, WHITE);
            }

            next_frame().await;
        }
    }
}
