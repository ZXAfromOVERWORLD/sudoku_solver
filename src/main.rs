use std::env;
use std::fmt;
use std::process;

const SIZE: usize = 9;
const BOX: usize = 3;

#[derive(Clone)]
struct Board {
    cells: [[u8; SIZE]; SIZE],
}

impl Board {
    fn parse(input: &str) -> Result<Self, String> {
        let chars: Vec<char> = input
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();

        if chars.len() != SIZE * SIZE {
            return Err(format!(
                "expected {} cells, got {}",
                SIZE * SIZE,
                chars.len()
            ));
        }

        let mut cells = [[0u8; SIZE]; SIZE];
        for (i, ch) in chars.into_iter().enumerate() {
            let digit = match ch {
                '1'..='9' => ch.to_digit(10).unwrap() as u8,
                '0' | '.' | '_' => 0,
                _ => {
                    return Err(format!(
                        "invalid character '{ch}' at position {i} (use 1-9 or . / 0 for empty)"
                    ));
                }
            };
            cells[i / SIZE][i % SIZE] = digit;
        }

        let board = Board { cells };
        if !board.is_valid() {
            return Err("puzzle violates sudoku rules".into());
        }
        Ok(board)
    }

    fn is_valid(&self) -> bool {
        for i in 0..SIZE {
            let mut row = [false; 10];
            let mut col = [false; 10];
            for j in 0..SIZE {
                let r = self.cells[i][j] as usize;
                let c = self.cells[j][i] as usize;
                if r != 0 {
                    if row[r] {
                        return false;
                    }
                    row[r] = true;
                }
                if c != 0 {
                    if col[c] {
                        return false;
                    }
                    col[c] = true;
                }
            }
        }

        for br in (0..SIZE).step_by(BOX) {
            for bc in (0..SIZE).step_by(BOX) {
                let mut seen = [false; 10];
                for r in br..br + BOX {
                    for c in bc..bc + BOX {
                        let v = self.cells[r][c] as usize;
                        if v == 0 {
                            continue;
                        }
                        if seen[v] {
                            return false;
                        }
                        seen[v] = true;
                    }
                }
            }
        }
        true
    }

    fn candidates(&self, row: usize, col: usize) -> u16 {
        let mut mask: u16 = 0b11_1111_1110; // bits 1..=9 set
        for i in 0..SIZE {
            mask &= !(1u16 << self.cells[row][i]);
            mask &= !(1u16 << self.cells[i][col]);
        }
        let br = (row / BOX) * BOX;
        let bc = (col / BOX) * BOX;
        for r in br..br + BOX {
            for c in bc..bc + BOX {
                mask &= !(1u16 << self.cells[r][c]);
            }
        }
        mask
    }

    fn find_best_empty(&self) -> Option<(usize, usize, u16)> {
        let mut best: Option<(usize, usize, u16, u32)> = None;
        for r in 0..SIZE {
            for c in 0..SIZE {
                if self.cells[r][c] != 0 {
                    continue;
                }
                let mask = self.candidates(r, c);
                let count = mask.count_ones();
                if count == 0 {
                    return None;
                }
                if best.is_none_or(|(_, _, _, n)| count < n) {
                    best = Some((r, c, mask, count));
                    if count == 1 {
                        return Some((r, c, mask));
                    }
                }
            }
        }
        best.map(|(r, c, mask, _)| (r, c, mask))
    }

    fn solve(&mut self) -> bool {
        let Some((row, col, mask)) = self.find_best_empty() else {
            return self.cells.iter().flatten().all(|&v| v != 0);
        };

        let mut bits = mask;
        while bits != 0 {
            let digit = bits.trailing_zeros() as u8;
            bits &= bits - 1;
            self.cells[row][col] = digit;
            if self.solve() {
                return true;
            }
            self.cells[row][col] = 0;
        }
        false
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "┌───────┬───────┬───────┐")?;
        for r in 0..SIZE {
            write!(f, "│")?;
            for c in 0..SIZE {
                let cell = self.cells[r][c];
                if cell == 0 {
                    write!(f, " .")?;
                } else {
                    write!(f, " {cell}")?;
                }
                if c % BOX == BOX - 1 {
                    write!(f, " │")?;
                }
            }
            writeln!(f)?;
            if r == SIZE - 1 {
                write!(f, "└───────┴───────┴───────┘")?;
            } else if r % BOX == BOX - 1 {
                writeln!(f, "├───────┼───────┼───────┤")?;
            }
        }
        Ok(())
    }
}

fn usage() -> ! {
    eprintln!(
        "Usage: sudoku [puzzle]

Solve a 9x9 Sudoku. Pass 81 characters: digits 1-9 for clues,
and '.', '0', or '_' for empty cells. Whitespace is ignored.

If no puzzle is given, a sample puzzle is solved.

Example:
  sudoku 53..7....6..195....98....6.8...6...34..8.3..17...2...6.6....28....419..5....8..79"
    );
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        usage();
    }

    let input = if args.is_empty() {
        // Classic easy puzzle
        "530070000\
         600195000\
         098000060\
         800060003\
         400803001\
         700020006\
         060000280\
         000419005\
         000080079"
            .to_string()
    } else if args.len() == 1 {
        args[0].clone()
    } else {
        usage();
    };

    let mut board = match Board::parse(&input) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    };

    println!("Puzzle:\n{board}\n");

    if board.solve() {
        println!("Solution:\n{board}");
    } else {
        eprintln!("No solution found.");
        process::exit(1);
    }
}
