// chromaspiral.rs: port of chromaspiral.js (ertdfgcvb), Chroma Spiral, a
// Shadertoy port inspired by a shader by scry (shadertoy.com/view/tdsyRf)

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::Rgb;
use crate::modules::num::map;
use crate::modules::vec2::{add, length, mul, rot, sub, vec2, Vec2};
use crate::programs::{chars, colors};
use crate::run::{Context, Coord, Program};

pub struct Chromaspiral {
    density: Vec<char>,
    colors: Vec<Rgb>,
}

impl Chromaspiral {
    pub fn new() -> Self {
        Chromaspiral {
            density: chars("#Wabc:+-. "),
            colors: colors(&["deeppink", "black", "red", "blue", "orange", "yellow"]),
        }
    }
}

impl Program for Chromaspiral {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let t = context.time * 0.0002;
        let m = context.cols.min(context.rows) as f64;
        let a = context.metrics.aspect;

        let mut st = Vec2 {
            x: 2.0 * (coord.x as f64 - context.cols as f64 / 2.0) / m * a,
            y: 2.0 * (coord.y as f64 - context.rows as f64 / 2.0) / m,
        };

        for i in 0..3 {
            let o = (i * 3) as f64;
            let v = vec2((t * 3.0 + o).sin(), (t * 2.0 + o).cos());
            st = add(st, v);

            let ang = -t + length(sub(st, 0.5));
            st = rot(st, ang);
        }

        st = mul(st, 0.6);

        let s = t.cos() * 2.0;
        let mut c = (st.x * 3.0 + s).sin() + (st.y * 21.0).sin();
        c = map((c * 0.5).sin(), -1.0, 1.0, 0.0, 1.0);

        let index = (c * (self.density.len() - 1) as f64).floor() as usize;
        let color = (c * (self.colors.len() - 1) as f64).floor() as usize;

        Out {
            char: Some(self.density[index]),
            color: Some(self.colors[color]),
            ..Out::default()
        }
    }
}

