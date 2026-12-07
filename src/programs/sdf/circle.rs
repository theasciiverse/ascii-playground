// circle.rs: port of circle.js (ertdfgcvb), Circle: a smooth circle drawn
// with exp()

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::{css, Rgb};
use crate::modules::vec2::{length, Vec2};
use crate::programs::chars;
use crate::run::{Context, Coord, Program, Settings};

// sort('/\\MXYZabc!?=-. ', 'Simple Console'): the chars by ink coverage,
// densest first. The page measures them in the playground's font, which is not
// in this repository; this order was measured the same way in DejaVu Sans Mono
// (asciiverse/inksort.py).
const DENSITY: &str = "MbaZXYc=?/\\!-. ";

pub struct Circle {
    density: Vec<char>,
    black: Rgb,
    white: Rgb,
}

impl Circle {
    pub fn new() -> Self {
        Circle { density: chars(DENSITY), black: css("black"), white: css("white") }
    }
}

impl Program for Circle {
    fn settings(&self) -> Settings {
        Settings { fps: 60.0, ..Settings::default() }
    }

    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let t = context.time * 0.002;
        let m = context.cols.min(context.rows) as f64;
        let a = context.metrics.aspect;

        let st = Vec2 {
            x: 2.0 * (coord.x as f64 - context.cols as f64 / 2.0) / m * a,
            y: 2.0 * (coord.y as f64 - context.rows as f64 / 2.0) / m,
        };

        let radius = t.cos() * 0.4 + 0.5;
        let d = sd_circle(st, radius);
        let c = 1.0 - (-5.0 * d.abs()).exp();
        let index = (c * self.density.len() as f64).floor() as usize;

        Out {
            char: if coord.x % 2 == 1 { Some('│') } else { self.density.get(index).copied() },
            background_color: Some(self.black),
            color: Some(self.white),
            font_weight: None,
        }
    }
}

// Signed distance functions by Inigo Quilez:
// https://iquilezles.org/articles/distfunctions2d

fn sd_circle(p: Vec2, radius: f64) -> f64 {
    length(p) - radius
}
