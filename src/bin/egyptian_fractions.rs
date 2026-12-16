use core::fmt;
use std::{
    error::Error,
    ops::{Add, Sub},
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
}

impl Add for Fraction {
    type Output = Fraction;

    fn add(self, other: Fraction) -> Fraction {
        let g = gcd(self.den, other.den);
        let num = self.num * (other.den / g) + other.num * (self.den / g);
        let den = self.den / g * other.den;
        Fraction::new(num, den).expect("Denominators are never zero")
    }
}

impl Sub for Fraction {
    type Output = Fraction;

    fn sub(self, other: Fraction) -> Fraction {
        self + Fraction {
            num: -other.num,
            den: other.den,
        }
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

fn main() -> Result<(), Box<dyn Error>> {
    let a = Fraction::new(-3, 8).ok_or("Wrong")?;
    let b = Fraction::new(7, 6).ok_or("Wrong")?;

    println!("{a} - {b} = {}", a - b);
    Ok(())
}
