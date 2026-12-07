// dyna.rs: port of dyna.js (ertdfgcvb), Dyna: a remix of Paul Haeberli's
// Dynadraw (1989, graficaobscura.com/dyna)

use crate::core::buffer::{Buffer, Out};
use crate::modules::num::smoothstep;
use crate::modules::vec2::{add, copy, div, length, mul, sub, vec2, Vec2};
use crate::modules::window::Desktop;
use crate::programs::chars;
use crate::run::{Context, Coord, Cursor, Program, Settings};

const MASS: f64 = 20.0; // Pencil mass
const DAMP: f64 = 0.95; // Pencil damping
const RADIUS: f64 = 15.0; // Pencil radius

pub struct Dyna {
    cols: usize,
    rows: usize,
    dyna: Pencil,
    density: Vec<char>,
    desk: Desktop,
}

impl Dyna {
    pub fn new() -> Self {
        Dyna { cols: 0, rows: 0, dyna: Pencil::new(MASS, DAMP), density: chars(" .:░▒▓█Ñ#+-"), desk: Desktop::new() }
    }
}

impl Program for Dyna {
    fn settings(&self) -> Settings {
        Settings { fps: 60.0, ..Settings::default() }
    }

    fn pre(&mut self, context: &Context, buffer: &mut Buffer) {
        let cursor = context.cursor;

        // Detect window resize
        if self.cols != context.cols || self.rows != context.rows {
            self.cols = context.cols;
            self.rows = context.rows;
            for c in buffer.data.iter_mut() {
                c.value = 0.0;
            }
        }
        let (cols, rows) = (self.cols as f64, self.rows as f64);

        let a = context.metrics.aspect; // Shortcut

        self.dyna.update(&cursor);

        // Calc line between pos and pre
        let points = line(self.dyna.pos, self.dyna.pre);

        for p in points {
            let sx = 0f64.max(p.x - RADIUS) as i64;
            let ex = cols.min(p.x + RADIUS) as i64;
            let sy = 0f64.max(p.y - RADIUS * a).floor() as i64;
            let ey = rows.min(p.y + RADIUS * a).floor() as i64;

            for j in sy..ey {
                for i in sx..ex {
                    let x = p.x - i as f64;
                    let y = (p.y - j as f64) / a;
                    let l = 1.0 - length(Vec2 { x, y }) / RADIUS;
                    let idx = (i + self.cols as i64 * j) as usize;
                    buffer.data[idx].value = buffer.data[idx].value.max(l);
                }
            }
        }
    }

    // Just a renderer
    fn main(&mut self, coord: &Coord, _context: &Context, buffer: &mut Buffer) -> Out {
        let i = coord.index;
        let v = smoothstep(0.0, 0.9, buffer.data[i].value);
        buffer.data[i].value *= 0.99;
        let idx = (v * (self.density.len() - 1) as f64).floor() as usize;
        Out::from(self.density[idx])
    }

    fn post(&mut self, context: &Context, buffer: &mut Buffer) {
        self.desk.update(context, buffer);
    }

    fn desktop(&mut self) -> Option<&mut Desktop> {
        Some(&mut self.desk)
    }
}

// -----------------------------------------------------------------------------

struct Pencil {
    pos: Vec2,
    vel: Vec2,
    pre: Vec2,
    mass: f64,
    damp: f64,
}

impl Pencil {
    fn new(mass: f64, damp: f64) -> Pencil {
        Pencil { pos: vec2(0.0, 0.0), vel: vec2(0.0, 0.0), pre: vec2(0.0, 0.0), mass, damp }
    }
    fn update(&mut self, cursor: &Cursor) {
        let force = sub(vec2(cursor.x, cursor.y), self.pos);
        let acc = div(force, self.mass);
        self.vel = mul(add(self.vel, acc), self.damp);
        self.pre = copy(self.pos);
        self.pos = add(self.pos, self.vel);
    }
}

// -----------------------------------------------------------------------------
// Bresenham's line algorithm
// https://en.wikipedia.org/wiki/Bresenham%27s_line_algorithm
// NOTE: vectors a and b will be floored

fn line(a: Vec2, b: Vec2) -> Vec<Vec2> {
    let mut x0 = a.x.floor() as i64;
    let mut y0 = a.y.floor() as i64;
    let x1 = b.x.floor() as i64;
    let y1 = b.y.floor() as i64;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    let mut points = vec![];

    loop {
        points.push(vec2(x0 as f64, y0 as f64));
        if x0 == x1 && y0 == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0 += sx;
        }
        if e2 <= dx {
            err += dx;
            y0 += sy;
        }
    }
    points
}
