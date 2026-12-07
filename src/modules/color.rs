// color.rs: port of the parts of color.js the programs use: CSS colour
// parsing (named, #hex, rgb()), mixing, and the hex form

use crate::core::css_colors::CSS_COLORS;

/// A colour, channels 0..255 (alpha is not kept: the terminal has none;
/// window.js's translucent shadow is mixed in by hand, see window.rs)
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

// 0xff0000 to { r, g, b }
pub fn int2rgb(int: u32) -> Rgb {
    Rgb { r: (int >> 16 & 0xff) as u8, g: (int >> 8 & 0xff) as u8, b: (int & 0xff) as u8 }
}

/// A CSS colour string: a name, #rgb, #rrggbb or rgb(r, g, b). Panics on
/// anything else: every colour in the ported programs is a literal, so a
/// typo shows on the first run.
pub fn css(s: &str) -> Rgb {
    parse_color(s).unwrap_or_else(|| panic!("not a CSS colour: {s}"))
}

pub fn parse_color(s: &str) -> Option<Rgb> {
    let s = s.trim().to_lowercase();
    if let Some(&(_, v, _)) = CSS_COLORS.iter().find(|(n, _, _)| *n == s) {
        return Some(int2rgb(v));
    }
    if let Some(h) = s.strip_prefix('#') {
        if !h.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        let d: Vec<u8> = h.bytes().map(|c| (c as char).to_digit(16).unwrap() as u8).collect();
        return match d.len() {
            3 | 4 => Some(Rgb { r: d[0] * 17, g: d[1] * 17, b: d[2] * 17 }),
            6 | 8 => Some(Rgb { r: d[0] * 16 + d[1], g: d[2] * 16 + d[3], b: d[4] * 16 + d[5] }),
            _ => None,
        };
    }
    let inner = s.strip_prefix("rgb(").or_else(|| s.strip_prefix("rgba("))?.strip_suffix(')')?;
    let parts: Vec<f64> = inner
        .split(|c: char| c.is_whitespace() || c == ',' || c == '/')
        .filter(|p| !p.is_empty())
        .map(|p| p.parse::<f64>().unwrap_or(0.0))
        .collect();
    if parts.len() < 3 {
        return None;
    }
    let c = |v: f64| v.clamp(0.0, 255.0).round() as u8;
    Some(Rgb { r: c(parts[0]), g: c(parts[1]), b: c(parts[2]) })
}

// Interpolates two colors, t 0..1, rounded as rgb2hex() does
pub fn mix_color(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let m = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * t).clamp(0.0, 255.0).round() as u8;
    Rgb { r: m(a.r, b.r), g: m(a.g, b.g), b: m(a.b, b.b) }
}

pub fn rgb2hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
}
