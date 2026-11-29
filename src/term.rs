//! The terminal, with no crates: `stty` turns off line buffering and echo
//! (and Ctrl+C's signal, so it arrives as a key and the terminal is always
//! put back), escape codes switch to the alternate screen and hide the
//! cursor, and a thread reads the keys.

use std::io::{self, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{self, Receiver};

/// What a key press means to the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Jump,
    Duck,
    Quit,
}

/// The terminal in game mode; dropping it puts the terminal back, also when
/// the game panics.
pub struct Terminal {
    saved: String,
}

fn stty(args: &[&str]) -> io::Result<String> {
    let out = Command::new("stty")
        .args(args)
        .stdin(Stdio::inherit())
        .stderr(Stdio::null())
        .output()?;
    if !out.status.success() {
        return Err(io::Error::other("stty failed: is this a terminal?"));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

impl Terminal {
    pub fn enter() -> io::Result<Terminal> {
        let saved = stty(&["-g"])?;
        stty(&["-echo", "-icanon", "-isig", "min", "1", "time", "0"])?;
        // Alternate screen, cursor hidden, screen cleared.
        print!("\x1b[?1049h\x1b[?25l\x1b[2J");
        io::stdout().flush()?;
        Ok(Terminal { saved })
    }

    /// Columns and rows, from `stty size` (80 × 24 when it cannot say).
    pub fn size() -> (u16, u16) {
        stty(&["size"])
            .ok()
            .and_then(|s| {
                let mut parts = s.split_whitespace().map(|p| p.parse::<u16>().ok());
                let rows = parts.next()??;
                let cols = parts.next()??;
                Some((cols, rows))
            })
            .unwrap_or((80, 24))
    }
}

impl Drop for Terminal {
    fn drop(&mut self) {
        print!("\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = io::stdout().flush();
        let _ = stty(&[&self.saved]);
    }
}

/// What the bytes read mean: Space, Up, W and K jump; Down, S and J duck (a
/// held key repeats, which keeps her down); Q, Esc and Ctrl+C quit.
pub fn keys(bytes: &[u8]) -> Vec<Key> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b' ' | b'w' | b'W' | b'k' | b'K' => out.push(Key::Jump),
            b's' | b'S' | b'j' | b'J' => out.push(Key::Duck),
            b'q' | b'Q' | 3 => out.push(Key::Quit),
            0x1b if bytes.get(i + 1) == Some(&b'[') => {
                match bytes.get(i + 2) {
                    Some(b'A') => out.push(Key::Jump),
                    Some(b'B') => out.push(Key::Duck),
                    _ => {}
                }
                i += 2;
            }
            0x1b => out.push(Key::Quit),
            _ => {}
        }
        i += 1;
    }
    out
}

/// The keys pressed, read on their own thread.
pub fn key_reader() -> Receiver<Key> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = [0u8; 16];
        let mut stdin = io::stdin();
        while let Ok(n) = stdin.read(&mut buf) {
            if n == 0 {
                break;
            }
            for key in keys(&buf[..n]) {
                if tx.send(key).is_err() {
                    return;
                }
            }
        }
    });
    rx
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_jump_and_quit_keys() {
        assert_eq!(keys(b" "), [Key::Jump]);
        assert_eq!(keys(b"\x1b[A"), [Key::Jump]);
        assert_eq!(keys(b"\x1b[B"), [Key::Duck]);
        assert_eq!(keys(b"\x1b[C"), []);
        assert_eq!(keys(b"s"), [Key::Duck]);
        assert_eq!(keys(b"q"), [Key::Quit]);
        assert_eq!(keys(&[3]), [Key::Quit]);
        assert_eq!(keys(b"\x1b"), [Key::Quit]);
        assert_eq!(keys(b"w k"), [Key::Jump, Key::Jump, Key::Jump]);
    }
}
