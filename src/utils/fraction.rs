use num::Integer as _;

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    a: isize,
    b: isize,
}
impl From<isize> for Fraction {
    fn from(value: isize) -> Self {
        Self { a: value, b: 1 }
    }
}
impl Fraction {
    pub fn new(mut a: isize, mut b: isize) -> Self {
        if b < 0 {
            a = -a;
            b = -b;
        }
        let gcd = a.gcd(&b);
        a /= gcd;
        b /= gcd;
        Self { a, b }
    }

    pub fn try_to_int(self) -> Option<isize> {
        if self.b == 1 { Some(self.a) } else { None }
    }
}
impl std::ops::Neg for Fraction {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            a: -self.a,
            b: self.b,
        }
    }
}
impl std::ops::Add for Fraction {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        let lcm = self.b.lcm(&rhs.b);
        let mul_left = lcm / self.b;
        let right_mul = lcm / rhs.b;
        Self::new(self.a * mul_left + rhs.a * right_mul, self.b * mul_left)
    }
}
impl std::ops::Sub for Fraction {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self + (-rhs)
    }
}
impl std::ops::Mul<isize> for Fraction {
    type Output = Self;

    fn mul(self, rhs: isize) -> Self::Output {
        Self::new(self.a * rhs, self.b)
    }
}
impl std::ops::Div<isize> for Fraction {
    type Output = Self;

    fn div(self, rhs: isize) -> Self::Output {
        #[allow(clippy::suspicious_arithmetic_impl)]
        Self::new(self.a, self.b * rhs)
    }
}
impl std::fmt::Debug for Fraction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{}", self.a))?;
        if self.b != 1 {
            f.write_fmt(format_args!("/{}", self.b))?;
        }
        Ok(())
    }
}
