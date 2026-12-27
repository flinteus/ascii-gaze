use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

mod config;
mod eye;
mod framebuffer;
mod geometry;
mod math;

use config::{
    ASPECT_RATIO, BLINK_DURATION, BLINK_INTERVAL, GAZE_AMPLITUDE_X, GAZE_AMPLITUDE_Y, GAZE_SPEED_X,
    GAZE_SPEED_Y, HEIGHT, MAX_PUPIL_RADIUS, MIN_PUPIL_RADIUS, PUPIL_SPEED, TARGET_FPS, WIDTH,
};
use eye::Eye;
use framebuffer::Framebuffer;
use math::lerp;

fn main() {
    let mut eye = Eye::new();

    let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT);

    let center_x = WIDTH / 2;
    let center_y = HEIGHT / 2;

    let frame_duration = Duration::from_secs_f64(1.0 / TARGET_FPS);

    let blink_start = BLINK_INTERVAL - BLINK_DURATION;
    let blink_half = BLINK_DURATION / 2.0;
    let blink_middle = BLINK_INTERVAL - blink_half;
    print!("\x1b[2J");
    let start_time = Instant::now();

    loop {
        let frame_start = Instant::now();
        let time = start_time.elapsed().as_secs_f32();

        let t: f32 = ((time * PUPIL_SPEED).sin() + 1.0) / 2.0;

        let target_radius: f32 = lerp(MIN_PUPIL_RADIUS, MAX_PUPIL_RADIUS, t);
        eye.update_pupil(target_radius);

        let gaze_x = GAZE_AMPLITUDE_X * (time * GAZE_SPEED_X).sin();
        let gaze_y = GAZE_AMPLITUDE_Y * (time * GAZE_SPEED_Y).cos();
        eye.set_gaze(gaze_x, gaze_y);

        let blink_time = time % BLINK_INTERVAL;

        let openness = if blink_time >= blink_start {
            (blink_time - blink_middle).abs() / blink_half
        } else {
            1.0
        };

        eye.set_openness(openness);

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let dx = (x as f32 - center_x as f32) / ASPECT_RATIO;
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
