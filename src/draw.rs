//! One frame of the game as text with colours: the score, Ember the cat,
//! the stones and birds, and the ground, drawn into a grid and sent in one
//! write. Before the first jump only a short stretch of ground shows; it
//! rolls out across the screen as the run begins.

use crate::game::{CAT_H, CAT_X, Game, Kind, MILESTONE, Phase, Pose};

/// Colours: the dots' orange for Ember, stone grey, muted and bright text.
const CAT: &str = "\x1b[38;2;255;122;26m";
const FACE: &str = "\x1b[38;2;250;250;249m";
const STONE: &str = "\x1b[38;2;168;162;158m";
const BIRD: &str = "\x1b[38;2;214;211;209m";
const MUTED: &str = "\x1b[38;2;120;113;108m";
const BRIGHT: &str = "\x1b[38;2;250;250;249m";
const RESET: &str = "\x1b[0m";

/// Ember, top row first, five cells wide. Her eyes and mouth are white.
fn cat_art(pose: Pose) -> [&'static str; 3] {
    match pose {
        Pose::Stand => [" ▲ ▲ ", "(•ω•)", " ╯ ╰ "],
        Pose::Run(true) => [" ▲ ▲ ", "(•ω•)", " ╯  ╯"],
        Pose::Run(false) => [" ▲ ▲ ", "(•ω•)", "╰  ╰ "],
        Pose::Jump => [" ▲ ▲ ", "(•ω•)", " ╵ ╵ "],
        // Ducking she squashes flat: no top row.
        Pose::Duck(true) => ["", "(-ω-)", " ╯ ╯ "],
        Pose::Duck(false) => ["", "(-ω-)", "╰ ╰  "],
        Pose::Hit => [" ▲ ▲ ", "(×ω×)", " ╯ ╰ "],
    }
}

/// A bird, three cells wide, wings up or down.
fn bird_art(up: bool) -> &'static str {
    if up { "\\^/" } else { "/v\\" }
}

/// Rows from the ground line up to where Ember and the birds fly.
pub const FIELD_ROWS: usize = 9;
/// The bit of ground under Ember before the run starts.
const START_GROUND: usize = 14;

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

    // The ground: a short stretch at first, rolled out as the run begins,
    // with a few specks that run with everything else.
    let shown = match game.phase {
        Phase::Ready => START_GROUND,
        Phase::Intro(done) => START_GROUND + (cols.saturating_sub(START_GROUND) as f64 * done) as usize,
        _ => cols,
    };
    for c in 0..shown.min(cols) {
        put(&mut grid, ground as isize, c as isize, ('─', MUTED));
        let speck = (c as f64 + game.distance) as usize;
        if speck.is_multiple_of(23) || speck.is_multiple_of(37) {
            put(&mut grid, ground as isize + 1, c as isize, ('·', MUTED));
        }
    }

    // Stones stand on the ground; birds fly at their height, flapping.
    let flap = ((game.clock * 6.0) as u64).is_multiple_of(2);
    for o in &game.obstacles {
        let col = o.x.floor() as isize;
        match o.kind {
            Kind::Stone => {
                for dx in 0..o.width as isize {
                    for dy in 0..o.height as isize {
                        put(&mut grid, ground as isize - 1 - dy, col + dx, ('█', STONE));
                    }
                }
            }
            Kind::Bird => {
                let row = ground as isize - 1 - o.bottom as isize;
                for (i, ch) in bird_art(flap).chars().enumerate() {
                    put(&mut grid, row, col + i as isize, (ch, BIRD));
                }
            }
        }
    }

    // Ember, lifted by her jump.
    let lift = game.height.round() as isize;
    for (i, line) in cat_art(game.pose()).iter().enumerate() {
        let row = ground as isize - CAT_H as isize + i as isize - lift;
        for (j, ch) in line.chars().enumerate() {
            if ch != ' ' {
                let colour = if i == 1 && (1..4).contains(&j) { FACE } else { CAT };
                put(&mut grid, row, CAT_X as isize + j as isize, (ch, colour));
            }
        }
    }

    // The score, top right, once the run begins. Passing a hundred, it
    // shows that hundred and blinks for a moment.
    let top = ground.saturating_sub(FIELD_ROWS + 2);
    if game.phase != Phase::Ready {
        let blink = game.flash > 0.0 && ((game.flash * 6.0) as u64).is_multiple_of(2);
        let score = if game.flash > 0.0 {
            game.score() / MILESTONE * MILESTONE
        } else {
            game.score()
        };
        let current = if blink {
            "     ".to_string()
        } else {
            format!("{score:05}")
        };
        let best = if game.best > 0 {
            format!("HI {:05}  ", game.best)
        } else {
            String::new()
        };
        let text = format!("{best}{current}");
        write_text(
            &mut grid,
            top,
            cols.saturating_sub(text.chars().count() + 2),
            &text,
            BRIGHT,
        );
    }
    let message = match game.phase {
        Phase::Ready => Some(("press space to start", "↑ or space jumps · ↓ ducks · q quits")),
        Phase::Out => Some(("G A M E   O V E R", "space to run again · q to quit")),
        _ => None,
    };
    if let Some((first, second)) = message {
        let row = ground.saturating_sub(FIELD_ROWS / 2 + 3);
        write_text(
            &mut grid,
            row,
            cols.saturating_sub(first.chars().count()) / 2,
            first,
            BRIGHT,
        );
        write_text(
            &mut grid,
            row + 1,
            cols.saturating_sub(second.chars().count()) / 2,
            second,
            MUTED,
        );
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
    use crate::game::Obstacle;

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

    fn ground_row(rows: &[String]) -> usize {
        rows.iter().position(|r| r.starts_with("──")).unwrap()
    }

    #[test]
    fn starts_with_ember_on_a_short_bit_of_ground_and_no_score() {
        let game = Game::new(60.0, 0, 3);
        let rows = plain(&frame(&game, 60, 24));
        assert_eq!(rows.len(), 24);
        assert!(rows.iter().all(|r| r.chars().count() == 60));
        let ground = ground_row(&rows);
        assert_eq!(rows[ground].chars().filter(|&c| c == '─').count(), START_GROUND);
        assert!(rows[ground - 2].contains("(•ω•)"));
        assert!(rows[ground - 3].contains("▲ ▲"));
        assert!(rows.iter().any(|r| r.contains("press space to start")));
        assert!(!rows.iter().any(|r| r.contains("00000")));
    }

    #[test]
    fn running_draws_the_whole_ground_obstacles_and_score() {
        let mut game = Game::new(60.0, 1234, 3);
        game.phase = Phase::Running;
        game.obstacles.push(Obstacle {
            kind: Kind::Stone,
            x: 30.0,
            width: 2.0,
            height: 2.0,
            bottom: 0.0,
        });
        game.obstacles.push(Obstacle {
            kind: Kind::Bird,
            x: 40.0,
            width: 3.0,
            height: 1.0,
            bottom: 2.0,
        });
        let rows = plain(&frame(&game, 60, 24));
        let ground = ground_row(&rows);
        assert_eq!(rows[ground].chars().filter(|&c| c == '─').count(), 60);
        assert_eq!(rows[ground - 1].chars().nth(30), Some('█'));
        assert_eq!(rows[ground - 2].chars().nth(31), Some('█'));
        let bird = rows[ground - 3].chars().skip(40).take(3).collect::<String>();
        assert!(bird == "\\^/" || bird == "/v\\", "bird {bird}");
        assert!(rows.iter().any(|r| r.contains("HI 01234  00000")));
    }

    #[test]
    fn ducking_she_is_one_row_lower() {
        let mut game = Game::new(60.0, 0, 3);
        game.phase = Phase::Running;
        game.duck();
        let rows = plain(&frame(&game, 60, 24));
        let ground = ground_row(&rows);
        assert!(rows[ground - 2].contains("(-ω-)"));
        assert!(!rows[ground - 3].contains('▲'));
    }

    #[test]
    fn a_hit_shows_game_over_and_her_crossed_eyes() {
        let mut game = Game::new(60.0, 0, 3);
        game.phase = Phase::Out;
        let rows = plain(&frame(&game, 60, 24));
        assert!(rows.iter().any(|r| r.contains("G A M E   O V E R")));
        assert!(rows.iter().any(|r| r.contains("(×ω×)")));
    }

    #[test]
    fn fits_a_tiny_terminal() {
        let game = Game::new(10.0, 0, 3);
        assert_eq!(plain(&frame(&game, 10, 4)).len(), 4);
    }
}
