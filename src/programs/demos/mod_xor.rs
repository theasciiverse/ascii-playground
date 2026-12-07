// mod_xor.rs: port of mod_xor.js (ertdfgcvb), Mod Xor: patterns obtained
// through modulo and xor, inspired by a tweet by @ntsutae

use crate::core::buffer::{Buffer, Out};
use crate::modules::window::Desktop;
use crate::programs::chars;
use crate::run::{Context, Coord, Program};

pub struct ModXor {
    pattern: Vec<char>,
    desk: Desktop,
}

impl ModXor {
    pub fn new() -> Self {
        ModXor { pattern: chars("└┧─┨┕┪┖┫┘┩┙┪━"), desk: Desktop::new() }
    }
}

impl Program for ModXor {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        // JS bitwise operators work on 32-bit integers
        let t1 = (context.frame / 2) as i32;
        let t2 = (context.frame / 128) as i32;
        let x = coord.x as i32;
        let y = coord.y as i32 + t1;
        let m = t2 * 2 % 30 + 31;
        let i = ((x + y) ^ (x - y)) % m & 1;
        let c = ((t2 + i) as usize) % self.pattern.len();
        Out::from(self.pattern[c])
    }

    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        self.desk.update(context, buffer);
    }

    fn desktop(&mut self) -> Option<&mut Desktop> {
        Some(&mut self.desk)
    }
}
