fn is_inside_ellipse(dx: f32, dy: f32, a: f32, b: f32) -> bool {
    ((dx * dx) / (a * a)) + ((dy * dy) / (b * b)) <= 1.0
}

fn is_inside_ring(dx: f32, dy: f32, inner_radius: f32, outer_radius: f32) -> bool {
    let dist_sq = dx * dx + dy * dy;

    inner_radius * inner_radius <= dist_sq && dist_sq <= outer_radius * outer_radius
}

fn is_inside_circle(dx: f32, dy: f32, outer_radius: f32) -> bool {
    let dist_sq = dx * dx + dy * dy;
    dist_sq <= outer_radius * outer_radius
}

fn main() {
    let aspect_ratio: f32 = 2.0;

    let size = 41;
    let height = 15;

    let center_x = size / 2;
    let center_y = height / 2;

    let a: f32 = 9.0;
    let b: f32 = 4.0;

    let iris_radius: f32 = 4.0;
    let pupil_radius: f32 = 2.0;

    for y in 0..height {
        for x in 0..size {
            let dx = (x - center_x) as f32 / aspect_ratio;
            let dy = (y - center_y) as f32;

            if !is_inside_ellipse(dx, dy, a, b) {
                print!(" ");
            } else if is_inside_circle(dx, dy, pupil_radius) {
                print!("@");
            } else if is_inside_ring(dx, dy, pupil_radius, iris_radius) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}
