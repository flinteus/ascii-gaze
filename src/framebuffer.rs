pub struct Framebuffer {
    width: usize,
    height: usize,
    pixels: Vec<char>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Self {
        // create new Framebuffer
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

    pub fn display(&self) {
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
