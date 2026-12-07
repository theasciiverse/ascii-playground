// box_fun.rs: port of box_fun.js (ertdfgcvb), Box fun: Jenny Holzer,
// Truisms (1977 to 79)

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::css;
use crate::modules::window::{panel, Style};
use crate::run::{Context, Coord, Program};

const QUOTE: &str = "REPETITION IS THE BEST WAY TO LEARN";
const W: i64 = 17;
const H: i64 = 5;
const GAP_X: i64 = 4;
const GAP_Y: i64 = 2;

pub struct BoxFun {
    style: Style,
    quote: Vec<char>,
}

impl BoxFun {
    pub fn new() -> Self {
        let style = Style {
            width: W,
            height: H,
            padding_x: 2,
            padding_y: 1,
            color: Some(css("black")),
            background_color: Some(css("white")),
            border: "double",
            shadow: 0.2,
            ..Style::default()
        };
        BoxFun { style, quote: QUOTE.chars().collect() }
    }
}

impl Program for BoxFun {
    fn main(&mut self, coord: &Coord, _context: &Context, _buffer: &mut Buffer) -> Out {
        // Background pattern for the desktop
        Out::from(if (coord.x + coord.y) % 2 == 1 { '·' } else { ' ' })
    }

    // Panels drawn each frame over the output
    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        let (cols, rows) = (context.cols as i64, context.rows as i64);
        let t = context.time * 0.006;
        let num_x = (cols - 6).div_euclid(W + GAP_X);
        let num_y = (rows - 4).div_euclid(H + GAP_Y);
        let margin_x = (cols - num_x * (W + GAP_X) + GAP_X).div_euclid(2);
        let margin_y = (rows - num_y * (H + GAP_Y) + GAP_Y).div_euclid(2);

        for j in 0..num_y {
            for i in 0..num_x {
                let k = (i + j) as f64;
                let x = margin_x + i * (W + GAP_X) + ((k * 0.6 + t).sin() * GAP_X as f64).floor() as i64;
                let y = margin_y + j * (H + GAP_Y) + ((k * 0.6 + t).cos() * GAP_Y as f64).floor() as i64;
                let title = self.quote[((i + j * num_x) as usize) % self.quote.len()].to_string();
                let style = Style { title, ..self.style.clone() };
                panel(buffer, &format!("pos: {x}×{y}"), x, y, &style);
            }
        }
    }
}
