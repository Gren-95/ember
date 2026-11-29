# ember

[![build](https://github.com/Gren-95/ember/actions/workflows/build.yml/badge.svg)](https://github.com/Gren-95/ember/actions/workflows/build.yml)
[![release](https://img.shields.io/github/v/release/Gren-95/ember)](https://github.com/Gren-95/ember/releases/latest)

A tiny endless runner for the terminal. Ember the cat jumps stones and
ducks birds that come faster and faster. Plain Rust with no crates; it draws
with terminal escape codes and reads keys through `stty`.

```
                                                     HI 00265  00197

      ▲ ▲                                   \^/
     (•ω•)
      ╯  ╯           █          █         ██
────────────────────────────────────────────────────────────────────
         ·                       ·         ·
```

## Play

```bash
ember
```

Ember waits on a short stretch of ground. The first jump rolls the ground out
and the run begins. The score blinks at each hundred, and birds join after
150: jump the low ones, duck under the middle ones.

- Space, ↑, W or K: jump (and start, and run again after a hit)
- ↓, S or J: duck (hold it to stay down; in the air it drops her faster)
- Q, Esc or Ctrl+C: quit

The best score is kept in `$XDG_STATE_HOME/ember/best`
(`~/.local/state/ember/best`). The terminal is put back as it was on any exit.

## Install

Each [release](https://github.com/Gren-95/ember/releases/latest) has static
Linux builds for x86_64 and aarch64:

```bash
curl -fsSL https://github.com/Gren-95/ember/releases/latest/download/ember-x86_64-unknown-linux-musl.tar.gz | tar -xz
install -Dm755 ember-x86_64-unknown-linux-musl/ember ~/.local/bin/ember
```

Or build it:

```bash
cargo build --release
install -Dm755 target/release/ember ~/.local/bin/ember
```

## Code

- `src/game.rs`: the game with no terminal in it: the start, jump, duck,
  gravity, stones and birds, speed, score (unit-tested).
- `src/draw.rs`: one frame as text with colours: Ember's poses, the ground
  rolling out, the blinking score, in the hyprland-dots palette.
- `src/term.rs`: raw keys via `stty`, the alternate screen, putting it back.
- `src/main.rs`: the loop at 60 frames a second and the best score.

```bash
cargo test
cargo clippy --all-targets
```
