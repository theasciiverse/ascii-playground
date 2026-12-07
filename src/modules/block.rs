// block.rs: port of write() from block.js, for strings: each line of the
// text written into the buffer from x, y; spaces are written too (a string
// is not a block with transparent spaces). `style` is set under every char.

use crate::core::buffer::{Buffer, Out};

pub fn write(buffer: &mut Buffer, source: &str, x: f64, y: f64, style: Option<Out>) {
    let x = x.round();
    let y = y.round();
    for (j, line) in source.split('\n').enumerate() {
        for (i, c) in line.chars().enumerate() {
            let (px, py) = (x + i as f64, y + j as f64);
            if let Some(s) = style {
                buffer.set(px, py, s);
            }
            buffer.set(px, py, Out::from(c));
        }
    }
}
