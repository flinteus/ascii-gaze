pub fn is_inside_ellipse(dx: f32, dy: f32, a: f32, b: f32) -> bool {
    ((dx * dx) / (a * a)) + ((dy * dy) / (b * b)) <= 1.0
}

pub fn is_inside_ring(dx: f32, dy: f32, inner_radius: f32, outer_radius: f32) -> bool {
    let dist_sq = dx * dx + dy * dy;

    inner_radius * inner_radius <= dist_sq && dist_sq <= outer_radius * outer_radius
}

pub fn is_inside_circle(dx: f32, dy: f32, outer_radius: f32) -> bool {
    let dist_sq = dx * dx + dy * dy;
    dist_sq <= outer_radius * outer_radius
}
