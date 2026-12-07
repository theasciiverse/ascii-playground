// buffer.rs: port of buffer.js. The cells of a frame: writes are merged into
// the cells, which are never replaced. A value is a char or a partial cell.

use crate::modules::color::Rgb;
use crate::run::Settings;

/// One cell. `None` colours and weight are the output defaults (the page's
/// colours in the browser). `value` is free for programs (dyna.js keeps its
/// ink there: JS lets a program add any field to a cell).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub char: char,
    pub color: Option<Rgb>,
    pub background_color: Option<Rgb>,
    pub font_weight: Option<u16>,
    pub value: f64,
}

/// A partial cell, what main() returns and set() takes: `None` fields keep
/// what the cell has ("missing fields keep the default"). An empty `Out`
/// leaves the cell as it is (undefined, null or '' in JS).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Out {
    pub char: Option<char>,
    pub color: Option<Rgb>,
    pub background_color: Option<Rgb>,
    pub font_weight: Option<u16>,
}

impl From<char> for Out {
    fn from(c: char) -> Out {
        Out { char: Some(c), ..Out::default() }
    }
}

impl Out {
    pub fn none() -> Out {
        Out::default()
    }
}

pub fn create_cell(settings: &Settings) -> Cell {
    Cell {
        char: ' ',
        color: settings.color,
        background_color: settings.background_color,
        font_weight: settings.font_weight,
        value: 0.0,
    }
}

pub struct Buffer {
    pub settings: Settings,
    pub width: usize,
    pub height: usize,
    pub data: Vec<Cell>,
}

impl Buffer {
    pub fn new(w: usize, h: usize, settings: Settings) -> Buffer {
        let mut b = Buffer { settings, width: 0, height: 0, data: vec![] };
        b.resize(w, h);
        b
    }

    pub fn resize(&mut self, w: usize, h: usize) -> &mut Self {
        self.width = w;
        self.height = h;
        self.data = vec![create_cell(&self.settings); w * h];
        self
    }

    // Fractional coords (cursor) address the cell they fall in
    pub fn get(&self, x: f64, y: f64) -> Option<&Cell> {
        let x = x.floor();
        let y = y.floor();
        if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
            return None;
        }
        Some(&self.data[x as usize + y as usize * self.width])
    }

    pub fn set(&mut self, x: f64, y: f64, value: Out) {
        let x = x.floor();
        let y = y.floor();
        if x < 0.0 || y < 0.0 || x >= self.width as f64 || y >= self.height as f64 {
            return;
        }
        let i = x as usize + y as usize * self.width;
        Buffer::merge(&mut self.data[i], value);
    }

    pub fn fill_rect(&mut self, x: i64, y: i64, w: i64, h: i64, value: Out) -> &mut Self {
        for j in y..y + h {
            for i in x..x + w {
                self.set(i as f64, j as f64, value);
            }
        }
        self
    }

    pub fn merge(cell: &mut Cell, value: Out) {
        if let Some(c) = value.char {
            cell.char = c;
        }
        if value.color.is_some() {
            cell.color = value.color;
        }
        if value.background_color.is_some() {
            cell.background_color = value.background_color;
        }
        if value.font_weight.is_some() {
            cell.font_weight = value.font_weight;
        }
    }

    pub fn clear(&mut self) -> &mut Self {
        let s = self.settings;
        for c in self.data.iter_mut() {
            c.char = ' ';
            c.color = s.color;
            c.background_color = s.background_color;
            c.font_weight = s.font_weight;
        }
        self
    }
}
