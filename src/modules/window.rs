// window.rs: port of window.js: box(), panel(), infoText() and the Desktop
// with its info window (dragged by the title bar, closed with ╴●╶). Windows
// holding programs and resizing by the corners are left out: no ported
// program uses them.

use crate::core::buffer::{Buffer, Out};
use crate::modules::block::write;
use crate::modules::color::{css, mix_color, Rgb};
use crate::modules::text::{align, length, measure, truncate, wrap};
use crate::run::{Context, PAGE_BACKGROUND};

// Clockwise from the top left corner: ┌ ─ ┐ │ ┘ ─ └ │
pub fn border(name: &str) -> &'static str {
    match name {
        "single" => "┌─┐│┘─└│",
        "double" => "╔═╗║╝═╚║",
        "bold" => "┏━┓┃┛━┗┃",
        "singleDouble" => "┌─╖║╝═╘│",
        "fat" => "█▀███▄██",
        "ascii" => "+-+|+-+|",
        "none" => "        ",
        _ => "╭─╮│╯─╰│", // round
    }
}

// The ends of the title (left, right) and the close button (left, close,
// right, close under the pointer), joined to the top line of a border
fn ends(name: &str) -> Vec<char> {
    match name {
        "double" => "╡╞╡●╞○",
        "bold" => "┫┣╸●╺○",
        "ascii" => "|||•|×",
        "fat" | "none" => "   ● ○",
        _ => "┤├╴●╶○", // single, round, singleDouble
    }
    .chars()
    .collect()
}

/// The box and panel style (window.js passes plain objects; the fields
/// and defaults are the same)
#[derive(Clone, Debug)]
pub struct Style {
    pub border: &'static str,
    pub shadow: f64,
    pub shadow_x: i64,
    pub shadow_y: i64,
    pub shadow_color: Rgb,
    pub color: Option<Rgb>,
    pub background_color: Option<Rgb>,
    pub font_weight: Option<u16>,
    // PANEL
    pub width: i64,
    pub height: i64,
    pub padding_x: i64,
    pub padding_y: i64,
    pub title: String,
    pub title_x: i64,
}

impl Default for Style {
    fn default() -> Style {
        Style {
            border: "round",
            shadow: 0.0,
            shadow_x: 2,
            shadow_y: 1,
            shadow_color: Rgb { r: 0, g: 0, b: 0 },
            color: None,
            background_color: None,
            font_weight: None,
            width: 0,
            height: 0,
            padding_x: 2,
            padding_y: 1,
            title: String::new(),
            title_x: 2,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub x: i64,
    pub y: i64,
    pub width: i64,
    pub height: i64,
}

// Colors left undefined are the output defaults: the box is opaque. In JS
// Object.assign() writes the undefined fields too, so they are reset here.
fn set_style(buffer: &mut Buffer, x: i64, y: i64, s: &Style) {
    if x < 0 || y < 0 || x >= buffer.width as i64 || y >= buffer.height as i64 {
        return;
    }
    let d = buffer.settings;
    let i = x as usize + y as usize * buffer.width;
    let c = &mut buffer.data[i];
    c.color = s.color.or(d.color);
    c.background_color = s.background_color.or(d.background_color);
    c.font_weight = s.font_weight.or(d.font_weight);
}

// Border, fill and shadow, into the buffer. shadow: 0..1, how much the cells
// under it are tinted toward shadowColor; their chars stay.
pub fn r#box(buffer: &mut Buffer, x: i64, y: i64, w: i64, h: i64, s: &Style) -> Rect {
    let b: Vec<char> = border(s.border).chars().collect();

    let k = s.shadow;
    if k > 0.0 {
        shade(buffer, x + s.shadow_x, y + h, w, s.shadow_y, k, s.shadow_color);
        shade(buffer, x + w, y + s.shadow_y, s.shadow_x, h - s.shadow_y, k, s.shadow_color);
    }

    for j in 0..h {
        for i in 0..w {
            let mut char = ' ';
            if j == 0 {
                char = if i == 0 { b[0] } else if i == w - 1 { b[2] } else { b[1] };
            } else if j == h - 1 {
                char = if i == 0 { b[6] } else if i == w - 1 { b[4] } else { b[5] };
            } else if i == 0 {
                char = b[7];
            } else if i == w - 1 {
                char = b[3];
            }
            set_style(buffer, x + i, y + j, s);
            buffer.set((x + i) as f64, (y + j) as f64, Out::from(char));
        }
    }
    Rect { x, y, width: w, height: h }
}

// Tints the cells of a rect toward a color, keeping their chars. An
// undefined background is the page's: the translucent tint over it.
fn shade(buffer: &mut Buffer, x: i64, y: i64, w: i64, h: i64, k: f64, tint: Rgb) {
    let page_fg = buffer.settings.color;
    let page_bg = buffer.settings.background_color.unwrap_or(PAGE_BACKGROUND);
    for j in y..y + h {
        for i in x..x + w {
            if i < 0 || j < 0 || i >= buffer.width as i64 || j >= buffer.height as i64 {
                continue;
            }
            let c = &mut buffer.data[i as usize + j as usize * buffer.width];
            c.color = c.color.map(|v| mix_color(v, tint, k)).or(page_fg);
            c.background_color = Some(mix_color(c.background_color.unwrap_or(page_bg), tint, k));
        }
    }
}

// A box with a title and a string (wrapped to width if set, clipped)
pub fn panel(buffer: &mut Buffer, content: &str, x: i64, y: i64, s: &Style) -> Rect {
    let px = s.padding_x;
    let py = s.padding_y;

    let mut str = content.to_string();
    if s.width > 0 {
        str = wrap(&str, (s.width - 2 - 2 * px).max(0) as usize);
    }
    let m = measure(&str);
    let (cw, ch) = (m.width as i64, m.height as i64);

    let w = if s.width > 0 {
        s.width
    } else {
        (cw + 2 + 2 * px).max(if s.title.is_empty() { 0 } else { length(&s.title) as i64 + s.title_x + 4 })
    };
    let h = if s.height > 0 { s.height } else { ch + 2 + 2 * py };

    let r = r#box(buffer, x, y, w, h, s);

    if !s.title.is_empty() && w >= s.title_x + 4 {
        let e = ends(s.border);
        let t = format!("{}{}{}", e[0], truncate(&s.title, (w - s.title_x - 4) as usize), e[1]);
        let tx = s.title_x.max((w - length(&t) as i64).div_euclid(2));
        write_styled(buffer, &t, x + tx, y, s);
    }

    let ix = x + 1 + px;
    let iy = y + 1 + py;
    let iw = (w - 2 - 2 * px).max(0);
    let ih = (h - 2 - 2 * py).max(0);

    for (i, line) in str.split('\n').take(ih as usize).enumerate() {
        write_styled(buffer, &truncate(line, iw as usize), ix, iy + i as i64, s);
    }
    r
}

// write() with a panel's cell style under every char
fn write_styled(buffer: &mut Buffer, t: &str, x: i64, y: i64, s: &Style) {
    for (i, _) in t.chars().enumerate() {
        set_style(buffer, x + i as i64, y, s);
    }
    write(buffer, t, x as f64, y as f64, None);
}

// Frame, time, size and cursor info, for debugging. Lines padded to a fixed
// width: a window fitting the text keeps its size
pub fn info_text(context: &Context) -> String {
    [
        format!("fps     {}", context.fps.round()),
        format!("frame   {}", context.frame),
        format!("time    {}", context.time.floor()),
        format!("size    {}×{}", context.cols, context.rows),
        format!("aspect  {:.2}", context.metrics.aspect),
        format!("cursor  {},{}", context.cursor.x.floor(), context.cursor.y.floor()),
    ]
    .iter()
    .map(|l| align(l, 20))
    .collect::<Vec<_>>()
    .join("\n")
}

// -- Desktop: a simple window manager -----------------------------------------

pub struct Window {
    pub x: i64,
    pub y: i64,
    pub style: Style,
    pub closable: bool,
    pub rect: Option<Rect>,
}

struct Drag {
    dx: i64,
    dy: i64,
}

/// Windows on top of the output: drag by the title bar, close with ╴●╶ in
/// the title bar (○ under the pointer). Call update() in post().
#[derive(Default)]
pub struct Desktop {
    pub windows: Vec<Window>,
    drag: Option<Drag>,
}

impl Desktop {
    pub fn new() -> Desktop {
        Desktop::default()
    }

    // Opens the info window (INFO in window.js)
    pub fn info(&mut self) {
        let style = Style {
            title: "info".into(),
            padding_x: 1,
            padding_y: 0,
            color: Some(css("white")),
            background_color: Some(css("royalblue")),
            shadow: 0.2,
            ..Style::default()
        };
        self.windows.push(Window { x: 2, y: 1, style, closable: true, rect: None });
    }

    pub fn close_all(&mut self) {
        self.windows.clear();
        self.drag = None;
    }

    fn hit(&self, x: i64, y: i64) -> bool {
        match self.windows.first().and_then(|w| w.rect) {
            Some(r) => x >= r.x && y >= r.y && x < r.x + r.width && y < r.y + r.height,
            None => false,
        }
    }

    pub fn update(&mut self, context: &Context, buffer: &mut Buffer) {
        if self.windows.is_empty() {
            return;
        }
        let c = &context.cursor;
        let cx = c.x.floor() as i64;
        let cy = c.y.floor() as i64;

        // A press shorter than a frame is missed: the cursor is sampled per frame
        if c.pressed && !c.prev.pressed && self.hit(cx, cy) {
            let win = &self.windows[0];
            let r = win.rect.unwrap();
            if cy == r.y {
                if on_close(win, cx, cy) {
                    self.close_all();
                    return;
                }
                self.drag = Some(Drag { dx: cx - win.x, dy: cy - win.y });
            }
        }

        if let Some(d) = &self.drag {
            if c.pressed {
                let w = &mut self.windows[0];
                let rw = w.rect.map(|r| r.width).unwrap_or(0);
                // The title bar stays reachable
                w.x = (4 - rw).max((context.cols as i64 - 4).min(cx - d.dx));
                w.y = 0.max((context.rows as i64 - 1).min(cy - d.dy));
            } else {
                self.drag = None;
            }
        }

        let over = self.drag.is_none() && self.hit(cx, cy);

        for win in self.windows.iter_mut() {
            let mut style = win.style.clone();
            let content = info_text(context);
            // Turbo Vision: the close button ╴●╶ at the left of the title bar, the title after it
            if win.closable {
                style.title_x = 5;
            }
            let r = panel(buffer, &content, win.x, win.y, &style);
            win.rect = Some(r);
            if win.closable {
                let e = ends(style.border);
                write_styled(buffer, &format!("{} {}", e[2], e[4]), r.x + 1, r.y, &style);
                let hover = over && on_close(win, cx, cy);
                write_styled(buffer, &(if hover { e[5] } else { e[3] }).to_string(), r.x + 2, r.y, &style);
            }
        }
    }
}

fn on_close(win: &Window, x: i64, y: i64) -> bool {
    match win.rect {
        Some(r) => win.closable && y == r.y && x >= r.x + 1 && x <= r.x + 3,
        None => false,
    }
}
