// num.rs: port of num.js, GLSL scalar functions and numeric helpers

// -- GLSL built-ins -----------------------------------------------------------

pub fn fract(x: f64) -> f64 {
    x - x.floor()
}

// Floored modulo: positive for negative x, unlike %
pub fn r#mod(x: f64, y: f64) -> f64 {
    x - y * (x / y).floor()
}

pub fn clamp(x: f64, min: f64, max: f64) -> f64 {
    if x < min {
        min
    } else if x > max {
        max
    } else {
        x
    }
}

pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        0.0
    }
}

pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a * (1.0 - t) + b * t
}

pub fn step(edge: f64, x: f64) -> f64 {
    if x < edge {
        0.0
    } else {
        1.0
    }
}

pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64 {
    let t = clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// -- Not GLSL -----------------------------------------------------------------

// Maps v from [inA, inB] to [outA, outB]
pub fn map(v: f64, in_a: f64, in_b: f64, out_a: f64, out_b: f64) -> f64 {
    out_a + (out_b - out_a) * ((v - in_a) / (in_b - in_a))
}
