pub struct Sprite {
    w: usize,
    h: usize,
    pixels: &'static [u8], // 길이 = w * h
}

impl Sprite {
    #[inline]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        self.pixels[y * self.w + x]
    }
}
