use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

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

struct Eye {
    radius_x: f32,
    radius_y: f32,
    iris_radius: f32,
    pupil_radius: f32,
    gaze_x: f32,
    gaze_y: f32,
    openness: f32,
}

impl Eye {
    fn new() -> Self {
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

    fn set_gaze(&mut self, x: f32, y: f32) {
        // change sight
        self.gaze_x = x;
        self.gaze_y = y;
    }

    fn set_openness(&mut self, openness: f32) {
        // change open
        self.openness = openness.clamp(0.0, 1.0);
    }

    fn sample(&self, dx: f32, dy: f32) -> char {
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

struct Framebuffer {
    width: usize,
    height: usize,
    pixels: Vec<char>,
}

impl Framebuffer {
    fn new(width: usize, height: usize) -> Self {
        // create new Framebuffer
        Self {
            width,
            height,
            pixels: vec![' '; width * height],
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, pixel: char) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.pixels[index] = pixel;
        }
    }

    fn display(&self) {
        let mut output = String::with_capacity((self.width + 1) * self.height);
        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;
                output.push(self.pixels[index]);
            }
            output.push('\n');
        }
        print!("{}", output);
    }
}

fn main() {
    let mut eye = Eye::new();

    let aspect_ratio: f32 = 2.0;

    let width = 41;
    let height = 15;

    let mut framebuffer = Framebuffer::new(width, height);

    let center_x = width / 2;
    let center_y = height / 2;

    let target_fps = 30.0;
    let frame_duration = Duration::from_secs_f64(1.0 / target_fps);

    print!("\x1b[2J");
    let start_time = Instant::now();
    loop {
        let frame_start = Instant::now();
        let time = start_time.elapsed().as_secs_f32();

        let gaze_x = 3.0 * (time * 2.0).sin();
        let gaze_y = 1.0 * (time * 1.5).cos();
        eye.set_gaze(gaze_x, gaze_y);

        let blink_time = time % 4.0;

        let openness = if blink_time >= 3.8 {
            (blink_time - 3.9).abs() / 0.1
        } else {
            1.0
        };

        eye.set_openness(openness);

        for y in 0..height {
            for x in 0..width {
                let dx = (x as f32 - center_x as f32) / aspect_ratio;
                let dy = y as f32 - center_y as f32;

                let pixel = eye.sample(dx, dy);
                framebuffer.set_pixel(x, y, pixel);
            }
        }
        print!("\x1b[H");
        framebuffer.display();

        io::stdout().flush().unwrap();

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            let timeout = frame_duration - elapsed;
            thread::sleep(timeout);
        }
    }
}
