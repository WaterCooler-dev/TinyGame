// 스프라이트 테스트
#[rustfmt::skip]
pub static TEST_DATA: [u32; 8 * 8] = [
    0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040, 0xFFE04040,
    0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000, 0xFF000000
];

// 타일맵 테스트
const MO: u32 = 0xFFC8C0B0; // 벽돌 틈(모르타르)
const BR: u32 = 0xFFB04A3A; // 벽돌
const BD: u32 = 0xFF8A3426; // 벽돌 어두운 점

const SD: u32 = 0xFF5C5C5C; // 돌 윤곽
const SN: u32 = 0xFF808080; // 돌
const SL: u32 = 0xFF9C9C9C; // 돌 밝은 면

const GR: u32 = 0xFF4CAF50; // 풀
const GD: u32 = 0xFF388E3C; // 풀 어두운 점
const DI: u32 = 0xFF8B5A2B; // 흙
const DD: u32 = 0xFF6B4423; // 흙 어두운 점

const WA: u32 = 0xFF3A6FD8; // 물
const WL: u32 = 0xFF6FA0F0; // 물 반짝임
const WD: u32 = 0xFF2A52A8; // 물 어두운 점

// 16x16 시트: [0 벽돌][1 돌] / [2 풀][3 물]
#[rustfmt::skip]
pub static TILE_SHEET_DATA: [u32; 16 * 16] = [
    // --- 윗줄 타일 (0: 벽돌, 1: 돌) ---
    MO, MO, MO, MO, MO, MO, MO, MO,   SD, SD, SD, SD, SD, SD, SD, SD,
    BR, BR, BR, MO, BR, BR, BR, MO,   SD, SL, SL, SN, SD, SL, SL, SD,
    BR, BD, BR, MO, BR, BR, BD, MO,   SD, SL, SN, SN, SD, SL, SN, SD,
    BD, BR, BR, MO, BR, BD, BR, MO,   SD, SN, SN, SN, SD, SN, SN, SD,
    MO, MO, MO, MO, MO, MO, MO, MO,   SD, SD, SD, SD, SD, SD, SD, SD,
    BR, MO, BR, BR, BR, MO, BR, BR,   SD, SL, SL, SD, SL, SL, SN, SD,
    BD, MO, BR, BD, BR, MO, BR, BR,   SD, SL, SN, SD, SL, SN, SN, SD,
    BR, MO, BR, BR, BR, MO, BD, BR,   SD, SN, SN, SD, SN, SN, SN, SD,
    // --- 아랫줄 타일 (2: 풀/흙, 3: 물) ---
    GR, GR, GD, GR, GR, GR, GD, GR,   WA, WA, WA, WL, WA, WA, WA, WA,
    GD, GR, GR, GR, GD, GR, GR, GR,   WA, WL, WL, WA, WA, WA, WD, WA,
    DI, GD, DI, DI, DI, GD, DI, DI,   WA, WA, WA, WA, WL, WL, WA, WA,
    DI, DI, DD, DI, DI, DI, DD, DI,   WD, WA, WA, WA, WA, WA, WA, WL,
    DI, DI, DI, DI, DD, DI, DI, DI,   WA, WA, WL, WL, WA, WA, WA, WA,
    DD, DI, DI, DI, DI, DI, DI, DD,   WA, WA, WA, WA, WA, WD, WA, WA,
    DI, DI, DD, DI, DI, DD, DI, DI,   WL, WA, WA, WA, WA, WA, WL, WL,
    DI, DI, DI, DI, DI, DI, DI, DI,   WA, WD, WA, WA, WA, WA, WA, WA,
];
