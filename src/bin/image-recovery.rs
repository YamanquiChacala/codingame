use std::{
    error::Error,
    io::{self, stderr, Write},
};

#[derive(Debug)]
struct DiagnosticLog {
    row: usize,
    col: usize,
    turn: i32,
    radius: usize,
}

#[derive(Clone, Copy)]
enum Rotation {
    Clockwise,
    CounterClockwise,
    Half,
}

impl Rotation {
    fn from_turns(turns: i32) -> Option<Rotation> {
        match turns.rem_euclid(4) {
            0 => None,
            1 => Some(Rotation::Clockwise),
            2 => Some(Rotation::Half),
            3 => Some(Rotation::CounterClockwise),
            _ => unreachable!(),
        }
    }
}

struct Image {
    data: Vec<u8>,
    height: usize,
    width: usize,
}

impl Image {
    fn draw_to<W: Write>(&self, out: &mut W) -> io::Result<()> {
        for row in self.data.chunks(self.width) {
            writeln!(out, "{}", String::from_utf8_lossy(row))?;
        }
        Ok(())
    }

    fn draw(&self) {
        let _ = self.draw_to(&mut io::stdout());
    }

    fn fix(&mut self, log: DiagnosticLog) {
        if let Some(rotation) = Rotation::from_turns(-log.turn) {
            self.rotate_square(log.col, log.row, log.radius, rotation)
        }
    }

    fn rotate_square(&mut self, cx: usize, cy: usize, radius: usize, rotation: Rotation) {
        let side = 2 * radius + 1;

        let (Some(x0), Some(y0)) = (cx.checked_sub(radius), cy.checked_sub(radius)) else {
            panic!("Outside image bounds");
        };

        if x0 + side > self.width || y0 + side > self.height {
            panic!("Outside image bounds");
        }

        let mut snapshot = Vec::with_capacity(side * side);
        for y in 0..side {
            let start = (y0 + y) * self.width + x0;
            snapshot.extend_from_slice(&self.data[start..start + side]);
        }

        let last = side - 1;
        for y in 0..side {
            for x in 0..side {
                let (sx, sy) = match rotation {
                    Rotation::Clockwise => (y, last - x),
                    Rotation::CounterClockwise => (last - y, x),
                    Rotation::Half => (last - x, last - y),
                };
                self.data[(y0 + y) * self.width + (x0 + x)] = snapshot[sy * side + sx];
            }
        }
    }
}

fn read_input() -> Result<(Image, Vec<DiagnosticLog>), Box<dyn Error>> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let mut sizes = line.split_whitespace();
    let height = sizes.next().ok_or("Missing height")?.parse()?;
    let width = sizes.next().ok_or("Missing width")?.parse()?;

    line.clear();
    io::stdin().read_line(&mut line)?;
    let log_length = line.trim().parse()?;

    let mut logs = Vec::with_capacity(log_length);
    line.clear();
    io::stdin().read_line(&mut line)?;
    let mut log_parts = line.split_whitespace();
    while let Some(row) = log_parts.next() {
        logs.push(DiagnosticLog {
            row: row.parse()?,
            col: log_parts.next().ok_or("Missing col")?.parse()?,
            turn: log_parts.next().ok_or("Missing turn")?.parse()?,
            radius: log_parts.next().ok_or("Missing radius")?.parse()?,
        })
    }
    assert_eq!(logs.len(), log_length, "Wrong number of logs");

    let mut data: Vec<u8> = Vec::with_capacity(height * width);
    for line in io::stdin().lines() {
        let line = line?;
        assert_eq!(line.len(), width, "Wrong image line width");
        data.extend_from_slice(line.as_bytes());
    }
    assert_eq!(data.len(), height * width, "Wrong image height");

    Ok((
        Image {
            data,
            height,
            width,
        },
        logs,
    ))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (mut image, logs) = read_input()?;

    image.draw_to(&mut stderr())?;

    for log in logs.into_iter().rev() {
        eprintln!("{:?}", log);
        image.fix(log);
    }

    image.draw();
    Ok(())
}
