use rand::Rng;

use crate::config::{
    BLINK_DURATION, GAZE_AMPLITUDE_X, GAZE_AMPLITUDE_Y, GAZE_SMOOTHING, MAX_BLINK_INTERVAL,
    MAX_GAZE_INTERVAL, MIN_BLINK_INTERVAL, MIN_GAZE_INTERVAL,
};
use crate::math::lerp;

pub struct Animation {
    gaze_x: f32,
    gaze_y: f32,
    target_x: f32,
    target_y: f32,
    next_gaze_time: f32,
    openness: f32,
    next_blink_time: f32,
    blink_start_time: Option<f32>,
}

impl Animation {
    /// creates a new animation state
    pub fn new() -> Self {
        Self {
            gaze_x: 0.0,
            gaze_y: 0.0,
            target_x: 0.0,
            target_y: 0.0,
            next_gaze_time: 0.0,
            openness: 1.0,
            next_blink_time: 3.0,
            blink_start_time: None,
        }
    }

    /// generates s new random gaze target
    fn randomize_gaze(&mut self, time: f32) {
        let mut rng = rand::rng();

        self.target_x = rng.random_range(-GAZE_AMPLITUDE_X..=GAZE_AMPLITUDE_X);
        self.target_y = rng.random_range(-GAZE_AMPLITUDE_Y..=GAZE_AMPLITUDE_Y);

        self.next_gaze_time = time + rng.random_range(MIN_GAZE_INTERVAL..=MAX_GAZE_INTERVAL);
    }

    /// update the gaze positiom smoothly
    pub fn update_gaze(&mut self) {
        self.gaze_x = lerp(self.gaze_x, self.target_x, GAZE_SMOOTHING);
        self.gaze_y = lerp(self.gaze_y, self.target_y, GAZE_SMOOTHING);
    }

    /// updates the automatic gaze animation
    pub fn update_random_gaze(&mut self, time: f32) {
        if time >= self.next_gaze_time {
            self.randomize_gaze(time);
        }

        self.update_gaze();
    }

    /// returns the current gaze position
    pub fn gaze(&self) -> (f32, f32) {
        (self.gaze_x, self.gaze_y)
    }

    /// update the blink animation
    pub fn update_blink(&mut self, time: f32) {
        if self.blink_start_time.is_none() && time >= self.next_blink_time {
            self.blink_start_time = Some(time);
        }

        if let Some(start_time) = self.blink_start_time {
            let elapsed = time - start_time;

            if elapsed >= BLINK_DURATION {
                self.openness = 1.0;
                self.blink_start_time = None;

                let mut rng = rand::rng();

                self.next_blink_time =
                    time + rng.random_range(MIN_BLINK_INTERVAL..=MAX_BLINK_INTERVAL);
            } else {
                let progress = elapsed / BLINK_DURATION;

                self.openness = (2.0 * progress - 1.0).abs();
            }
        }
    }

    /// return the current eye openness
    pub fn openness(&self) -> f32 {
        self.openness
    }

    /// sets the target gaze position
    pub fn set_gaze_target(&mut self, x: f32, y: f32) {
        self.target_x = x.clamp(-1.0, 1.0) * GAZE_AMPLITUDE_X;
        self.target_y = y.clamp(-1.0, 1.0) * GAZE_AMPLITUDE_Y;
    }
}
