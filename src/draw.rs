//! One frame of the game as text with colour codes: the score, the flame,
//! the stones and the ground, drawn into a grid and sent in one write.

use crate::game::{FLAME_H, FLAME_X, Game, Phase};

/// Colours: the dots' orange for the flame, stone grey, muted text.
const FLAME: &str = "\x1b[38;2;255;122;26m";
const STONE: &str = "\x1b[38;2;168;162;158m";
const MUTED: &str = "\x1b[38;2;120;113;108m";
const BRIGHT: &str = "\x1b[38;2;250;250;249m";
const RESET: &str = "\x1b[0m";

/// The flame, top row first, two cells wide.
const FLAME_ART: [&str; 2] = ["▗▖", "▟▙"];

/// Rows from the ground line up to where the flame and stones run.
pub const FIELD_ROWS: usize = 8;

/// A cell: its character and colour.
type Cell = (char, &'static str);

/// The frame for a terminal `cols` × `rows`; the field sits in its middle.
pub fn frame(game: &Game, cols: usize, rows: usize) -> String {
    let mut grid: Vec<Vec<Cell>> = vec![vec![(' ', RESET); cols]; rows];
    let ground = (rows / 2 + FIELD_ROWS / 2).min(rows.saturating_sub(2));
    let put = |grid: &mut Vec<Vec<Cell>>, row: isize, col: isize, cell: Cell| {
        if row >= 0 && col >= 0 && (row as usize) < rows && (col as usize) < cols {
            grid[row as usize][col as usize] = cell;
        }
    };

    // The ground: a thin line with a few specks that run with the stones.
    for c in 0..cols {
        put(&mut grid, ground as isize, c as isize, ('─', MUTED));
        let speck = (c as f64 + game.distance) as usize;
        if speck.is_multiple_of(23) || speck.is_multiple_of(37) {
            put(&mut grid, ground as isize + 1, c as isize, ('·', MUTED));
        }
    }

    // The stones: blocks standing on the ground.
    for s in &game.stones {
        for dx in 0..s.width as isize {
            for dy in 0..s.height as isize {
                put(
                    &mut grid,
                    ground as isize - 1 - dy,
                    s.x.floor() as isize + dx,
                    ('█', STONE),
                );
            }
        }
    }

    // The flame, lifted by its height.
    let lift = game.height.round() as isize;
    for (i, line) in FLAME_ART.iter().enumerate() {
        let row = ground as isize - FLAME_H as isize + i as isize - lift;
        for (j, ch) in line.chars().enumerate() {
            put(&mut grid, row, FLAME_X as isize + j as isize, (ch, FLAME));
        }
    }

    // The score at the top right of the field, and a line in the middle.
    let top = ground.saturating_sub(FIELD_ROWS + 2);
    let score = format!("best {:05}   {:05}", game.best.max(game.score()), game.score());
    write_text(
        &mut grid,
        top,
        cols.saturating_sub(score.chars().count() + 2),
        &score,
        BRIGHT,
    );
    let message = match game.phase {
        Phase::Ready => Some("space to jump · q to quit"),
        Phase::Out => Some("out · space to run again · q to quit"),
        Phase::Running => None,
    };
    if let Some(m) = message {
        write_text(&mut grid, top + 2, cols.saturating_sub(m.chars().count()) / 2, m, MUTED);
    }

    // One string: move home, then each row with colour changes only where needed.
    let mut out = String::with_capacity(rows * cols * 4);
    out.push_str("\x1b[H");
    for (r, row) in grid.iter().enumerate() {
        let mut colour = "";
        for &(ch, c) in row {
            if c != colour {
                out.push_str(c);
                colour = c;
            }
            out.push(ch);
        }
        out.push_str(RESET);
        if r + 1 < rows {
            out.push_str("\r\n");
        }
    }
    out
}

fn write_text(grid: &mut [Vec<Cell>], row: usize, col: usize, text: &str, colour: &'static str) {
    if let Some(line) = grid.get_mut(row) {
        for (i, ch) in text.chars().enumerate() {
            if let Some(cell) = line.get_mut(col + i) {
                *cell = (ch, colour);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Stone;

    fn plain(frame: &str) -> Vec<String> {
        // Without the escape codes: one string per row.
        let mut text = String::new();
        let mut skip = false;
        for ch in frame.chars() {
            match (skip, ch) {
                (false, '\x1b') => skip = true,
                (true, c) if c.is_ascii_alphabetic() => skip = false,
                (true, _) => {}
                (false, c) => text.push(c),
            }
        }
        text.split("\r\n").map(str::to_string).collect()
    }

    #[test]
    fn draws_ground_flame_stone_and_score() {
        let mut game = Game::new(60.0, 1234, 3);
        game.stones.push(Stone {
            x: 30.0,
            width: 2.0,
            height: 2.0,
        });
        let rows = plain(&frame(&game, 60, 24));
        assert_eq!(rows.len(), 24);
        assert!(rows.iter().all(|r| r.chars().count() == 60));
        let ground = rows.iter().position(|r| r.starts_with("──")).unwrap();
        assert!(rows[ground - 1].contains("▟▙"));
        assert_eq!(rows[ground - 1].chars().nth(30), Some('█'));
        assert_eq!(rows[ground - 2].chars().nth(31), Some('█'));
        assert!(rows.iter().any(|r| r.contains("best 01234")));
        assert!(rows.iter().any(|r| r.contains("space to jump")));
    }

    #[test]
    fn fits_a_tiny_terminal() {
        let game = Game::new(10.0, 0, 3);
        let rows = plain(&frame(&game, 10, 4));
        assert_eq!(rows.len(), 4);
    }
}
