// ASCII Playground in the terminal: Andreas Gysin's play.core runner
// (run.js) ported to Rust, with a gallery of programs from src/programs/
// ported beside their JS. This file is the terminal side: the renderer
// (the dom.js of a terminal), the input, and the gallery that cycles
// through the programs.

#[allow(dead_code)]
mod core;
mod modules;
mod programs;
#[allow(dead_code)]
mod run;

use crate::core::buffer::Cell;
use crate::modules::color::{mix_color, Rgb};
use crate::run::{Pointer, PointerEvent, Runner, PAGE_BACKGROUND, PAGE_COLOR};
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::{cursor, queue, terminal};
use std::io::{self, BufWriter, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Seconds a program plays before the next one, until the user picks one
const ADVANCE: f64 = 20.0;
/// Seconds the name stays in the corner after a switch
const LABEL: f64 = 4.0;
/// Seconds the key hint stays at the start
const HINT: f64 = 8.0;
/// Seconds without pointer input before the cursor wanders by itself
const IDLE: f64 = 8.0;
/// Seconds a key press holds the pointer down (a held key repeats)
const KEY_PRESS: f64 = 0.6;

const LABEL_BG: Rgb = Rgb { r: 24, g: 24, b: 24 };
const LABEL_FG: Rgb = Rgb { r: 235, g: 235, b: 235 };
const HINT_TEXT: &str = " ←/→ program  space pause  a auto  i info  q quit ";

fn ansi256(c: Rgb) -> u8 {
    let (r, g, b) = (c.r, c.g, c.b);
    if r.abs_diff(g) < 10 && g.abs_diff(b) < 10 {
        let v = (r as u16 + g as u16 + b as u16) / 3;
        if v < 8 {
            return 16;
        }
        if v > 238 {
            return 231;
        }
        return 232 + ((v - 8) / 10).min(23) as u8;
    }
    let s = |v: u8| if v < 48 { 0 } else if v < 115 { 1 } else { (v - 35) / 40 };
    16 + 36 * s(r) + 6 * s(g) + s(b)
}

/// What a cell looks like on screen
#[derive(Clone, Copy, PartialEq)]
struct Shown {
    ch: char,
    fg: Rgb,
    bg: Rgb,
    bold: bool,
}

struct Screen {
    out: BufWriter<io::Stdout>,
    prev: Vec<Shown>,
    truecolor: bool,
}

impl Screen {
    fn color(&self, c: Rgb) -> Color {
        if self.truecolor {
            Color::Rgb { r: c.r, g: c.g, b: c.b }
        } else {
            Color::AnsiValue(ansi256(c))
        }
    }

    fn draw(&mut self, cells: &[Shown], cols: usize) -> io::Result<()> {
        let same_size = self.prev.len() == cells.len();
        let mut cur: Option<(Rgb, Rgb, bool)> = None;
        let mut at: Option<usize> = None;
        let mut buf = [0u8; 4];
        for (k, cell) in cells.iter().enumerate() {
            if same_size && self.prev[k] == *cell {
                continue;
            }
            if at != Some(k) {
                queue!(self.out, cursor::MoveTo((k % cols) as u16, (k / cols) as u16))?;
            }
            let (pf, pb, pbold) = match cur {
                Some(c) => (Some(c.0), Some(c.1), Some(c.2)),
                None => (None, None, None),
            };
            if pbold != Some(cell.bold) {
                queue!(self.out, SetAttribute(if cell.bold { Attribute::Bold } else { Attribute::NormalIntensity }))?;
                // some terminals reset the colours with the intensity
                cur = None;
            }
            if cur.is_none() || pf != Some(cell.fg) {
                let c = self.color(cell.fg);
                queue!(self.out, SetForegroundColor(c))?;
            }
            if cur.is_none() || pb != Some(cell.bg) {
                let c = self.color(cell.bg);
                queue!(self.out, SetBackgroundColor(c))?;
            }
            cur = Some((cell.fg, cell.bg, cell.bold));
            queue!(self.out, Print(&*cell.ch.encode_utf8(&mut buf)))?;
            at = if (k + 1) % cols == 0 { None } else { Some(k + 1) };
        }
        self.out.flush()?;
        self.prev.clear();
        self.prev.extend_from_slice(cells);
        Ok(())
    }
}

/// A buffer cell as the page would show it: undefined colours are the
/// program's settings, then the page's; weights become bold, or thin ink
/// (100 to 300) mixed a little toward the paper
fn shown(c: &Cell, s: &run::Settings) -> Shown {
    let bg = c.background_color.or(s.background_color).unwrap_or(PAGE_BACKGROUND);
    let mut fg = c.color.or(s.color).unwrap_or(PAGE_COLOR);
    let w = c.font_weight.or(s.font_weight).unwrap_or(400);
    if w <= 300 {
        fg = mix_color(fg, bg, 0.3);
    }
    let ch = if c.char.is_control() { ' ' } else { c.char };
    Shown { ch, fg, bg, bold: w >= 600 }
}

struct Gallery {
    entries: Vec<programs::Entry>,
    current: usize,
    runner: Runner,
    /// the user chose a program: no auto-advance
    picked: bool,
    paused: bool,
    show_info: bool,
    /// wall seconds since the start
    clock: f64,
    switched_at: f64,
    // pointer
    mouse: Option<(f64, f64)>,
    mouse_down: bool,
    key_press_until: f64,
    last_pointer: f64,
    pointer: Pointer,
    downs: Vec<PointerEvent>,
}

impl Gallery {
    fn new(start: usize, picked: bool) -> Gallery {
        let entries = programs::list();
        let runner = Runner::new((entries[start].make)());
        Gallery {
            entries,
            current: start,
            runner,
            picked,
            paused: false,
            show_info: false,
            clock: 0.0,
            switched_at: 0.0,
            mouse: None,
            mouse_down: false,
            key_press_until: -1.0,
            last_pointer: f64::NEG_INFINITY,
            pointer: Pointer::default(),
            downs: vec![],
        }
    }

    fn switch(&mut self, to: usize) {
        self.current = to;
        self.runner = Runner::new((self.entries[to].make)());
        if self.show_info {
            if let Some(d) = self.runner.program.desktop() {
                d.info();
            }
        }
        self.switched_at = self.clock;
        self.paused = false;
        log::info!("program {} ({})", self.entries[to].path, if self.picked { "picked" } else { "auto" });
    }

    fn step(&mut self, by: isize) {
        let n = self.entries.len() as isize;
        let to = ((self.current as isize + by) % n + n) % n;
        self.switch(to as usize);
    }

    fn toggle_info(&mut self) {
        if let Some(d) = self.runner.program.desktop() {
            if d.windows.is_empty() {
                d.info();
                self.show_info = true;
            } else {
                d.close_all();
                self.show_info = false;
            }
        }
    }

    fn autopilot(&self) -> bool {
        self.clock - self.last_pointer > IDLE
    }

    /// The pointer for this frame: the mouse, the virtual cursor, or a
    /// slow Lissajous walk when nobody has touched either for a while
    fn update_pointer(&mut self, cols: usize, rows: usize) {
        let was = self.pointer.pressed;
        if self.autopilot() {
            let t = self.clock;
            self.pointer.x = cols as f64 * (0.5 + 0.36 * (t * 0.31).sin());
            self.pointer.y = rows as f64 * (0.5 + 0.36 * (t * 0.47 + 1.0).sin());
            self.mouse = None;
        } else if let Some((x, y)) = self.mouse {
            self.pointer.x = x;
            self.pointer.y = y;
        }
        self.pointer.x = self.pointer.x.clamp(0.0, (cols as f64 - 0.5).max(0.0));
        self.pointer.y = self.pointer.y.clamp(0.0, (rows as f64 - 0.5).max(0.0));
        self.pointer.pressed = self.mouse_down || self.clock < self.key_press_until;
        if self.pointer.pressed && !was {
            self.downs.push(PointerEvent { x: self.pointer.x, y: self.pointer.y });
        }
    }

    fn touch(&mut self) {
        self.last_pointer = self.clock;
    }

    /// The frame as cells, with the name and the hint over it
    fn compose(&self, out: &mut Vec<Shown>) {
        let b = &self.runner.buffer;
        let s = &self.runner.settings;
        out.clear();
        out.extend(b.data.iter().map(|c| shown(c, s)));
        let (cols, rows) = (b.width, b.height);
        if cols == 0 || rows == 0 {
            return;
        }
        let mut put = |text: &str, x0: usize, y: usize| {
            for (i, ch) in text.chars().enumerate() {
                let x = x0 + i;
                if x >= cols || y >= rows {
                    break;
                }
                out[x + y * cols] = Shown { ch, fg: LABEL_FG, bg: LABEL_BG, bold: false };
            }
        };
        let e = &self.entries[self.current];
        let since = self.clock - self.switched_at;
        if since < LABEL || self.paused {
            let mut label = format!(" {} ", e.title);
            if e.author != "ertdfgcvb" {
                label.push_str(&format!("· {} ", e.author));
            }
            if self.paused {
                label.push_str("· paused ");
            }
            put(&label, 0, rows - 1);
        }
        if self.clock < HINT {
            let n = HINT_TEXT.chars().count();
            if cols > n + 30 {
                put(HINT_TEXT, cols - n, rows - 1);
            }
        }
    }
}

fn usage() {
    println!("ASCII Playground: Andreas Gysin's live-code text art, in the terminal\n");
    println!("usage: ascii-playground [--program NAME] [--list] [--bench [COLSxROWS]]\n");
    println!("  --program NAME  start on one program and stay there (see --list)");
    println!("  --list          the programs, in playing order");
    println!("  --bench [WxH]   render 300 frames of each program off screen (default 100x30)");
    println!("  -h, --help      this text\n");
    println!("Keys: left/right or n/p change program (and stop the auto-advance), a turns");
    println!("auto-advance on and off, space pauses, i opens the playground's info window,");
    println!("q or Esc quits. The mouse is the cursor (click, or hold, where a program");
    println!("listens); up/down, shift+left/right or h j k l move it from the keyboard,");
    println!("enter or x presses it. Left alone, the cursor wanders by itself.");
}

fn bench(size: Option<String>) {
    let (w, h) = size
        .and_then(|s| {
            let (a, b) = s.split_once('x')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        })
        .unwrap_or((100usize, 30usize));
    for e in programs::list() {
        let mut r = Runner::new((e.make)());
        let n = 300;
        let start = Instant::now();
        for k in 0..n {
            let p = Pointer { x: w as f64 * 0.3 + k as f64 * 0.1, y: h as f64 * 0.6, pressed: false };
            r.render_frame(1000.0 / 30.0, w, h, p, &[]);
        }
        let el = start.elapsed().as_secs_f64();
        println!("{:<30} {w}x{h}: {:.2} ms a frame", e.path, el * 1000.0 / n as f64);
    }
}

fn main() -> io::Result<()> {
    let mut start = 0;
    let mut picked = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--list" => {
                for e in programs::list() {
                    println!("{:<24} {} ({})", e.name(), e.title, e.author);
                }
                return Ok(());
            }
            "--program" => {
                let name = args.next().unwrap_or_default();
                let list = programs::list();
                match list.iter().position(|e| e.name() == name || e.path == name) {
                    Some(i) => {
                        start = i;
                        picked = true;
                    }
                    None => {
                        eprintln!("ascii-playground: no program {name:?}; ascii-playground --list shows them");
                        std::process::exit(2);
                    }
                }
            }
            "--bench" => {
                bench(args.next());
                return Ok(());
            }
            "-h" | "--help" => {
                usage();
                return Ok(());
            }
            other => {
                eprintln!("ascii-playground: unknown option {other}");
                usage();
                std::process::exit(2);
            }
        }
    }
    // Only writes when RUST_LOG is set: RUST_LOG=debug ascii-playground 2>ascii-playground.log
    env_logger::init();

    let stop = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for sig in [signal_hook::consts::SIGTERM, signal_hook::consts::SIGHUP, signal_hook::consts::SIGINT] {
        signal_hook::flag::register(sig, Arc::clone(&stop))?;
    }
    watchdog(Arc::clone(&stop));

    let truecolor = std::env::var("COLORTERM").map(|v| v.contains("truecolor") || v.contains("24bit")).unwrap_or(false)
        || std::env::var_os("WT_SESSION").is_some()
        || cfg!(windows);

    // Give the terminal back even if something panics.
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let mut out = io::stdout();
        let _ = crossterm::execute!(
            out,
            event::DisableMouseCapture,
            SetAttribute(Attribute::Reset),
            crossterm::style::ResetColor,
            cursor::Show,
            terminal::LeaveAlternateScreen
        );
        let _ = terminal::disable_raw_mode();
        hook(info);
    }));

    terminal::enable_raw_mode()?;
    let mut screen = Screen { out: BufWriter::with_capacity(1 << 16, io::stdout()), prev: vec![], truecolor };
    queue!(screen.out, terminal::EnterAlternateScreen, cursor::Hide, event::EnableMouseCapture, terminal::Clear(terminal::ClearType::All))?;
    screen.out.flush()?;

    let result = play(&mut screen, &stop, start, picked);

    queue!(
        screen.out,
        event::DisableMouseCapture,
        SetAttribute(Attribute::Reset),
        crossterm::style::ResetColor,
        cursor::Show,
        terminal::LeaveAlternateScreen
    )?;
    screen.out.flush()?;
    terminal::disable_raw_mode()?;
    result
}

/// Makes sure the program ends when it should even if the main loop is
/// stuck: after a signal it gives the loop a quarter second to put the
/// terminal back, then exits; and it exits as soon as the terminal itself
/// is gone (the pane or window closed, the tty hung up), when crossterm's
/// input poll can spin instead of returning an error: the main loop goes
/// round every frame (30 or 60 a second, paused or not), so a loop that
/// has not come round for a second is stuck there.
static BEAT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn watchdog(stop: Arc<AtomicBool>) {
    std::thread::spawn(move || {
        let mut since: Option<Instant> = None;
        let (mut last, mut last_t) = (0, Instant::now());
        loop {
            let b = BEAT.load(Ordering::Relaxed);
            if b != last {
                (last, last_t) = (b, Instant::now());
            } else if b > 0 && last_t.elapsed() > Duration::from_secs(1) {
                log::info!("watchdog: main loop stuck for a second (terminal gone?), exiting");
                restore_and_exit(1);
            }
            std::thread::sleep(Duration::from_millis(100));
            if stop.load(Ordering::Relaxed) {
                let t = *since.get_or_insert_with(Instant::now);
                if t.elapsed() > Duration::from_millis(250) {
                    log::info!("watchdog: main loop did not end after the signal, exiting");
                    restore_and_exit(0);
                }
            }
            if terminal::size().is_err() {
                log::info!("watchdog: the terminal is gone, exiting");
                std::process::exit(0);
            }
        }
    });
}

fn restore_and_exit(code: i32) -> ! {
    let mut out = io::stdout();
    let _ = crossterm::execute!(
        out,
        event::DisableMouseCapture,
        SetAttribute(Attribute::Reset),
        crossterm::style::ResetColor,
        cursor::Show,
        terminal::LeaveAlternateScreen
    );
    let _ = terminal::disable_raw_mode();
    std::process::exit(code)
}

fn play(screen: &mut Screen, stop: &AtomicBool, start: usize, picked: bool) -> io::Result<()> {
    let (w, h) = terminal::size()?;
    let (mut cols, mut rows) = (w as usize, h as usize);
    log::info!("start {cols}x{rows} truecolor {}", screen.truecolor);
    let mut g = Gallery::new(start, picked);
    log::info!("program {} ({})", g.entries[start].path, if picked { "picked" } else { "auto" });
    let mut cells = Vec::new();
    let t0 = Instant::now();
    let mut last = Instant::now();
    let mut next_snapshot = 0.5;
    loop {
        BEAT.fetch_add(1, Ordering::Relaxed);
        if stop.load(Ordering::Relaxed) {
            log::info!("signal, quitting");
            return Ok(());
        }
        let now = Instant::now();
        let dt = (now - last).as_secs_f64() * 1000.0;
        last = now;
        g.clock = (now - t0).as_secs_f64();

        if !g.picked && g.clock - g.switched_at >= ADVANCE {
            g.step(1);
        }

        g.update_pointer(cols, rows);
        if !g.paused && cols > 0 && rows > 0 {
            // the first frame of a program has dt 0, as in run()
            let dt = if g.runner.frame == 0 { 0.0 } else { dt };
            let downs = std::mem::take(&mut g.downs);
            g.runner.render_frame(dt, cols, rows, g.pointer, &downs);
        }
        g.downs.clear();
        if g.runner.buffer.width == cols && g.runner.buffer.height == rows {
            g.compose(&mut cells);
            screen.draw(&cells, cols)?;
        }

        if g.clock >= next_snapshot {
            next_snapshot = g.clock + 0.5;
            log::debug!(
                "t {:.1} program {} frame {} time {:.0} size {cols}x{rows} cursor {:.1},{:.1} pressed {} autopilot {} paused {} picked {} took {:.1} ms",
                g.clock,
                g.entries[g.current].name(),
                g.runner.frame,
                g.runner.time,
                g.pointer.x,
                g.pointer.y,
                g.pointer.pressed,
                g.autopilot(),
                g.paused,
                g.picked,
                now.elapsed().as_secs_f64() * 1000.0
            );
        }

        let frame_time = Duration::from_secs_f64(1.0 / g.runner.settings.fps.clamp(1.0, 60.0));
        let deadline = now + frame_time;
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            if !event::poll(left)? {
                break;
            }
            let ev = event::read()?;
            log::debug!("event {ev:?}");
            match handle(&mut g, ev) {
                Some(true) => {}
                Some(false) => {
                    log::info!("quit");
                    return Ok(());
                }
                None => {
                    // resized
                    let (w, h) = terminal::size()?;
                    (cols, rows) = (w as usize, h as usize);
                    log::info!("resize {cols}x{rows}");
                    screen.prev.clear();
                    queue!(screen.out, terminal::Clear(terminal::ClearType::All))?;
                }
            }
        }
    }
}

/// One input event: Some(false) to quit, None on a resize
fn handle(g: &mut Gallery, ev: Event) -> Option<bool> {
    match ev {
        Event::Key(k) if k.kind != KeyEventKind::Release => {
            let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
            let shift = k.modifiers.contains(KeyModifiers::SHIFT);
            let nudge = |g: &mut Gallery, dx: f64, dy: f64| {
                g.touch();
                let (x, y) = g.mouse.unwrap_or((g.pointer.x, g.pointer.y));
                g.mouse = Some((x + dx, y + dy));
            };
            match k.code {
                KeyCode::Char('c') if ctrl => return Some(false),
                KeyCode::Char('q') | KeyCode::Char('Q') | KeyCode::Esc => return Some(false),
                KeyCode::Left | KeyCode::Right if shift => nudge(g, if k.code == KeyCode::Left { -2.0 } else { 2.0 }, 0.0),
                KeyCode::Up | KeyCode::Down if shift => nudge(g, 0.0, if k.code == KeyCode::Up { -1.0 } else { 1.0 }),
                KeyCode::Right | KeyCode::Char('n') | KeyCode::PageDown | KeyCode::Tab => {
                    g.picked = true;
                    g.step(1);
                }
                KeyCode::Left | KeyCode::Char('p') | KeyCode::PageUp | KeyCode::BackTab => {
                    g.picked = true;
                    g.step(-1);
                }
                KeyCode::Char(' ') => {
                    g.paused = !g.paused;
                    log::info!("{}", if g.paused { "pause" } else { "play" });
                }
                KeyCode::Char('a') => {
                    g.picked = !g.picked;
                    g.switched_at = g.clock;
                    log::info!("auto-advance {}", !g.picked);
                }
                KeyCode::Char('i') => g.toggle_info(),
                KeyCode::Char('k') | KeyCode::Up => nudge(g, 0.0, -1.0),
                KeyCode::Char('j') | KeyCode::Down => nudge(g, 0.0, 1.0),
                KeyCode::Char('h') => nudge(g, -2.0, 0.0),
                KeyCode::Char('l') => nudge(g, 2.0, 0.0),
                KeyCode::Enter | KeyCode::Char('x') => {
                    g.touch();
                    if g.mouse.is_none() {
                        g.mouse = Some((g.pointer.x, g.pointer.y));
                    }
                    g.key_press_until = g.clock + KEY_PRESS;
                }
                _ => {}
            }
        }
        Event::Mouse(me) => {
            g.touch();
            g.mouse = Some((me.column as f64 + 0.5, me.row as f64 + 0.5));
            match me.kind {
                MouseEventKind::Down(MouseButton::Left) => g.mouse_down = true,
                MouseEventKind::Up(MouseButton::Left) => g.mouse_down = false,
                _ => {}
            }
        }
        Event::Resize(_, _) => return None,
        _ => {}
    }
    Some(true)
}
