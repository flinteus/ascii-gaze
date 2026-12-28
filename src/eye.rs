use crate::config::{MAX_PUPIL_RADIUS, MIN_PUPIL_RADIUS, PUPIL_SMOOTHING};
use crate::geometry::{brightness_to_char, is_inside_circle, is_inside_ellipse, is_inside_ring};
use crate::math::{Vec3, lerp};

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
    /// create new Eye
    pub fn new() -> Self {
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

    /// change sight
    pub fn set_gaze(&mut self, x: f32, y: f32) {
        self.gaze_x = x;
        self.gaze_y = y;
    }

    /// change open
    pub fn set_openness(&mut self, openness: f32) {
        self.openness = openness.clamp(0.0, 1.0);
    }

    /// generates a procedural iris texure
    fn iris_texture(&self, dx: f32, dy: f32) -> char {
        let radius = (dx * dx + dy * dy).sqrt();
        let normalized_radius = radius / self.iris_radius;
        let edge_darkening = 1.0 - normalized_radius.powi(4) * 0.6;
        let angle = dy.atan2(dx);

        let fibers: f32 = (angle * 24.0 + radius * 2.0).sin();
        let details: f32 = (angle * 48.0 - radius * 5.0).sin();
        let rings: f32 = (radius * 8.0).sin();
        let pattern: f32 = 0.6 * fibers + 0.25 * details + 0.15 * rings;

        let brightness = (pattern + 1.0) / 2.0;

        let normal = self.surface_normal(dx, dy);
        let light_direction = Vec3::new(-0.5, -0.5, 1.0).normalize();

        let diffuse = normal.dot(&light_direction).max(0.0);

        let specular = self.specular_highlight(dx, dy);

        let ambient = 0.2;
        let light = ambient + diffuse * 0.8;

        let shadow: f32 = self.eyelid_shadow(dy + self.gaze_y);

        let final_brightness = (brightness * light * edge_darkening + specular * 0.7) * shadow;
        brightness_to_char(final_brightness)
    }

    /// definition pixel
    pub fn sample(&self, dx: f32, dy: f32) -> char {
        let gaze_dx = dx - self.gaze_x;
        let gaze_dy = dy - self.gaze_y;

        let effective_radius_y = self.radius_y * self.openness.max(0.01);

        if !is_inside_ellipse(dx, dy, self.radius_x, effective_radius_y) {
            ' '
        } else if is_inside_circle(gaze_dx, gaze_dy, self.pupil_radius) {
            let specular = self.specular_highlight(gaze_dx, gaze_dy);

            if specular > 0.3 { '*' } else { '@' }
        } else if is_inside_ring(gaze_dx, gaze_dy, self.pupil_radius, self.iris_radius) {
            self.iris_texture(gaze_dx, gaze_dy)
        } else {
            self.sclera_shading(dx, dy)
        }
    }

    /// calculates the surface normal of the iris
    fn surface_normal(&self, dx: f32, dy: f32) -> Vec3 {
        let normalized_dx: f32 = dx / self.iris_radius;
        let normalized_dy: f32 = dy / self.iris_radius;

        let z = (1.0 - normalized_dx * normalized_dx - normalized_dy * normalized_dy)
            .max(0.0)
            .sqrt();

        Vec3::new(normalized_dx, normalized_dy, z).normalize()
    }

    fn specular_highlight(&self, dx: f32, dy: f32) -> f32 {
        let normal = self.surface_normal(dx, dy);
        let light_direction = Vec3::new(-0.5, -0.5, 1.0).normalize();

        let view_direction = Vec3::new(0.0, 0.0, 1.0);

        let incoming_light = Vec3::new(-light_direction.x, -light_direction.y, -light_direction.z);
        let reflection = incoming_light.reflect(&normal);

        reflection.dot(&view_direction).max(0.0).powi(32)
    }

    /// sets the pupil radius within allowed limits
    pub fn set_pupil_radius(&mut self, radius: f32) {
        self.pupil_radius = radius.clamp(MIN_PUPIL_RADIUS, MAX_PUPIL_RADIUS);
    }

    /// smoothly interpolates the pupil radius toward the target
    pub fn update_pupil(&mut self, target_radius: f32) {
        let radius: f32 = lerp(self.pupil_radius, target_radius, PUPIL_SMOOTHING);

        self.set_pupil_radius(radius);
    }

    /// calulates the approximate surface normal of the sclera
    fn sclera_normal(&self, dx: f32, dy: f32) -> Vec3 {
        let normalized_dx: f32 = dx / self.radius_x;
        let normalized_dy: f32 = dy / self.radius_y;

        let z: f32 = (1.0 - normalized_dx * normalized_dx - normalized_dy * normalized_dy)
            .max(0.0)
            .sqrt();

        Vec3::new(normalized_dx, normalized_dy, z).normalize()
    }

    /// calculates the shading of the sclera
    fn sclera_shading(&self, dx: f32, dy: f32) -> char {
        let normal: Vec3 = self.sclera_normal(dx, dy);
        let light_direction = Vec3::new(-0.5, -0.5, 1.0).normalize();

        let deffuse: f32 = normal.dot(&light_direction).max(0.0);

        let shadow: f32 = self.eyelid_shadow(dy);
        let brightness = (0.4 + deffuse * 0.6) * shadow;

        brightness_to_char(brightness)
    }

    /// calculates the shadow cast dy the eyelids
    fn eyelid_shadow(&self, dy: f32) -> f32 {
        let normalized_y: f32 = (dy.abs() / self.radius_y).clamp(0.0, 1.0);

        1.0 - 0.6 * normalized_y.powi(3)
    }
}
