# ember

A tiny endless runner for the terminal: a flame hops over stones that come
faster and faster. Plain Rust with no crates; it draws with terminal escape
codes and reads keys through `stty`.

```
                                                   best 00140   00085

   ▗▖
   ▟▙            █          ██                █
──────────────────────────────────────────────────────────────────────
         ·                       ·         ·
```

## Play

```bash
ember
```

- Space, ↑, W or K: jump (and start, and run again after a hit)
- Q, Esc or Ctrl+C: quit

The best score is kept in `$XDG_STATE_HOME/ember/best`
(`~/.local/state/ember/best`). The terminal is put back as it was on any exit.

## Install

```bash
cargo build --release
install -Dm755 target/release/ember ~/.local/bin/ember
```

## Code

- `src/game.rs`: the game with no terminal in it: jump, gravity, stones,
  speed, score (unit-tested).
- `src/draw.rs`: one frame as text with colours, in the hyprland-dots
  palette (orange flame, stone grey).
- `src/term.rs`: raw keys via `stty`, the alternate screen, putting it back.
- `src/main.rs`: the loop at 60 frames a second and the best score.

```bash
cargo test
cargo clippy --all-targets
```
