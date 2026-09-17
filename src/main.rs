use std::io::{self, Write};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{env, thread};

struct Life {
    w: usize,
    h: usize,
    cells: Vec<bool>,
}

impl Life {
    fn random(w: usize, h: usize, seed: u64) -> Self {
        // xorshift64, good enough for a soup and saves a dependency
        let mut s = seed | 1;
        let cells = (0..w * h)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 7;
                s ^= s << 17;
                s.is_multiple_of(4)
            })
            .collect();
        Life { w, h, cells }
    }

    fn alive_neighbors(&self, x: usize, y: usize) -> usize {
        let mut n = 0;
        // wrap around the edges (torus)
        for dy in [self.h - 1, 0, 1] {
            for dx in [self.w - 1, 0, 1] {
                if (dx, dy) != (0, 0) && self.cells[(y + dy) % self.h * self.w + (x + dx) % self.w]
                {
                    n += 1;
                }
            }
        }
        n
    }

    fn step(&self) -> Self {
        let cells = (0..self.w * self.h)
            .map(|i| {
                let n = self.alive_neighbors(i % self.w, i / self.w);
                n == 3 || (n == 2 && self.cells[i])
            })
            .collect();
        Life {
            w: self.w,
            h: self.h,
            cells,
        }
    }

    fn render(&self) -> String {
        self.cells
            .chunks(self.w)
            .map(|row| {
                row.iter()
                    .map(|&c| if c { "██" } else { "  " })
                    .collect::<String>()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn main() {
    let args: Vec<usize> = env::args()
        .skip(1)
        .map(|a| {
            a.parse()
                .expect("usage: game-of-life [width] [height] [delay_ms]")
        })
        .collect();
    let arg = |i: usize, default| args.get(i).copied().unwrap_or(default).max(1);
    let (w, h, delay) = (arg(0, 40), arg(1, 30), arg(2, 80));

    let seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64;
    let mut life = Life::random(w, h, seed);
    let mut out = io::stdout().lock();
    write!(out, "\x1b[2J").unwrap();

    let mut generation = 0u64;
    loop {
        let alive = life.cells.iter().filter(|&&c| c).count();
        write!(
            out,
            "\x1b[H{}\ngen {generation}  alive {alive}  (ctrl+c to quit)\x1b[K",
            life.render()
        )
        .unwrap();
        out.flush().unwrap();
        life = life.step();
        generation += 1;
        thread::sleep(Duration::from_millis(delay as u64));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(w: usize, h: usize, alive: &[(usize, usize)]) -> Life {
        let mut cells = vec![false; w * h];
        for &(x, y) in alive {
            cells[y * w + x] = true;
        }
        Life { w, h, cells }
    }

    #[test]
    fn blinker_oscillates() {
        let horizontal = grid(5, 5, &[(1, 2), (2, 2), (3, 2)]);
        let vertical = grid(5, 5, &[(2, 1), (2, 2), (2, 3)]);
        assert_eq!(horizontal.step().cells, vertical.cells);
        assert_eq!(vertical.step().cells, horizontal.cells);
    }

    #[test]
    fn block_is_stable_across_wrapped_corner() {
        let block = grid(4, 4, &[(0, 0), (3, 0), (0, 3), (3, 3)]);
        assert_eq!(block.step().cells, block.cells);
    }
}
