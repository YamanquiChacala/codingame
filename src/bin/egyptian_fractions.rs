use core::fmt;
use std::{
    error::Error,
    io,
    ops::{Add, AddAssign, Sub, SubAssign},
};

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Fraction {
    num: i64,
    den: i64,
}

impl Fraction {
    fn new(num: i64, den: i64) -> Option<Self> {
        if den == 0 {
            return None;
        }
        let g = gcd(num, den);
        let sign = den.signum();
        Some(Fraction {
            num: sign * num / g,
            den: sign * den / g,
        })
    }

    fn as_double(&self) -> f64 {
        self.num as f64 / self.den as f64
    }
}

impl Add for Fraction {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        let g = gcd(self.den, other.den);
        eprintln!("den1: {}, den2: {}, g: {}", self.den, other.den, g);
        let num = self.num * (other.den / g) + other.num * (self.den / g);
        let den = self.den / g * other.den;
        Self::new(num, den).expect("Denominators are never zero")
    }
}

impl AddAssign for Fraction {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, other: Self) -> Self {
        self + Fraction {
            num: -other.num,
            den: other.den,
        }
    }
}

impl SubAssign for Fraction {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

impl fmt::Display for Fraction {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let whole = self.num / self.den;
        let rem = self.num % self.den;

        if f.alternate() && whole != 0 {
            write!(f, "{} {}/{}", whole, rem.abs(), self.den)
        } else {
            write!(f, "{}/{}", self.num, self.den)
        }
    }
}

fn read_input() -> Result<Fraction, Box<dyn Error>> {
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    let (left, right) = line.trim().split_once("/").ok_or("Not a fraction")?;
    let num = left.parse()?;
    let den = right.parse()?;
    let result = Fraction::new(num, den).ok_or("Incorrect fraction")?;
    Ok(result)
}

fn get_egyptian_fraction(frac: Fraction) -> Vec<Fraction> {
    let goal = frac.as_double();
    let mut egypt_fracs = Vec::new();
    let mut remind = frac;

    if goal > 1.0 {
        let mut den = 0;
        loop {
            den += 1;
            let f = Fraction { num: 1, den };
            let new_remind = remind - f;
            if new_remind.as_double() > 0.0 {
                egypt_fracs.push(f);
                remind = new_remind;
            } else {
                break;
            }
        }
    }

    while remind.num > 0 {
        let den = remind.den / remind.num + i64::from(remind.den % remind.num != 0);
        let f: Fraction = Fraction { num: 1, den };
        egypt_fracs.push(f);
        remind -= f
    }

    egypt_fracs
}

fn main() -> Result<(), Box<dyn Error>> {
    let start = read_input()?;

    let fracs = get_egyptian_fraction(start);

    let result = fracs
        .iter()
        .map(|f| f.to_string())
        .collect::<Vec<_>>()
        .join(" + ");

    eprintln!("{start}");
    println!("{result}");

    Ok(())
}
