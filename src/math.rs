pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

///create a new 3d vector
impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// returns the length of the vector
    pub fn length(&self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    /// return a unit vctor, or a zero vector if llength is zero
    pub fn normalize(&self) -> Self {
        let length = self.length();

        if length == 0.0 {
            Self::new(0.0, 0.0, 0.0)
        } else {
            Self::new(self.x / length, self.y / length, self.z / length)
        }
    }

    /// calculates the dot product of two vectors
    pub fn dot(&self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn reflect(&self, normal: &Self) -> Self {
        let factor = 2.0 * self.dot(normal);

        Self::new(
            self.x - factor * normal.x,
            self.y - factor * normal.y,
            self.z - factor * normal.z,
        )
    }
}

/// linearly interpolates between two values
pub fn lerp(start: f32, end: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);

    start + (end - start) * t
}

/// returns the normalased distance from the center
pub fn normalized_distance(x: f32, y: f32) -> f32 {
    (x * x + y * y).sqrt().clamp(0.0, 1.0)
}
