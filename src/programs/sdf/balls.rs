// balls.rs: port of balls.js (ertdfgcvb), Balls: smooth SDF balls

use crate::core::buffer::{Buffer, Out};
use crate::modules::num::{clamp, map, mix};
use crate::modules::vec2::{length, Vec2};
use crate::programs::{at, chars};
use crate::run::{Context, Coord, Program};
use std::f64::consts::PI;

pub struct Balls {
    density: Vec<char>,
}

impl Balls {
    pub fn new() -> Self {
        Balls { density: chars("#ABC|/:÷×+-=?*· ") }
    }
}

impl Program for Balls {
    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let t = context.time * 0.001 + 10.0;
        let m = context.cols.min(context.rows) as f64;
        let a = context.metrics.aspect;

        let st = Vec2 {
            x: 2.0 * (coord.x as f64 - context.cols as f64 / 2.0) / m * a,
            y: 2.0 * (coord.y as f64 - context.rows as f64 / 2.0) / m,
        };

        let s = map((t * 0.5).sin(), -1.0, 1.0, 0.0, 0.9);

        let mut d = f64::MAX;

        let num = 12;
        for i in 0..num {
            let (fi, fnum) = (i as f64, num as f64);
            let r = map((t * 0.95 * (fi + 1.0) / (fnum + 1.0)).cos(), -1.0, 1.0, 0.1, 0.3);
            let x = map((t * 0.23 * (fi / fnum * PI + PI)).cos(), -1.0, 1.0, -1.2, 1.2);
            let y = map((t * 0.37 * (fi / fnum * PI + PI)).sin(), -1.0, 1.0, -1.2, 1.2);
            let f = transform(st, Vec2 { x, y }, t);
            d = op_smooth_union(d, sd_circle(f, r), s);
        }

        let c = 1.0 - (-3.0 * d.abs()).exp();

        let index = (c * self.density.len() as f64).floor();

        at(&self.density, index)
    }
}

fn transform(p: Vec2, trans: Vec2, rot: f64) -> Vec2 {
    let s = (-rot).sin();
    let c = (-rot).cos();
    let dx = p.x - trans.x;
    let dy = p.y - trans.y;
    Vec2 { x: dx * c - dy * s, y: dx * s + dy * c }
}

// Signed distance functions by Inigo Quilez:
// https://iquilezles.org/articles/distfunctions2d

fn sd_circle(p: Vec2, radius: f64) -> f64 {
    length(p) - radius
}

fn op_smooth_union(d1: f64, d2: f64, k: f64) -> f64 {
    let h = clamp(0.5 + 0.5 * (d2 - d1) / k, 0.0, 1.0);
    mix(d2, d1, h) - k * h * (1.0 - h)
}
