//! ember: a tiny endless runner for the terminal. Ember the cat runs, jumps
//! stones and ducks birds that come faster and faster; Space (or Up, W, K)
//! jumps, Down (or S, J) ducks, Q or Esc quits.
//! The best score is kept in $XDG_STATE_HOME/ember/best.

mod draw;
mod game;
mod term;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use game::Game;
use term::{Key, Terminal};

/// Frames per second.
const FPS: u64 = 60;
/// Longest step the game takes at once, so a stall does not skip stones.
const MAX_STEP: f64 = 1.0 / 20.0;

/// Where the best score is kept.
fn best_file() -> Option<PathBuf> {
    let state = std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/state")))?;
    Some(state.join("ember").join("best"))
}

fn load_best() -> u64 {
    best_file()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0)
}

fn save_best(best: u64) {
    if let Some(file) = best_file() {
        if let Some(dir) = file.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(file, format!("{best}\n"));
    }
}

fn play() -> io::Result<u64> {
    let terminal = Terminal::enter()?;
    let keys = term::key_reader();
    let (mut cols, mut rows) = Terminal::size();
    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |d| d.as_nanos() as u64);
    let mut game = Game::new(f64::from(cols), load_best(), seed);
    let frame_time = Duration::from_nanos(1_000_000_000 / FPS);
    let mut last = Instant::now();
    let mut resized = Instant::now();
    let mut out = io::stdout();
    'run: loop {
        while let Ok(key) = keys.try_recv() {
            match key {
                Key::Quit => break 'run,
                Key::Jump => game.jump(),
                Key::Duck => game.duck(),
            }
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64().min(MAX_STEP);
        last = now;
        game.step(dt);
        // The terminal's size, checked twice a second.
        if now.duration_since(resized) > Duration::from_millis(500) {
            resized = now;
            let size = Terminal::size();
            if size != (cols, rows) {
                (cols, rows) = size;
                game.resize(f64::from(cols));
                write!(out, "\x1b[2J")?;
            }
        }
        write!(out, "{}", draw::frame(&game, usize::from(cols), usize::from(rows)))?;
        out.flush()?;
        if let Some(rest) = frame_time.checked_sub(now.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    drop(terminal);
    let best = game.best.max(game.score());
    save_best(best);
    Ok(best)
}

fn main() -> ExitCode {
    if std::env::args().skip(1).any(|a| a == "-h" || a == "--help") {
        println!(
            "ember: a tiny endless runner. Ember the cat jumps stones and ducks birds.\n\n\
             Space, Up, W or K jumps; Down, S or J ducks; Q, Esc or Ctrl+C quits.\n\
             The best score is kept in $XDG_STATE_HOME/ember/best."
        );
        return ExitCode::SUCCESS;
    }
    match play() {
        Ok(best) => {
            println!("best {best}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("ember: {e}");
            ExitCode::FAILURE
        }
    }
}
