//! The cat's pictures, as text.

use hexa_plugin_sdk::types::Sprite;

/// Screen pixels for each pixel of the cat.
pub const SCALE: u32 = 3;

/// Pixel cat, 16x12, facing right. `.` clear, `k` outline, `o` fur,
/// `c` cream, `p` pink, `e` eyes.
const CAT: [[&str; 12]; 6] = [
    // walk1
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........koeoeok",
        ".........kocpcck",
        "kk.....kkkoooook",
        ".kokkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "...k.k....k.k...",
        "...k.k....k.k...",
    ],
    // walk2
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........koeoeok",
        ".........kocpcck",
        "kk.....kkkoooook",
        ".kokkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "..k...k..k...k..",
        ".k.....k.k....k.",
    ],
    // walk3
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........koeoeok",
        ".........kocpcck",
        "kk.....kkkoooook",
        ".kokkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "...k.k....k.k...",
        "...k.k....k.k...",
    ],
    // walk4
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........koeoeok",
        ".........kocpcck",
        "kk.....kkkoooook",
        ".kokkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "....kk.....kk...",
        "....kk.....kk...",
    ],
    // sit
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........koeoeok",
        ".........kocpcck",
        ".......kkkoooook",
        "..kkkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "...kkk....kkk...",
        "................",
    ],
    // sleep
    [
        "..........k...k.",
        ".........kpk.kpk",
        ".........koooook",
        ".........kokokok",
        ".........kocpcck",
        ".......kkkoooook",
        "..kkkkkooooook..",
        "..kooooooooook..",
        "..kooocccccook..",
        "..kkkkkkkkkkkk..",
        "...kkk....kkk...",
        "................",
    ],
];

/// The cat with all its frames.
pub fn sprite() -> Sprite {
    let palette = vec![
        0x5b3a1eff, // k outline
        0xf4a340ff, // o fur
        0xffe0b0ff, // c cream
        0xff8fa3ff, // p pink
        0x101010ff, // e eyes
    ];
    let index = |ch: char| match ch {
        'k' => 1,
        'o' => 2,
        'c' => 3,
        'p' => 4,
        'e' => 5,
        _ => 0,
    };
    let frames = CAT
        .iter()
        .map(|rows| rows.iter().flat_map(|row| row.chars().map(index)).collect())
        .collect();
    Sprite {
        width: 16,
        height: 12,
        palette,
        frames,
        scale: SCALE,
    }
}
