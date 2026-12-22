//! How npm `qrcode` scores a mask. `qrcodegen` reads the standard slightly differently and
//! would sometimes pick another one.

use qrcodegen::QrCode;

const RUN_LENGTH: u32 = 5;
const RUN_SCORE: u32 = 3;
const BLOCK_SCORE: u32 = 3;
const FINDER_SCORE: u32 = 40;
const BALANCE_SCORE: u32 = 10;

/// Eleven modules that look like part of a finder pattern, with the light side after or before.
const FINDER_LIKE: [u32; 2] = [0b101_1101_0000, 0b000_0101_1101];
const FINDER_BITS: i32 = 11;
const FINDER_WINDOW: u32 = 0x7FF;

pub(super) fn penalty(code: &QrCode) -> u32 {
    let size = code.size();
    let lines: u32 = (0..size)
        .map(|line| {
            line_penalty(size, |at| code.get_module(at, line))
                + line_penalty(size, |at| code.get_module(line, at))
        })
        .sum();
    lines + block_penalty(code) + balance_penalty(code)
}

fn line_penalty(size: i32, module: impl Fn(i32) -> bool) -> u32 {
    let run_score = |run: u32| {
        if run >= RUN_LENGTH {
            RUN_SCORE + run - RUN_LENGTH
        } else {
            0
        }
    };
    let mut score = 0;
    let mut run = 0;
    let mut previous = None;
    let mut window = 0;
    for at in 0..size {
        let dark = module(at);
        if previous == Some(dark) {
            run += 1;
        } else {
            score += run_score(run);
            previous = Some(dark);
            run = 1;
        }
        window = (window << 1) & FINDER_WINDOW | u32::from(dark);
        if at + 1 >= FINDER_BITS && FINDER_LIKE.contains(&window) {
            score += FINDER_SCORE;
        }
    }
    score + run_score(run)
}

fn block_penalty(code: &QrCode) -> u32 {
    let last = code.size() - 1;
    let is_block = |row: i32, col: i32| {
        let first = code.get_module(col, row);
        [(col + 1, row), (col, row + 1), (col + 1, row + 1)]
            .iter()
            .all(|&(x, y)| code.get_module(x, y) == first)
    };
    let blocks = |row| {
        (0..last)
            .map(|col| u32::from(is_block(row, col)))
            .sum::<u32>()
    };
    (0..last).map(blocks).sum::<u32>() * BLOCK_SCORE
}

fn balance_penalty(code: &QrCode) -> u32 {
    let size = code.size();
    let dark: u32 = (0..size)
        .map(|y| {
            (0..size)
                .map(|x| u32::from(code.get_module(x, y)))
                .sum::<u32>()
        })
        .sum();
    // Steps of five percent away from half, rounded up from the dark side.
    let steps = (dark * 20).div_ceil(size.pow(2).unsigned_abs());
    steps.abs_diff(10) * BALANCE_SCORE
}
