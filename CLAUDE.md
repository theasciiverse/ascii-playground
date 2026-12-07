# ASCII Playground (Asciiverse packaging)

Andreas Gysin's play.core, the runner of the ASCII Playground
(play.ertdfgcvb.xyz, Apache-2.0), packaged for the Asciiverse catalog (kind
`art`, id `ascii-playground`) as a Rust terminal port, binary
`ascii-playground`. Upstream history kept to `9ebc2dd`; ours on branch
`asciiverse`. Changes in `PATCHES.md`.

- Remotes: `upstream` is github.com/ertdfgcvb/play.core; `origin` is
  github.com/theasciiverse/ascii-playground.
- Each `.rs` beside a `.js` ports it under the same names; `src/run.rs` is
  `run.js`, `src/main.rs` is the terminal renderer and gallery. When
  upstream changes a ported file, port the change and note it in
  `PATCHES.md`. To add a program: port it beside its JS, add it to
  `src/programs/mod.rs` (`list()` is the playing order).
- Release: tag `v<date of upstream's last commit>-av.<n>` (first
  `v2026.11.28-av.1`); the workflow builds static musl Linux, macOS and
  Windows. Rust pinned to 1.93.1.
- av starts it as `ascii-playground`; q, Esc and Ctrl+C quit.
- Speed: `ascii-playground --bench 200x60` (single thread; under 2 ms a
  frame for every program at 100x30 on beast).
- Preview: `asciiverse/record-preview.sh target/release/ascii-playground
  asciiverse/ascii-playground.cast` (needs tmux, asciinema 3 and uv).
- Session log: `RUST_LOG=debug ascii-playground 2>ascii-playground.log`.
