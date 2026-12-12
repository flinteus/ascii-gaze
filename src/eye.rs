use crate::geometry::{is_inside_circle, is_inside_ellipse, is_inside_ring};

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

    pub fn sample(&self, dx: f32, dy: f32) -> char {
        // definition pixel
        let gaze_dx = dx - self.gaze_x;
        let gaze_dy = dy - self.gaze_y;

        let effective_radius_y = self.radius_y * self.openness.max(0.01);

        if !is_inside_ellipse(dx, dy, self.radius_x, effective_radius_y) {
            ' '
        } else if is_inside_circle(gaze_dx, gaze_dy, self.pupil_radius) {
            '@'
        } else if is_inside_ring(gaze_dx, gaze_dy, self.pupil_radius, self.iris_radius) {
            '#'
        } else {
            '.'
        }
    }
}
