// wobbly.rs: port of wobbly.js (ertdfgcvb), Wobbly: donuts drawn with SDF

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::{css, Rgb};
use crate::modules::num::{fract, map, smoothstep};
use crate::modules::vec2::{length, rot, Vec2};
use crate::modules::window::Desktop;
use crate::programs::chars;
use crate::run::{Context, Coord, Program};

pub struct Wobbly {
    density: Vec<char>,
    orangered: Rgb,
    royalblue: Rgb,
    desk: Desktop,
}

impl Wobbly {
    pub fn new() -> Self {
        Wobbly { density: chars("▀▄▚▐─═0123.+?"), orangered: css("orangered"), royalblue: css("royalblue"), desk: Desktop::new() }
    }
}

impl Program for Wobbly {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let (cols, rows) = (context.cols as f64, context.rows as f64);
        let t = context.time * 0.001;
        let m = cols.min(rows);
        let a = context.metrics.aspect;

        let mut st = Vec2 { x: 2.0 * (coord.x as f64 - cols / 2.0) / m * a, y: 2.0 * (coord.y as f64 - rows / 2.0) / m };

        st = rot(st, 0.6 * (0.62 * t).sin() * length(st) * 2.5);
        st = rot(st, t * 0.2);

        let s = map(t.sin(), -1.0, 1.0, 0.5, 1.8);
        let pt = Vec2 { x: fract(st.x * s) - 0.5, y: fract(st.y * s) - 0.5 };

        let r = 0.5 * (0.5 * t + st.x * 0.2).sin() + 0.5;

        let d = sd_circle(pt, r);

        let width = 0.05 + 0.3 * t.sin();

        let k = smoothstep(width, width + 0.2, (10.0 * d + t).sin());
        let c = (1.0 - (-3.0 * d.abs()).exp()) * k;

        let index = (c * (self.density.len() - 1) as f64).floor() as usize;

        Out {
            char: Some(self.density[index]),
            color: Some(if k == 0.0 { self.orangered } else { self.royalblue }),
            ..Out::default()
        }
    }

    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        self.desk.update(context, buffer);
    }

    fn desktop(&mut self) -> Option<&mut Desktop> {
        Some(&mut self.desk)
    }
}

// Signed distance functions by Inigo Quilez:
// https://iquilezles.org/articles/distfunctions2d

fn sd_circle(p: Vec2, radius: f64) -> f64 {
    length(p) - radius
}
