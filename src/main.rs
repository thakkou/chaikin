use macroquad::prelude::*;

#[macroquad::main("Chaikin")]
async fn main() {
    let mut points: Vec<(f32, f32)> = Vec::new();

    'outer: loop {
        clear_background(BLACK);

        let width = screen_width();
        let height = screen_height();

        if  is_mouse_button_pressed(MouseButton::Left) {
            let (x, y) = mouse_position();

            if x < width && y < height {
                points.push((x, y));
                println!("Clicked at: ({}, {})", x, y);
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        if is_key_pressed(KeyCode::Enter) && points.len() > 0 {
            println!("ANIMATION: START");
            loop {
                if points.len() >= 2 {
                    let start = get_time();
                    while get_time() - start < 1.0 {
                        if is_key_pressed(KeyCode::Escape) {
                            break 'outer;
                        }
                        clear_background(BLACK);
                        for &(x, y) in &points {
                            draw_circle_lines(x, y, 2.0,1.0, WHITE);
                        }
                        draw(&points);
                        next_frame().await;
                    }
                    if !animate(&points).await {
                        break 'outer;
                    }
                }
                if is_key_pressed(KeyCode::Escape) {
                    break 'outer;
                }
                load_new_frame(&points).await;
            }
        }
        load_new_frame(&points).await;
    }
}

async fn load_new_frame(points: &[(f32, f32)]) {
    // Draw original points
    for &(x, y) in points {
        draw_circle_lines(x, y, 2.0,1.0, WHITE);
    }

    next_frame().await;
}

async fn animate(points: &[(f32, f32)]) -> bool{
    if points.len() < 2 {
        return true;
    }

    let mut current = points.to_vec();

    for _ in 0..7 {
        current = chaikin_iteration(&current);

        let start = get_time();

        while get_time() - start < 1.0 {
            if is_key_down(KeyCode::Escape) {
                return false;
            }
            clear_background(BLACK);
            draw(&current);
            
            load_new_frame(points).await;
        }
    }
    true
}

fn chaikin_iteration(points: &[(f32, f32)]) -> Vec<(f32, f32)> {
    if points.len() < 2 {
        return points.to_vec();
    }

    let mut next: Vec<(f32, f32)> = Vec::new();

    next.push(points[0]);

    for i in 0..points.len() - 1 {
        let (x1, y1) = points[i];
        let (x2, y2) = points[i + 1];

        let qx = 0.75 * x1 + 0.25 * x2;
        let qy = 0.75 * y1 + 0.25 * y2;

        let rx = 0.25 * x1 + 0.75 * x2;
        let ry = 0.25 * y1 + 0.75 * y2;

        next.push((qx, qy));
        next.push((rx, ry));
    }

    next.push(*points.last().unwrap());
    next
}

fn draw(current: &[(f32, f32)]) {
    for i in 0..current.len().saturating_sub(1) {
        let (x1, y1) = current[i];
        let (x2, y2) = current[i + 1];

        draw_line(x1, y1, x2, y2, 1.0, WHITE);
    }
}

#[cfg(test)]
mod tests {
    use super::chaikin_iteration;

    #[test]
    fn one_iteration_generates_correct_coordinates() {
        let result = chaikin_iteration(&[(0.0, 0.0), (8.0, 4.0), (16.0, 0.0)]);

        assert_eq!(
            result,
            [
                (0.0, 0.0),
                (2.0, 1.0),
                (6.0, 3.0),
                (10.0, 3.0),
                (14.0, 1.0),
                (16.0, 0.0),
            ]
        );
    }

    #[test]
    fn one_iteration_increases_point_count_correctly() {
        for point_count in 2..7 {
            let points: Vec<(f32, f32)> = (0..point_count).map(|x| (x as f32, 0.0)).collect();
            let result = chaikin_iteration(&points);
            assert_eq!(result.len(), 2 * point_count);
        }
    }

    #[test]
    fn iteration_handles_zero_one_and_two_points() {
        assert!(chaikin_iteration(&[]).is_empty());
        assert_eq!(chaikin_iteration(&[(3.0, 4.0)]), [(3.0, 4.0)]);
        assert_eq!(
            chaikin_iteration(&[(0.0, 0.0), (8.0, 4.0)]),
            [(0.0, 0.0), (2.0, 1.0), (6.0, 3.0), (8.0, 4.0)]
        );
    }
}
