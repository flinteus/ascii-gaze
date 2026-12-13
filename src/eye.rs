use crate::geometry::{brightness_to_char, is_inside_circle, is_inside_ellipse, is_inside_ring};

pub struct Eye {
    radius_x: f32,
    radius_y: f32,
    iris_radius: f32,
    pupil_radius: f32,
    gaze_x: f32,
    gaze_y: f32,
    openness: f32,
}

impl Eye {
    pub fn new() -> Self {
        // create new Eye
        Self {
            radius_x: 9.0,
            radius_y: 4.0,
            iris_radius: 4.0,
            pupil_radius: 2.0,
            gaze_x: 0.0,
            gaze_y: 0.0,
            openness: 1.0,
        }
    }

    pub fn set_gaze(&mut self, x: f32, y: f32) {
        // change sight
        self.gaze_x = x;
        self.gaze_y = y;
    }

    pub fn set_openness(&mut self, openness: f32) {
        // change open
        self.openness = openness.clamp(0.0, 1.0);
    }

    fn iris_texture(&self, dx: f32, dy: f32) -> char {
        let radius = (dx * dx + dy * dy).sqrt();
        let normalized_radius = radius / self.iris_radius;
        let edge_darkening = 1.0 - normalized_radius.powi(4) * 0.6;
        let angle = dy.atan2(dx);

        let pattern = (angle * 12.0 + radius * 2.0).sin();

        let brightness = (pattern + 1.0) / 2.0;

        let nx = dx / self.iris_radius;
        let ny = dy / self.iris_radius;

        let light = (0.7 - nx * 0.2 - ny * 0.3).clamp(0.0, 1.0);
        let final_brightness = brightness * light * edge_darkening;
        brightness_to_char(final_brightness)
    }

    pub fn sample(&self, dx: f32, dy: f32) -> char {
        // definition pixel
        let gaze_dx = dx - self.gaze_x;
        let gaze_dy = dy - self.gaze_y;

        let highlight_dx = gaze_dx + 1.0;
        let highlight_dy = gaze_dy + 1.0;

        let effective_radius_y = self.radius_y * self.openness.max(0.01);

        if !is_inside_ellipse(dx, dy, self.radius_x, effective_radius_y) {
            ' '
        } else if is_inside_circle(highlight_dx, highlight_dy, 0.8) {
            '*'
        } else if is_inside_circle(gaze_dx, gaze_dy, self.pupil_radius) {
            '@'
        } else if is_inside_ring(gaze_dx, gaze_dy, self.pupil_radius, self.iris_radius) {
            self.iris_texture(gaze_dx, gaze_dy)
        } else {
            '.'
        }
    }
}
