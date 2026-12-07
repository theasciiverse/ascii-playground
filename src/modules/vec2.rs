// vec2.rs: port of vec2.js, 2D vector functions, GLSL style. The JS functions
// take an optional `out`; here they return the result (`add(st, v, st)` in
// JS is `st = add(st, v)`). Where JS takes "a vector or a number", so do
// these, through `Operand`.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

pub trait Operand: Copy {
    fn xy(self) -> (f64, f64);
}
impl Operand for f64 {
    fn xy(self) -> (f64, f64) {
        (self, self)
    }
}
impl Operand for Vec2 {
    fn xy(self) -> (f64, f64) {
        (self.x, self.y)
    }
}

pub fn vec2(x: f64, y: f64) -> Vec2 {
    Vec2 { x, y }
}

pub fn copy(a: Vec2) -> Vec2 {
    a
}

// -- Component-wise, b can be a number ---------------------------------------

pub fn add<B: Operand>(a: Vec2, b: B) -> Vec2 {
    let (bx, by) = b.xy();
    vec2(a.x + bx, a.y + by)
}

pub fn sub<B: Operand>(a: Vec2, b: B) -> Vec2 {
    let (bx, by) = b.xy();
    vec2(a.x - bx, a.y - by)
}

pub fn mul<B: Operand>(a: Vec2, b: B) -> Vec2 {
    let (bx, by) = b.xy();
    vec2(a.x * bx, a.y * by)
}

pub fn div<B: Operand>(a: Vec2, b: B) -> Vec2 {
    let (bx, by) = b.xy();
    vec2(a.x / bx, a.y / by)
}

pub fn floor(a: Vec2) -> Vec2 {
    vec2(a.x.floor(), a.y.floor())
}

pub fn fract(a: Vec2) -> Vec2 {
    vec2(a.x - a.x.floor(), a.y - a.y.floor())
}

// -- Geometry ----------------------------------------------------------------

pub fn dot(a: Vec2, b: Vec2) -> f64 {
    a.x * b.x + a.y * b.y
}

pub fn length(a: Vec2) -> f64 {
    (a.x * a.x + a.y * a.y).sqrt()
}

pub fn distance(a: Vec2, b: Vec2) -> f64 {
    dist_sq(a, b).sqrt()
}

pub fn dist_sq(a: Vec2, b: Vec2) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx * dx + dy * dy
}

pub fn rot(a: Vec2, ang: f64) -> Vec2 {
    let s = ang.sin();
    let c = ang.cos();
    vec2(a.x * c - a.y * s, a.x * s + a.y * c)
}
