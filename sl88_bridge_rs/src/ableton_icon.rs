//! 32x32 RGB565 Ableton Live logo icon for the SL88 GT RAM icon slot (Group 0x7F).

use crate::sl_protocol::{rgb8_to_565, ICON_HEIGHT, ICON_WIDTH};

const fn generate_ableton_icon() -> [u16; ICON_WIDTH * ICON_HEIGHT] {
    let bg_outer = rgb8_to_565(24, 28, 36);
    let bg_badge = rgb8_to_565(36, 42, 54);
    let border = rgb8_to_565(76, 86, 106);
    let fg_bar = rgb8_to_565(255, 255, 255);

    let mut pixels = [0u16; ICON_WIDTH * ICON_HEIGHT];
    let mut y = 0usize;
    while y < ICON_HEIGHT {
        let mut x = 0usize;
        while x < ICON_WIDTH {
            let dx: i32 = if x < 4 {
                (4 - x) as i32
            } else if x > 27 {
                (x - 27) as i32
            } else {
                0
            };
            let dy: i32 = if y < 4 {
                (4 - y) as i32
            } else if y > 27 {
                (y - 27) as i32
            } else {
                0
            };
            let dist_sq = dx * dx + dy * dy;

            let color = if dist_sq > 18 {
                bg_outer
            } else if dist_sq >= 13 || x == 0 || x == 31 || y == 0 || y == 31 {
                border
            } else {
                let is_vert = (y >= 9 && y <= 22)
                    && (x == 5 || x == 6 || x == 8 || x == 9 || x == 11 || x == 12 || x == 14 || x == 15);
                let is_horiz = (x >= 18 && x <= 26)
                    && (y == 9 || y == 10 || y == 13 || y == 14 || y == 17 || y == 18 || y == 21 || y == 22);
                if is_vert || is_horiz {
                    fg_bar
                } else {
                    bg_badge
                }
            };
            pixels[y * ICON_WIDTH + x] = color;
            x += 1;
        }
        y += 1;
    }
    pixels
}

pub static ABLETON_ICON_565: [u16; ICON_WIDTH * ICON_HEIGHT] = generate_ableton_icon();
