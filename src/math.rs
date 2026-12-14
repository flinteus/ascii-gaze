pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}


impl Vec3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        //create a new 3d vector
        Self {x, y, z}
    }


    pub fn length(&self) -> f32 {
        // returns the length of the vector
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }


    pub fn normalize(&self) -> Self {
        // return a unit vctor, or a zero vector if llength is zero
        let length = self.length();

        if length == 0.0 {
            Self::new(0.0, 0.0, 0.0)
        } else {
            Self::new(self.x / length, self.y / length, self.z / length)
        }
    }


    pub fn dot(&self, other: &Self) -> f32 {
        // calculates the dot product of two vectors
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}
