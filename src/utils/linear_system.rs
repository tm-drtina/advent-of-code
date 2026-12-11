use std::collections::HashMap;

use itertools::Itertools;
use num::{Integer, Zero};

pub struct LinearSystem<'a, Coeff, Value> {
    vars: Vec<&'a str>,
    rows: Vec<(Vec<Coeff>, Value)>,
    results: HashMap<&'a str, Value>,
}

impl<'a, Coeff, Value> LinearSystem<'a, Coeff, Value>
where
    Coeff: Integer + Clone,
    Value: std::ops::Mul<Coeff, Output = Value>
        + std::ops::Sub<Output = Value>
        + std::ops::Div<Coeff, Output = Value>
        + Clone,
{
    pub fn new(vars: Vec<&'a str>) -> Self {
        Self {
            vars,
            rows: Vec::new(),
            results: HashMap::new(),
        }
    }
    pub fn add_row(&mut self, coeffs: impl Iterator<Item = (&'a str, Coeff)>, rhs: Value) {
        let mut row = Vec::from_fn(self.vars.len(), |_| Coeff::zero());
        for (var, coeff) in coeffs {
            row[self.vars.iter().position(|v| *v == var).unwrap()] = coeff;
        }
        self.rows.push((row, rhs));
    }

    fn gaussian_elimination(&mut self) {
        // debug_assert!(self.rows.len() >= self.vars.len(), "Don't have enough rows for vars");

        let mut row_i = 0;
        for var_i in (0..self.vars.len()).rev() {
            if let Some(pos) = self
                .rows
                .iter()
                .skip(row_i)
                .position(|(r, _)| !r[var_i].is_zero())
            {
                self.rows.swap(row_i, row_i + pos);
            } else {
                continue;
            }

            let (coeffs, rhs) = self.rows[row_i].clone();

            for j in (row_i + 1)..self.rows.len() {
                if self.rows[j].0[var_i].is_zero() {
                    continue;
                }
                let (coeffs_curr, rhs_curr) = &mut self.rows[j];

                let lcm = coeffs[var_i].lcm(&coeffs_curr[var_i]);
                let ka = lcm.clone() / coeffs[var_i].clone();
                let kb = lcm / coeffs_curr[var_i].clone();
                for p in 0..=var_i {
                    coeffs_curr[p] =
                        kb.clone() * coeffs_curr[p].clone() - ka.clone() * coeffs[p].clone();
                }
                debug_assert!(coeffs_curr[var_i].is_zero());
                *rhs_curr = rhs_curr.clone() * kb - rhs.clone() * ka;
            }

            row_i += 1;
        }
    }

    fn propagate_back(&mut self) {
        for row_i in (0..self.rows.len()).rev() {
            let pos = &self.rows[row_i]
                .0
                .iter()
                .positions(|c| !c.is_zero())
                .collect_vec();
            match pos.len() {
                #[allow(clippy::match_same_arms)]
                0 => {
                    // all zero
                }
                1 => {
                    // proper elimination
                    let var_i = pos[0];
                    let new_rhs = self.rows[row_i].1.clone() / self.rows[row_i].0[var_i].clone();
                    self.results.insert(self.vars[var_i], new_rhs.clone());
                    self.rows[row_i].0[var_i] = Coeff::one();

                    for (coeffs_update, rhs_update) in self.rows.iter_mut().take(row_i) {
                        *rhs_update =
                            rhs_update.clone() - new_rhs.clone() * coeffs_update[var_i].clone();
                        coeffs_update[var_i] = Coeff::zero();
                    }
                }
                _ => {
                    // unresolvable
                }
            }
        }
    }

    pub fn solve(&mut self) {
        self.gaussian_elimination();

        while let Some((coeffs, _rhs)) = self.rows.last() {
            if coeffs.iter().all(Zero::is_zero) {
                self.rows.pop().unwrap();
            } else {
                break;
            }
        }

        self.propagate_back();
    }

    pub fn get_value(&self, var_name: &str) -> &Value {
        &self.results[var_name]
    }
}

impl<Coeff, Value> std::fmt::Debug for LinearSystem<'_, Coeff, Value>
where
    Coeff: std::fmt::Debug,
    Value: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (r, rhs) in &self.rows {
            for rr in r {
                f.write_fmt(format_args!("{rr:-3?} "))?;
            }
            f.write_fmt(format_args!("| {rhs:?}"))?;
        }
        Ok(())
    }
}
