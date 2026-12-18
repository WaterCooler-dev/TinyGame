#[derive(Clone)]
pub struct Sprite {
    pub w: usize,
    pub h: usize,
    pub pixels: &'static [u32], // 길이 = w * h
}

impl Sprite {
    #[inline]
    pub fn get_pixel(&self, x: usize, y: usize) -> u32 {
        self.pixels[y * self.w + x]
    }
}

pub struct TileRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub struct TileLayer {
    pub tileset: &'static TilemapSprite,
    pub tiles: Vec<usize>,
    pub cols: usize,
    pub rows: usize,
}

#[derive(Clone)]
pub struct TilemapSprite {
    pub sprite: Sprite,
    pub tile_scale_x: usize,
    pub tile_scale_y: usize,
}

impl TilemapSprite {
    /// 인덱스에 해당하는 타일의 영역 (픽셀 복사 없음)
    pub fn tile_rect(&self, index: usize) -> Option<TileRect> {
        let cols = self.sprite.w / self.tile_scale_x;
        let rows = self.sprite.h / self.tile_scale_y;
        if index >= cols * rows {
            return None; // 범위 밖 인덱스
        }
        Some(TileRect {
            x: (index % cols) * self.tile_scale_x,
            y: (index / cols) * self.tile_scale_y,
            w: self.tile_scale_x,
            h: self.tile_scale_y,
        })
    }
}
