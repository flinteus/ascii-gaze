use std::io::{self, Write};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::{Duration, Instant};
use sysinfo::System;

mod animation;
mod cli;
mod config;
mod eye;
mod fetch;
mod framebuffer;
mod geometry;
mod math;
mod mouse;
mod terminal;
mod theme;

use animation::Animation;
use clap::Parser;
use cli::{Cli, GazeMode};
use config::{
    ASPECT_RATIO, HEIGHT, INFO_RAFRESH_INTERVAL, MAX_PUPIL_RADIUS, MIN_PUPIL_RADIUS, PUPIL_SPEED,
    TARGET_FPS, WIDTH,
};
use eye::Eye;
use fetch::SystemInfo;
use framebuffer::Framebuffer;
use math::{lerp, normalized_distance};
use mouse::MouseTracker;
use terminal::TerminalGuard;

fn main() {
    let args = Cli::parse();

    let mut system_info = if args.fetch {
        SystemInfo::new().ok()
    } else {
        None
    };

    let mut system = System::new_all().ok();

    let mut info_lines = system_info.as_ref().map(|info| info.lines());

    let mut last_info_refresh = Instant::now();

    let info_refresh_interval = Duration::from_secs(INFO_RAFRESH_INTERVAL);

    let mut eye: Eye = Eye::new();
    let mut animation: Animation = Animation::new();
    let mouse_tracker = MouseTracker::new().ok();

    let mut framebuffer = Framebuffer::new(WIDTH, HEIGHT);

    let center_x = WIDTH / 2;
    let center_y = HEIGHT / 2;

    let frame_duration = Duration::from_secs_f64(1.0 / TARGET_FPS);

    let start_time = Instant::now();

    let running = Arc::new(AtomicBool::new(true));
    let running_clone = Arc::clone(&running);

    ctrlc::set_handler(move || {
        running_clone.store(false, Ordering::Relaxed);
    })
    .expect("Failed to set Ctrl+C handler");

    let _terminal = TerminalGuard::new();

    while running.load(Ordering::Relaxed) {
        let frame_start = Instant::now();

        if last_info_refresh.elapsed() >= info_refresh_interval {
            if let (Some(info), Some(sys)) = (&mut system_info, &mut system)
                && info.refresh(sys).is_ok()
            {
                info_lines = Some(info.lines());
            }

            last_info_refresh = Instant::now();
        }

        let time = start_time.elapsed().as_secs_f32();

        let t = ((time * PUPIL_SPEED).sin() + 1.0) / 2.0;

        let mut target_radius = lerp(MIN_PUPIL_RADIUS, MAX_PUPIL_RADIUS, t);

        match args.mode {
            GazeMode::Auto => {
                if let Some(tracker) = &mouse_tracker {
                    if let Ok((x, y)) = tracker.normalized_position() {
                        animation.set_gaze_target(x, y);
                        animation.update_gaze();

                        let distance = normalized_distance(x, y);

                        target_radius = lerp(MIN_PUPIL_RADIUS, MAX_PUPIL_RADIUS, distance);
                    } else {
                        animation.update_random_gaze(time);
                    }
                } else {
                    animation.update_random_gaze(time);
                }
            }

            GazeMode::Mouse => {
                if let Some(tracker) = &mouse_tracker
                    && let Ok((x, y)) = tracker.normalized_position()
                {
                    animation.set_gaze_target(x, y);

                    let distance = normalized_distance(x, y);

                    target_radius = lerp(MIN_PUPIL_RADIUS, MAX_PUPIL_RADIUS, distance);
                }

                animation.update_gaze();
            }

            GazeMode::Random => {
                animation.update_random_gaze(time);
            }
        }

        eye.update_pupil(target_radius);

        animation.update_blink(time);

        let (gaze_x, gaze_y) = animation.gaze();

        eye.set_gaze(gaze_x, gaze_y);
        eye.set_openness(animation.openness());

        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let dx = (x as f32 - center_x as f32) / ASPECT_RATIO;
                let dy = y as f32 - center_y as f32;

                let pixel = eye.sample(dx, dy);
                framebuffer.set_pixel(x, y, pixel);
            }
        }
        print!("\x1b[H");

        if let Some(info) = &info_lines {
            framebuffer.render_with_info(info, &args.theme);
        } else {
            framebuffer.display(&args.theme);
        }

        io::stdout().flush().unwrap();

        let elapsed = frame_start.elapsed();
        if elapsed < frame_duration {
            let timeout = frame_duration - elapsed;
            thread::sleep(timeout);
        }
    }
}
