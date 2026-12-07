// The programs ported from src/programs/ (each .rs beside its .js), and the
// list the gallery cycles through, in playing order

use crate::core::buffer::Out;
use crate::modules::color::{css, Rgb};
use crate::run::Program;

pub mod contributed {
    pub mod ernst;
    pub mod slime_dish;
    pub mod stacked_sin_waves;
}
pub mod demos {
    pub mod box_fun;
    pub mod chromaspiral;
    pub mod dyna;
    pub mod mod_xor;
    pub mod numbers;
    pub mod sinsin_wave;
    pub mod wobbly;
}
pub mod sdf {
    pub mod balls;
    pub mod circle;
}

/// A string's chars, for indexing as JS indexes a string
pub fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

pub fn colors(names: &[&str]) -> Vec<Rgb> {
    names.iter().map(|n| css(n)).collect()
}

/// density[i] in JS: undefined (the cell is left as it is) when i is out of
/// range, negative or not a number
pub fn at(s: &[char], i: f64) -> Out {
    if i.is_finite() && i >= 0.0 && (i as usize) < s.len() {
        Out::from(s[i as usize])
    } else {
        Out::none()
    }
}

pub struct Entry {
    /// the program's path under src/programs/, without .js
    pub path: &'static str,
    /// @title and @author from the program's header
    pub title: &'static str,
    pub author: &'static str,
    pub make: fn() -> Box<dyn Program>,
}

impl Entry {
    /// the name used by --program: the file name
    pub fn name(&self) -> &'static str {
        self.path.rsplit('/').next().unwrap()
    }
}

macro_rules! entry {
    ($path:literal, $title:literal, $author:literal, $ty:path) => {
        Entry { path: $path, title: $title, author: $author, make: || Box::new(<$ty>::new()) }
    };
}

pub fn list() -> Vec<Entry> {
    vec![
        entry!("contributed/slime_dish", "Slime Dish", "zspotter", contributed::slime_dish::SlimeDish),
        entry!("demos/chromaspiral", "Chroma Spiral", "ertdfgcvb", demos::chromaspiral::Chromaspiral),
        entry!("demos/numbers", "Numbers", "ertdfgcvb", demos::numbers::Numbers),
        entry!("demos/wobbly", "Wobbly", "ertdfgcvb", demos::wobbly::Wobbly),
        entry!("demos/box_fun", "Box fun", "ertdfgcvb", demos::box_fun::BoxFun),
        entry!("contributed/stacked_sin_waves", "Stacked sin waves", "Raurir", contributed::stacked_sin_waves::StackedSinWaves),
        entry!("contributed/ernst", "oeö", "nkint", contributed::ernst::Ernst),
        entry!("sdf/balls", "Balls", "ertdfgcvb", sdf::balls::Balls),
        entry!("demos/sinsin_wave", "Sin Sin", "ertdfgcvb", demos::sinsin_wave::SinsinWave),
        entry!("demos/dyna", "Dyna", "ertdfgcvb", demos::dyna::Dyna),
        entry!("sdf/circle", "Circle", "ertdfgcvb", sdf::circle::Circle),
        entry!("demos/mod_xor", "Mod Xor", "ertdfgcvb", demos::mod_xor::ModXor),
    ]
}
