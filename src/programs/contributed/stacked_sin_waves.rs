// stacked_sin_waves.rs: port of stacked_sin_waves.js (Raurir), Stacked sin
// waves: "noob at frag shaders"

use crate::core::buffer::{Buffer, Out};
use crate::programs::chars;
use crate::run::{Context, Coord, Program};

pub struct StackedSinWaves {
    chars: Vec<char>,
}

impl StackedSinWaves {
    pub fn new() -> Self {
        StackedSinWaves { chars: chars("█▓▒░ ") }
    }
}

impl Program for StackedSinWaves {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let t = context.time * 0.002;
        let x = coord.x as f64;
        let y = coord.y as f64;
        let v0 = context.cols as f64 / 4.0 + wave(t, y, [0.15, 0.13, 0.37], [10.0, 8.0, 5.0]) * 0.9;
        let v1 = v0 + wave(t, y, [0.12, 0.14, 0.27], [3.0, 6.0, 5.0]) * 0.8;
        let v2 = v1 + wave(t, y, [0.089, 0.023, 0.217], [2.0, 4.0, 2.0]) * 0.3;
        let v3 = v2 + wave(t, y, [0.167, 0.054, 0.147], [4.0, 6.0, 7.0]) * 0.4;
        let i = if x > v3 {
            4
        } else if x > v2 {
            3
        } else if x > v1 {
            2
        } else if x > v0 {
            1
        } else {
            0
        };

        Out::from(self.chars[i])
    }
}

fn wave(t: f64, y: f64, seeds: [f64; 3], amps: [f64; 3]) -> f64 {
    ((t + y * seeds[0]).sin() + 1.0) * amps[0] + ((t + y * seeds[1]).sin() + 1.0) * amps[1] + (t + y * seeds[2]).sin() * amps[2]
}
