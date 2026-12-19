use core::fmt;
use std::{collections::VecDeque, error::Error, io};

fn sliding_min<T: PartialOrd + Clone>(values: &[T], k: usize) -> Vec<T> {
    if k == 0 {
        return Vec::new();
    }

    let mut deque = VecDeque::new();
    let mut out = Vec::with_capacity(values.len().saturating_sub(k - 1));

    for i in 0..values.len() {
        while deque.back().is_some_and(|&j| values[j] >= values[i]) {
            deque.pop_back();
        }
        deque.push_back(i);
        if deque[0] + k <= i {
            deque.pop_front();
        }
        if i + 1 >= k {
            out.push(values[deque[0]].clone());
        }
    }
    out
}

struct Field {
    altitude: Vec<u64>,
    width: usize,
    height: usize,
}

impl Field {
    fn costs(&self, w: usize, h: usize) -> Vec<u64> {
        if w == 0 || h == 0 || w > self.width || h > self.height {
            return Vec::new();
        }

        let s = self.width + 1;
        let mut sat = vec![0; s * (self.height + 1)];
        for y in 0..self.height {
            for x in 0..self.width {
                sat[(y + 1) * s + x + 1] =
                    self.altitude[y * self.width + x] + sat[y * s + x + 1] + sat[(y + 1) * s + x]
                        - sat[y * s + x];
            }
        }

        let row_min = self
            .altitude
            .chunks(self.width)
            .flat_map(|row| sliding_min(row, w))
            .collect::<Vec<_>>();

        let cols = self.width - w + 1;
        let rows = self.height - h + 1;
        let mut result = vec![0; cols * rows];

        for x in 0..cols {
            let column = (0..self.height)
                .map(|y| row_min[y * cols + x])
                .collect::<Vec<_>>();
            for (y, min) in sliding_min(&column, h).into_iter().enumerate() {
                let sum = sat[(y + h) * s + x + w] + sat[y * s + x]
                    - sat[y * s + x + w]
                    - sat[(y + h) * s + x];
                result[y * cols + x] = sum - min * w as u64 * h as u64;
            }
        }

        result
    }

    fn best_placement(&self, w: usize, h: usize) -> Option<(u64, usize, usize, usize, usize)> {
        let rotated = (w != h).then_some((h, w));

        std::iter::once((w, h))
            .chain(rotated)
            .flat_map(|(w, h)| {
                let cols = (self.width + 1).saturating_sub(w).max(1);
                self.costs(w, h)
                    .into_iter()
                    .enumerate()
                    .map(move |(i, cost)| (cost, i % cols, i / cols, w, h))
            })
            .min()
    }
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> fmt::Result {
        let cell = self
            .altitude
            .iter()
            .map(|n| n.to_string().len())
            .max()
            .unwrap_or(1);

        for row in self.altitude.chunks(self.width).take(self.height) {
            for (i, n) in row.iter().enumerate() {
                if i > 0 {
                    write!(f, " ")?;
                }
                write!(f, "{:^cell$}", n)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn read_input() -> Result<(Field, usize, usize, u64), Box<dyn Error>> {
    let mut lines = io::stdin().lines();

    let line = lines.next().ok_or("No area size line")??;
    let (width, height) = line.trim().split_once(" ").ok_or("No area sizes")?;
    let width = width.parse()?;
    let height = height.parse()?;

    let mut altitude = Vec::with_capacity(width * height);
    for line in lines.by_ref().take(height) {
        for num in line?.split_whitespace() {
            altitude.push(num.parse()?);
        }
    }

    let line = lines.next().ok_or("No ship size line")??;
    let (w, h) = line.trim().split_once(" ").ok_or("No ship sizes")?;
    let w = w.parse()?;
    let h = h.parse()?;

    let max = lines.next().ok_or("No max tries")??.trim().parse()?;

    Ok((
        Field {
            altitude,
            width,
            height,
        },
        w,
        h,
        max,
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (field, w, h, max) = read_input()?;

    eprintln!("{}", field);

    if let Some((min, col, row, w, h)) = field.best_placement(w, h) {
        eprintln!("col: {col}, row: {row}, width: {w}, height: {h}");
        eprintln!();
        if min <= max {
            println!("{}", min);
        } else {
            println!("Not Possible");
        }
    } else {
        println!("Not Possible");
    }

    Ok(())
}
