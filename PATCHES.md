# Changes from upstream

This is the Asciiverse packaging of Andreas Gysin's play.core, the core of
the ASCII Playground (github.com/ertdfgcvb/play.core, the `upstream`
remote; play.ertdfgcvb.xyz). Its history is kept whole, up to upstream's
commit `fc06151` (2026-12-11, version 2.1.0), merged into ours; everything
else on branch `asciiverse` is ours. Apache License 2.0 (`LICENSE`), like the original.

## The terminal port

The JavaScript stays as it is. The catalog ships `ascii-playground`, the
playground's runner and twelve of its programs ported to Rust (crossterm),
so they run in a terminal on Linux, macOS and Windows. Each `.rs` file sits
beside the `.js` file it ports and keeps its names and its order, line for
line where Rust allows:

- `src/run.rs`: `run.js`, the runner. Settings (fps, clear, colours,
  weight), the frozen `context` (frame, time, dt, cols, rows, metrics,
  cursor with `prev`, fps), `pre`, `main` per cell, `post`,
  `pointerDown` and `resize` (on the first frame and when the size
  changes, before the events and `pre`), clearing before `pre` when there
  is a `main`.
- `src/core/buffer.rs`: `buffer.js`, cells merged, never replaced.
  Cells carry a free `value` field for `dyna.js`, which adds one in JS.
- `src/core/css_colors.rs`: `css_colors.js`, generated from it.
- `src/modules/`: `num`, `vec2`, `color` (CSS colour parsing and mixing),
  `text`, `block` (`write`), `palettes` (CGA) and `window` (`box`,
  `panel`, `infoText`, the `Desktop` with its info window), the parts the
  ported programs use.
- `src/programs/`: `contributed/slime_dish` (zspotter),
  `contributed/stacked_sin_waves` (Raurir), `contributed/ernst` (nkint),
  `demos/chromaspiral`, `demos/numbers`, `demos/wobbly`, `demos/box_fun`,
  `demos/sinsin_wave`, `demos/dyna`, `demos/mod_xor`, `sdf/balls` and
  `sdf/circle` (Andreas Gysin, ertdfgcvb).

Changed for the terminal:

- `src/main.rs` is the renderer and the gallery: it plays the programs in
  turn, 20 seconds each, until one is chosen (left/right, n/p), with the
  program's name (and author, when not Gysin) in the bottom-left corner for
  four seconds and a key hint at the start. Space pauses, `a` turns the
  slideshow on and off, q, Esc and Ctrl+C quit. `--list` and
  `--program NAME` added.
- The page is white with black ink, as the playground's is; a program's
  own colours and background override it. Cells are taken as half as wide
  as they are tall (`metrics.aspect` 0.5, the page measures its font).
  Weight 600 and over is bold, 300 and under is drawn a little lighter.
- Colour is 24-bit where the terminal says so (`COLORTERM`, Windows
  Terminal), otherwise the nearest of the 256 colours.
- The cursor is the mouse; up/down, shift+left/right and h j k l move it
  from the keyboard or a pad, and enter or x press it (held while the key
  repeats). With no pointer input for eight seconds it wanders on a slow
  Lissajous path, so Dyna draws and the cursor programs move by
  themselves.
- `desk.info()`, which opens the debug info window in most demos, waits
  for `i` instead of opening at start; the window drags by its title bar
  and closes with its button as on the page.
- `sort()` measures glyph ink in the page's font at start (`circle.js`);
  the port has the order measured once in DejaVu Sans Mono
  (`asciiverse/inksort.py`), since that font is not in the repository.
- Slime Dish no longer sets the page's mouse pointer; the out-of-range
  writes a JS typed array ignores are skipped.
- It runs on the alternate screen at the program's frame rate (30 or 60),
  redraws only cells that change, follows a resize, and puts the terminal
  back on SIGTERM, SIGHUP, Ctrl+C or a panic. A watchdog thread makes
  sure it ends even when the terminal goes away under it (a closed pane
  or window, a hung-up tty), where crossterm's input poll can spin instead
  of failing: a quarter second after a signal, or when the main loop has
  not come round for a second, it restores what it can and exits.
- `--bench [WxH]` renders 300 frames of every program off screen and
  prints the time a frame; `RUST_LOG=debug ascii-playground
  2>ascii-playground.log` writes a session log (every input event,
  program changes, a state snapshot twice a second).
- `README.md` opens with a section for the terminal edition; the original
  text follows it unchanged.
- `Cargo.toml`, `Cargo.lock`, `CLAUDE.md`, `PATCHES.md`,
  `.github/workflows/release.yml` and `asciiverse/` (preview script and
  cast, `inksort.py`) are ours; `.gitignore` also ignores `/target`.
