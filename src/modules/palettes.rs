// palettes.rs: port of palettes.js, the CGA palette (the one a ported program uses)

use crate::modules::color::{int2rgb, Rgb};

pub struct Entry {
    pub name: &'static str,
    pub int: u32,
}

impl Entry {
    pub fn hex(&self) -> Rgb {
        int2rgb(self.int)
    }
}

// The 16 colors of CGA (and the EGA default palette)
pub fn cga() -> Vec<Entry> {
    [
        (0x000000, "black"),
        (0x0000aa, "blue"),
        (0x00aa00, "green"),
        (0x00aaaa, "cyan"),
        (0xaa0000, "red"),
        (0xaa00aa, "magenta"),
        (0xaa5500, "brown"),
        (0xaaaaaa, "lightgray"),
        (0x555555, "darkgray"),
        (0x5555ff, "lightblue"),
        (0x55ff55, "lightgreen"),
        (0x55ffff, "lightcyan"),
        (0xff5555, "lightred"),
        (0xff55ff, "lightmagenta"),
        (0xffff55, "yellow"),
        (0xffffff, "white"),
    ]
    .into_iter()
    .map(|(int, name)| Entry { name, int })
    .collect()
}
