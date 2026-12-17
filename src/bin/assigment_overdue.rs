use std::{error::Error, io};

#[derive(Debug)]
struct Assigment {
    id: usize,
    days: u64,
    penalty: u64,
}

impl Ord for Assigment {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (other.penalty * self.days)
            .cmp(&(self.penalty * other.days))
            .then_with(|| self.id.cmp(&other.id))
    }
}

impl PartialOrd for Assigment {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Assigment {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for Assigment {}

fn read_input() -> Result<Vec<Assigment>, Box<dyn Error>> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let n = line.trim().parse()?;

    let mut assigments = Vec::with_capacity(n);

    for (index, line) in io::stdin().lines().enumerate() {
        let line = line?;
        let (left, right) = line.trim().split_once(" ").ok_or("Not an assigment")?;
        let days = left.parse()?;
        let penalty = right.parse()?;
        let assigment = Assigment {
            id: index + 1,
            days,
            penalty,
        };
        assigments.push(assigment);
    }

    assert_eq!(assigments.len(), n, "Wrong number of assigments");

    Ok(assigments)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut assigments = read_input()?;
    assigments.sort();

    let sequence = assigments
        .iter()
        .map(|a| a.id.to_string())
        .collect::<Vec<_>>()
        .join(" ");

    let (_, total_penalty) = assigments.iter().fold((0, 0), |(day, total), a| {
        let day = day + a.days;
        (day, total + day * a.penalty)
    });

    println!("{sequence}");
    println!("{}", total_penalty);
    Ok(())
}
