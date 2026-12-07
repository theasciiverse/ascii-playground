// ernst.rs: port of ernst.js (nkint), oeö: inspired by Ernst Jandl, 1964

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::{css, Rgb};
use crate::modules::num::smoothstep;
use crate::modules::vec2::{add, length, vec2, Vec2};
use crate::modules::window::Desktop;
use crate::run::{Context, Coord, Program};
use std::f64::consts::PI;

fn polygon(center: Vec2, edges: f64, time: f64) -> f64 {
    // from https://observablehq.com/@riccardoscalco/draw-regular-polygons-by-means-of-functions
    let p = center;
    let n = edges;
    let a = (p.x.atan2(p.y) + 2.0 + time * PI) / (2. * PI);
    let b = ((a * n).floor() + 0.5) / n;
    let c = length(p) * ((a - b) * 2. * PI).cos();
    smoothstep(0.3, 0.31, c)
}

pub struct Ernst {
    colors: [Rgb; 4],
    desk: Desktop,
}

const CHARS: [char; 4] = [' ', 'e', 'o', 'ö'];

impl Ernst {
    pub fn new() -> Self {
        Ernst { colors: [css("white"), css("#527EA8"), css("#BB2A1C"), css("#DFA636")], desk: Desktop::new() }
    }
}

impl Program for Ernst {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let m = context.cols.max(context.rows) as f64;
        let a = context.metrics.aspect;

        let st = Vec2 {
            x: 2.0 * (coord.x as f64 - context.cols as f64 / 2.0) / m,
            y: 2.0 * (coord.y as f64 - context.rows as f64 / 2.0) / m / a,
        };

        let center_t = add(st, vec2(0.0, (context.time * 0.0021).cos() * 0.5));
        let color_t = polygon(center_t, 3.0, context.time * 0.0002);

        let triangle = if color_t <= 0.1 { 1 } else { 0 };

        let center_q = add(st, vec2((context.time * 0.0023).cos() * 0.5, 0.0));
        let color_q = polygon(center_q, 4.0, -context.time * 0.0004);
        let quadrato = if color_q <= 0.1 { 2 } else { 0 };
        let i = triangle + quadrato;

        Out { char: Some(CHARS[i]), color: Some(self.colors[i]), background_color: None, font_weight: Some(100) }
    }

    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        self.desk.update(context, buffer);
    }

    fn desktop(&mut self) -> Option<&mut Desktop> {
        Some(&mut self.desk)
    }
}
