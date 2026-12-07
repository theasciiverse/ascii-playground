// sinsin_wave.rs: port of sinsin_wave.js (ertdfgcvb), Sin Sin, wave variation

use crate::core::buffer::{Buffer, Out};
use crate::modules::window::Desktop;
use crate::programs::chars;
use crate::run::{Context, Coord, Program};

pub struct SinsinWave {
    pattern: Vec<char>,
    desk: Desktop,
}

impl SinsinWave {
    pub fn new() -> Self {
        SinsinWave { pattern: chars("┌┘└┐╰╮╭╯"), desk: Desktop::new() }
    }
}

impl Program for SinsinWave {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let t = context.time * 0.0005;
        let x = coord.x as f64;
        let y = coord.y as f64;
        let o = (y * x * t.sin() * 0.003 + y * 0.01 + t).sin() * 20.0;
        let i = (x + y + o).abs().round() as usize % self.pattern.len();
        Out::from(self.pattern[i])
    }

    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        self.desk.update(context, buffer);
    }

    fn desktop(&mut self) -> Option<&mut Desktop> {
        Some(&mut self.desk)
    }
}
