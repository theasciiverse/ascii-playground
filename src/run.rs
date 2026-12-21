// run.rs: port of run.js, the program runner. A program is a set of
// optional functions: pre() once per frame, main() once per cell, post()
// once per frame after main(), and pointerDown(). Here a program is a type
// implementing `Program`; the gallery in main.rs drives the frames.

use crate::core::buffer::{Buffer, Out};
use crate::modules::color::{css, Rgb};

/// The browser page the playground draws in: black ink on white paper
/// (a program's `backgroundColor` and `color` settings override it)
pub const PAGE_BACKGROUND: Rgb = Rgb { r: 255, g: 255, b: 255 };
pub const PAGE_COLOR: Rgb = Rgb { r: 0, g: 0, b: 0 };

// The settings a program can export that mean something in a terminal
// (DEFAULTS in run.js, plus the CSS colours and weight)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub fps: f64,
    pub clear: bool,
    pub background_color: Option<Rgb>,
    pub color: Option<Rgb>,
    pub font_weight: Option<u16>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { fps: 30.0, clear: true, background_color: None, color: None, font_weight: None }
    }
}

impl Settings {
    pub fn background(mut self, c: &str) -> Settings {
        self.background_color = Some(css(c));
        self
    }
    pub fn color(mut self, c: &str) -> Settings {
        self.color = Some(css(c));
        self
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Metrics {
    pub cell_width: f64,
    pub line_height: f64,
    pub aspect: f64, // cellWidth / lineHeight
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CursorPrev {
    pub x: f64,
    pub y: f64,
    pub pressed: bool,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Cursor {
    pub x: f64,
    pub y: f64,
    pub pressed: bool,
    pub prev: CursorPrev,
}

#[derive(Clone, Copy, Debug)]
pub struct Coord {
    pub x: usize,
    pub y: usize,
    pub index: usize,
}

/// Everything about the current frame, a new one each frame. The buffer is
/// passed beside it (it is `context.buffer` in JS).
#[derive(Clone, Copy, Debug)]
pub struct Context {
    pub frame: u64,
    pub time: f64, // ms, pauses excluded
    pub dt: f64,
    pub cols: usize,
    pub rows: usize,
    pub metrics: Metrics,
    pub cursor: Cursor,
    pub fps: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct PointerEvent {
    pub x: f64,
    pub y: f64,
}

#[allow(unused_variables)]
pub trait Program {
    fn settings(&self) -> Settings {
        Settings::default()
    }
    fn pre(&mut self, context: &Context, buffer: &mut Buffer) {}
    /// false for a program without main(): its buffer is not cleared
    fn has_main(&self) -> bool {
        true
    }
    fn main(&mut self, coord: &Coord, context: &Context, buffer: &mut Buffer) -> Out {
        Out::none()
    }
    fn post(&mut self, context: &Context, buffer: &mut Buffer) {}
    fn pointer_down(&mut self, context: &Context, event: &PointerEvent) {}
    /// On the first frame and when cols or rows change, before the events and pre()
    fn resize(&mut self, context: &Context) {}
    /// The program's Desktop, for programs that open the info window
    fn desktop(&mut self) -> Option<&mut crate::modules::window::Desktop> {
        None
    }
}

/// The pointer as the input layer sees it, in cells
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    pub x: f64,
    pub y: f64,
    pub pressed: bool,
}

pub struct Runner {
    pub program: Box<dyn Program>,
    pub settings: Settings,
    pub buffer: Buffer,
    pub frame: u64,
    pub time: f64,
    pub context: Option<Context>,
    cursor_prev: CursorPrev,
    pub fps: f64,
    fps_frames: u32,
    fps_t: f64,
    clock: f64,
    sized: bool,
}

pub const METRICS: Metrics = Metrics { cell_width: 8.0, line_height: 16.0, aspect: 0.5 };

impl Runner {
    pub fn new(program: Box<dyn Program>) -> Runner {
        let settings = program.settings();
        Runner {
            program,
            settings,
            buffer: Buffer::new(0, 0, settings),
            frame: 0,
            time: 0.0,
            context: None,
            cursor_prev: CursorPrev::default(),
            fps: 0.0,
            fps_frames: 0,
            fps_t: 0.0,
            clock: 0.0,
            sized: false,
        }
    }

    /// One frame: dt in ms; `downs` are the pointer presses since the last frame
    pub fn render_frame(&mut self, dt: f64, cols: usize, rows: usize, p: Pointer, downs: &[PointerEvent]) {
        let changed = cols != self.buffer.width || rows != self.buffer.height;
        if changed {
            self.buffer.resize(cols, rows);
        }
        // Also on the first frame, so resize() can size the data before anything else
        let resized = changed || !self.sized;
        self.sized = true;

        // the measured frame rate, as task() counts it
        self.clock += dt;
        self.fps_frames += 1;
        if self.clock >= self.fps_t + 1000.0 {
            self.fps = self.fps_frames as f64 * 1000.0 / (self.clock - self.fps_t);
            self.fps_t = self.clock;
            self.fps_frames = 0;
        }

        self.time += dt;

        let cursor = Cursor {
            x: (cols as f64 - 1.0).min(p.x),
            y: (rows as f64 - 1.0).min(p.y),
            pressed: p.pressed,
            prev: self.cursor_prev,
        };

        let context = Context {
            frame: self.frame,
            time: self.time,
            dt,
            cols,
            rows,
            metrics: METRICS,
            cursor,
            fps: self.fps,
        };

        // Before the events and pre(): data sized to the grid is ready for both
        if resized {
            self.program.resize(&context);
        }

        for e in downs {
            self.program.pointer_down(&context, e);
        }

        // With main() the buffer is redrawn each frame, without it (or with clear : false) it persists
        if self.program.has_main() && self.settings.clear {
            self.buffer.clear();
        }

        self.program.pre(&context, &mut self.buffer);

        if self.program.has_main() {
            let mut idx = 0;
            for j in 0..rows {
                for i in 0..cols {
                    let cell = Coord { x: i, y: j, index: idx };
                    let out = self.program.main(&cell, &context, &mut self.buffer);
                    Buffer::merge(&mut self.buffer.data[idx], out);
                    idx += 1;
                }
            }
        }

        self.program.post(&context, &mut self.buffer);

        self.context = Some(context);
        self.cursor_prev = CursorPrev { x: cursor.x, y: cursor.y, pressed: cursor.pressed };
        self.frame += 1;
    }
}
