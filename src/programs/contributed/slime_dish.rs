// slime_dish.rs: port of slime_dish.js (zspotter), a low-res physarum slime
// mold simulation. Press and hold to magnify.

use crate::core::buffer::{Buffer, Out};
use crate::modules::vec2 as v2;
use crate::modules::vec2::Vec2;
use crate::run::{Context, Coord, Cursor, Program, Settings};
use std::f64::consts::PI;

// Environment
const WIDTH: usize = 400;
const HEIGHT: usize = 400;
const NUM_AGENTS: usize = 1500;
const DECAY: f32 = 0.9;
const MIN_CHEM: f32 = 0.0001;

// Agents
const SENS_ANGLE: f64 = 45.0 * PI / 180.0;
const SENS_DIST: f64 = 9.0;
const AGT_SPEED: f64 = 1.0;
const AGT_ANGLE: f64 = 45.0 * PI / 180.0;
const DEPOSIT: f32 = 1.0;

// Rendering
const TEXTURE: [&str; 2] = ["  ``^@", " ..„v0"];
const OOB: char = ' ';

#[derive(Default)]
pub struct SlimeDish {
    chem: Vec<f32>,
    wip: Vec<f32>,
    agents: Vec<Agent>,
    view_scale: Vec2,
    view_focus: Vec2,
    texture: Vec<Vec<char>>,
}

impl SlimeDish {
    pub fn new() -> SlimeDish {
        SlimeDish { texture: TEXTURE.iter().map(|t| t.chars().collect()).collect(), ..Default::default() }
    }

    fn boot(&mut self, context: &Context) {
        self.chem = vec![0.0; HEIGHT * WIDTH];
        self.wip = vec![0.0; HEIGHT * WIDTH];

        self.agents = vec![];
        for _ in 0..NUM_AGENTS {
            self.agents.push(Agent::new(
                // Random position
                v2::mul(v2::add(v2::mul(rand_circle(), 0.5), 1.0), 0.5 * WIDTH as f64),
                // Random direction
                v2::rot(v2::vec2(1.0, 0.0), fastrand::f64() * 2.0 * PI),
            ));
        }

        self.view_scale = Vec2 { y: 100.0 / context.metrics.aspect, x: 100.0 };
        self.view_focus = Vec2 { y: 0.5, x: 0.5 };
    }

    fn update_view(&mut self, cursor: &Cursor, context: &Context) {
        let target_scale = if cursor.pressed {
            // 1 display char = 1 grid cell
            Vec2 { y: 1.0 / context.metrics.aspect, x: 1.0 }
        } else if context.rows as f64 / context.metrics.aspect < context.cols as f64 {
            // Fit whole grid on wide window
            Vec2 {
                y: 1.1 * WIDTH as f64 / context.rows as f64,
                x: 1.1 * WIDTH as f64 / context.rows as f64 * context.metrics.aspect,
            }
        } else {
            // Fit whole grid on tall window
            Vec2 {
                y: 1.1 * WIDTH as f64 / context.cols as f64 / context.metrics.aspect,
                x: 1.1 * WIDTH as f64 / context.cols as f64,
            }
        };

        if self.view_scale != target_scale {
            self.view_scale.y += 0.1 * (target_scale.y - self.view_scale.y);
            self.view_scale.x += 0.1 * (target_scale.x - self.view_scale.x);
        }

        let target_focus = if !cursor.pressed {
            Vec2 { y: 0.5, x: 0.5 }
        } else {
            Vec2 { y: cursor.y / context.rows as f64, x: cursor.x / context.cols as f64 }
        };
        if self.view_focus != target_focus {
            self.view_focus.y += 0.1 * (target_focus.y - self.view_focus.y);
            self.view_focus.x += 0.1 * (target_focus.x - self.view_focus.x);
        }
    }
}

impl Program for SlimeDish {
    fn settings(&self) -> Settings {
        Settings::default().background("black").color("white")
    }

    fn pre(&mut self, context: &Context, _buffer: &mut Buffer) {
        let cursor = context.cursor;
        if self.chem.is_empty() {
            self.boot(context);
        }
        // Diffuse & decay
        for row in 0..HEIGHT {
            for col in 0..WIDTH {
                let mut val = DECAY * blur(row, col, &self.chem);
                if val < MIN_CHEM {
                    val = 0.0;
                }
                self.wip[row * HEIGHT + col] = val;
            }
        }
        std::mem::swap(&mut self.chem, &mut self.wip);

        // Sense, rotate, and move
        let is_scattering = (context.frame as f64 / 150.0).sin() > 0.8;
        for agent in self.agents.iter_mut() {
            agent.scatter = is_scattering;
            agent.react(&self.chem);
        }

        // Deposit
        for agent in self.agents.iter() {
            agent.deposit(&mut self.chem);
        }

        // Update view params
        self.update_view(&cursor, context);
    }

    fn main(&mut self, coord: &Coord, context: &Context, _buffer: &mut Buffer) -> Out {
        let (view_focus, view_scale) = (self.view_focus, self.view_scale);

        // A down and upscaling algorithm based on nearest-neighbor image scaling.

        let offset = Vec2 {
            y: (view_focus.y * (HEIGHT as f64 - view_scale.y * context.rows as f64)).floor(),
            x: (view_focus.x * (WIDTH as f64 - view_scale.x * context.cols as f64)).floor(),
        };

        // The "nearest neighbor"
        let sample_from = Vec2 {
            y: offset.y + (coord.y as f64 * view_scale.y).floor(),
            x: offset.x + (coord.x as f64 * view_scale.x).floor(),
        };

        // The next nearest-neighbor cell, which we look up to the border of
        let sample_to = Vec2 {
            y: offset.y + ((coord.y + 1) as f64 * view_scale.y).floor(),
            x: offset.x + ((coord.x + 1) as f64 * view_scale.x).floor(),
        };

        if !bounded(sample_from) || !bounded(sample_to) {
            return Out::from(OOB);
        }

        // When upscaling, sample W/H may be 0
        let sample_h = 1.0f64.max(sample_to.y - sample_from.y) as i64;
        let sample_w = 1.0f64.max(sample_to.x - sample_from.x) as i64;

        // Combine all cells in [sampleFrom, sampleTo) into a single value.
        // For this case, the value half way between the average and max works well.
        let mut max = 0.0f64;
        let mut sum = 0.0f64;
        let (fx, fy) = (sample_from.x as i64, sample_from.y as i64);
        for x in fx..fx + sample_w {
            for y in fy..fy + sample_h {
                let v = at(&self.chem, y * HEIGHT as i64 + x) as f64;
                max = max.max(v);
                sum += v;
            }
        }
        let mut val = sum / (sample_w * sample_h) as f64;
        val = (val + max) / 2.0;

        // Weight val so we get better distribution of textures
        val = val.powf(1.0 / 3.0);

        // Convert the cell value into a character from the texture map
        let tex_row = (coord.x + coord.y) % TEXTURE.len();
        let tex_col = (val * (self.texture[0].len() - 1) as f64).ceil() as usize;
        Out::from(self.texture[tex_row][tex_col.min(self.texture[0].len() - 1)])
    }
}

struct Agent {
    pos: Vec2,
    dir: Vec2,
    scatter: bool,
}

impl Agent {
    fn new(pos: Vec2, dir: Vec2) -> Agent {
        Agent { pos, dir, scatter: false }
    }

    fn sense(&self, m: f64, chem: &[f32]) -> f64 {
        let sense_vec = v2::mul(v2::rot(self.dir, m * SENS_ANGLE), SENS_DIST);
        let pos = v2::floor(v2::add(self.pos, sense_vec));
        if !bounded(pos) {
            return -1.0;
        }
        let sensed = at(chem, pos.y as i64 * HEIGHT as i64 + pos.x as i64) as f64;
        if self.scatter {
            return 1.0 - sensed;
        }
        sensed
    }

    fn react(&mut self, chem: &[f32]) {
        // Sense
        let forward_chem = self.sense(0.0, chem);
        let left_chem = self.sense(-1.0, chem);
        let right_chem = self.sense(1.0, chem);

        // Rotate
        let mut rotate = 0.0;
        if forward_chem > left_chem && forward_chem > right_chem {
            rotate = 0.0;
        } else if forward_chem < left_chem && forward_chem < right_chem {
            if fastrand::f64() < 0.5 {
                rotate = -AGT_ANGLE;
            } else {
                rotate = AGT_ANGLE;
            }
        } else if left_chem < right_chem {
            rotate = AGT_ANGLE;
        } else if right_chem < left_chem {
            rotate = -AGT_ANGLE;
        } else if forward_chem < 0.0 {
            // Turn around at edge
            rotate = PI / 2.0;
        }
        self.dir = v2::rot(self.dir, rotate);

        // Move
        self.pos = v2::add(self.pos, v2::mul(self.dir, AGT_SPEED));
    }

    fn deposit(&self, chem: &mut [f32]) {
        let p = v2::floor(self.pos);
        let i = p.y as i64 * HEIGHT as i64 + p.x as i64;
        // a typed array ignores writes outside it
        if i >= 0 && (i as usize) < chem.len() {
            let i = i as usize;
            chem[i] = (chem[i] + DEPOSIT).min(1.0);
        }
    }
}

const R: f64 = (if WIDTH < HEIGHT { WIDTH } else { HEIGHT }) as f64 / 2.0;

fn bounded(vec: Vec2) -> bool {
    (vec.x - R).powi(2) + (vec.y - R).powi(2) <= R.powi(2)
}

// data[i] ?? 0: outside the array is 0
fn at(data: &[f32], i: i64) -> f32 {
    if i >= 0 && (i as usize) < data.len() {
        data[i as usize]
    } else {
        0.0
    }
}

fn blur(row: usize, col: usize, data: &[f32]) -> f32 {
    let mut sum = 0.0;
    for dy in -1i64..=1 {
        for dx in -1i64..=1 {
            sum += at(data, (row as i64 + dy) * HEIGHT as i64 + col as i64 + dx);
        }
    }
    sum / 9.0
}

fn rand_circle() -> Vec2 {
    let r = fastrand::f64().sqrt();
    let theta = fastrand::f64() * 2.0 * PI;
    Vec2 { x: r * theta.cos(), y: r * theta.sin() }
}
