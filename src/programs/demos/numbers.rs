// numbers.rs: port of numbers.js (ertdfgcvb), Numbers: fun with integers

use crate::core::buffer::{Buffer, Out};
use crate::modules::num::map;
use crate::modules::palettes::{cga, Entry};
use crate::run::{Context, Coord, Program, Settings};

const INTS: [u32; 10] = [488162862, 147460255, 487657759, 1042482734, 71662658, 1057949230, 487540270, 1041305872, 488064558, 488080430];

const NUM_X: f64 = 5.0; // number width
const NUM_Y: f64 = 6.0; // number height
const SPACING_X: f64 = 2.0; // spacing, after scale
const SPACING_Y: f64 = 1.0;

fn bit(n: u32, k: u32) -> usize {
    (n >> k & 1) as usize
}

pub struct Numbers {
    cga: Vec<Entry>,
}

impl Numbers {
    pub fn new() -> Self {
        // Remove some colors (backwards, in place) from the CGA palette
        let mut cga = cga();
        cga.remove(10);
        cga.remove(4);
        cga.remove(2);
        cga.remove(0);
        Numbers { cga }
    }
}

impl Program for Numbers {
    fn settings(&self) -> Settings {
        Settings::default().background("black")
    }

    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let f = context.frame as f64;

        let scale = map((f * 0.01).sin(), -1.0, 1.0, 0.99, context.rows as f64 / NUM_Y);

        let x = coord.x as f64 / scale;
        let y = coord.y as f64 / scale;

        let sx = NUM_X + SPACING_X / scale;
        let sy = NUM_Y + SPACING_Y / scale;
        let cx = (x / sx).floor(); // cell X
        let cy = (y / sy).floor(); // cell Y

        let offs = map((f * 0.012 + (cy * 0.5)).sin(), -1.0, 1.0, 0.0, 100.0).round();
        let num = ((cx + cy + offs) % 10.0) as usize;

        let nx = (x % sx).floor();
        let ny = (y % sy).floor();

        let char = if nx < NUM_X && ny < NUM_Y {
            bit(INTS[num], ((NUM_X - nx - 1.0) + (NUM_Y - ny - 1.0) * NUM_X) as u32)
        } else {
            0
        };

        let color = num % self.cga.len();
        Out {
            char: Some(['.', '▇'][char]),
            color: Some(if char == 1 { self.cga[color].hex() } else { self.cga[5].hex() }),
            ..Out::default()
        }
    }
}
