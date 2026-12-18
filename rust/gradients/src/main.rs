use std::f32::consts::PI;
use std::thread::sleep;
use std::time::Duration;

const SQUARE_HI: char = '\u{2580}';
const SQUARE_LO: char = '\u{2584}';

#[allow(nonstandard_style)]
fn main() {
    let scale  = 10.0;
    let width  = 10.0 * scale;
    let height = 10.0 * scale;

    let mut angle = 0.0;
    const step: f32 = 2.0 * PI / 3.0;
    loop {
        let x1 = f32::cos(angle + step * 0.0) * width  * 0.5 + width  * 0.5;
        let y1 = f32::sin(angle + step * 0.0) * height * 0.5 + height * 0.5;
        let x2 = f32::cos(angle + step * 1.0) * width  * 0.5 + width  * 0.5;
        let y2 = f32::sin(angle + step * 1.0) * height * 0.5 + height * 0.5;
        let x3 = f32::cos(angle + step * 2.0) * width  * 0.5 + width  * 0.5;
        let y3 = f32::sin(angle + step * 2.0) * height * 0.5 + height * 0.5;

        let (r1, g1, b1) = (255.0,   0.0,   0.0);
        let (r2, g2, b2) = (  0.0, 255.0,   0.0);
        let (r3, g3, b3) = (  0.0,   0.0, 255.0);

        // Start synchronized update:
        print!("\x1b[?2026h");
        let mut y = 0.0;
        while y <= height {
            print!("\x1b[2K");
            let mut x = 0.0;
            while x <= width {
                let detA = (x1 - x3) * (y2 - y3) - (x2 - x3) * (y1 - y3);
                let get_col = |y| {
                    let u1 = (y2 - y3) * (x - x3) / detA - (x2 - x3) * (y - y3) / detA;
                    let u2 = (x1 - x3) * (y - y3) / detA - (y1 - y3) * (x - x3) / detA;
                    let u3 = 1.0 - u1 - u2;

                    if !(0.0 <= u1 && u1 <= 1.0 && 0.0 <= u2 && u2 <= 1.0 && 0.0 <= u3 && u3 <= 1.0) {
                        None
                    } else {
                        let r = (u1 * r1 + u2 * r2 + u3 * r3) as u8;
                        let g = (u1 * g1 + u2 * g2 + u3 * g3) as u8;
                        let b = (u1 * b1 + u2 * b2 + u3 * b3) as u8;
                        Some((r, g, b))
                    }
                };
                let hi = get_col(y);
                let lo = get_col(y + 1.0);

                match (hi, lo) {
                    (Some((rh, gh, bh)), Some((rl, gl, bl))) => {
                        print!("\x1b[38;2;{rh};{gh};{bh};48;2;{rl};{gl};{bl}m{SQUARE_HI}");
                    }
                    (Some((rh, gh, bh)), None) => {
                        print!("\x1b[38;2;{rh};{gh};{bh}m{SQUARE_HI}");
                    }
                    (None, Some((rl, gl, bl))) => {
                        print!("\x1b[38;2;{rl};{gl};{bl}m{SQUARE_LO}");
                    }
                    (None, None) => {
                        // only move cursor
                        print!("\x1b[C");
                    }
                }
                x += 1.0;
            }
            println!("\x1b[39;49m");
            y += 2.0;
        }
        // Move cursor up and end synchronized update
        print!("\x1b[{}A\x1b[?2026l", height / 2.0 + 1.0);
        angle += 0.04;
        sleep(Duration::from_millis(16));
    }
}
