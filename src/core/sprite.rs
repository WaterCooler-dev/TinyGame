pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub pivot_x: i32,
    pub pivot_y: i32,
    pub pixels: &'static [u32], // 길이 = w * h
}

impl Sprite {
    #[inline]
    pub fn get_pixel(&self, x: usize, y: usize) -> u32 {
        self.pixels[y * self.w + x]
    }
}
