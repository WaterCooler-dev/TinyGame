use super::sprite::Sprite;

pub const NONE: u8 = 0 << 0;
pub const SOLID: u8 = 1 << 0;

pub struct TileRect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

pub struct TileLayer {
    pub tileset: &'static TilemapSprite,
    pub tiles: Vec<usize>,
    pub props: Vec<u8>,
    pub cols: usize,
    pub rows: usize,
    pub scale: f32,
}

impl TileLayer {
    pub fn props_at(&self, col: i32, row: i32) -> u8 {
        if col < 0 || row < 0 || col as usize >= self.cols || row as usize >= self.rows {
            return SOLID; // 맵 밖은 벽으로 취급 (가장자리 이탈 방지)
        }

        let index = self.tiles[row as usize * self.cols + col as usize] as usize;
        self.props
            .get(row as usize * self.cols + col as usize)
            .copied()
            .unwrap_or(NONE)
    }

    pub fn world_to_tile(&self, x: f32, y: f32) -> (i32, i32) {
        (
            (x / (self.tileset.tile_scale_x as f32 * self.scale)).floor() as i32,
            (y / (self.tileset.tile_scale_y as f32 * self.scale)).floor() as i32,
        )
    }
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
