use crate::theme::Theme;

pub struct Framebuffer {
    width: usize,
    height: usize,
    pixels: Vec<char>,
}

impl Framebuffer {
    /// create new Framebuffer
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            pixels: vec![' '; width * height],
        }
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, pixel: char) {
        if x < self.width && y < self.height {
            let index = y * self.width + x;
            self.pixels[index] = pixel;
        }
    }

    /// render the framebuffer
    pub fn display(&self, theme: &Theme) {
        let mut output = String::with_capacity((self.width + 1) * self.height);
        output.push_str(theme.eye_color());
        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;
                output.push(self.pixels[index]);
            }
            output.push('\n');
        }
        output.push_str(Theme::RESET);
        print!("{}", output);
    }

    /// render the framebuffer alongside system info
    pub fn render_with_info(&self, info: &[String], theme: &Theme) {
        let mut output = String::with_capacity((self.width + 64) * self.height);
        let info_offset = self.height.saturating_sub(info.len()) / 2;
        for y in 0..self.height {
            output.push_str(theme.eye_color());

            for x in 0..self.width {
                let index = y * self.width + x;
                output.push(self.pixels[index]);
            }

            output.push_str(Theme::RESET);
            output.push_str("           ");

            if y >= info_offset
                && let Some(line) = info.get(y - info_offset)
            {
                output.push_str(line);
            }

            output.push('\n');
        }
        print!("{}", output);
    }
}
