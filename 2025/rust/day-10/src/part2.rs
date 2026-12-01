use miette::miette;
use nalgebra::DMatrix;
use num_rational::{Rational32};
use crate::parser::manual;
use crate::part1::Machine;
use num_traits::identities::{Zero, One};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_rest, machines) =
        manual(input).map_err(|e| miette!("parse error: {e:?}"))?;
    let first_machine = machines.get(0).unwrap();
    let mut matrix = first_machine.matrix();
    rref(&mut matrix);
    println!("{matrix}");

    Ok("".to_string())
}

impl Machine {
    fn matrix(&self) -> DMatrix<Rational32> {
        DMatrix::from_fn(self.jolts.len(), self.buttons.len() + 1, 
            |r, c| {
                if c == self.buttons.len() {Rational32::from(self.jolts[r])} else {
                    if self.buttons[c].contains(&r) {Rational32::from(1)} else {Rational32::from(0)}
                }
            }
        )
    }
}


// written by ChatGPT
fn rref(m: &mut DMatrix<Rational32>) {
    let (rows, cols) = m.shape();
    let mut lead = 0;

    for r in 0..rows {
        if lead >= cols { return; }

        // Find pivot row
        let mut i = r;
        while m[(i, lead)].is_zero() {
            i += 1;
            if i == rows {
                i = r;
                lead += 1;
                if lead == cols { return; }
            }
        }

        // Swap into place
        m.swap_rows(i, r);

        // Normalize pivot row
        let pivot = m[(r, lead)];
        if !pivot.is_one() {
            for c in 0..cols {
                m[(r, c)] /= pivot;
            }
        }

        // Clear other rows in this column
        for i in 0..rows {
            if i == r { continue; }
            let factor = m[(i, lead)];
            if !factor.is_zero() {
                for c in 0..cols {
                    let a = factor * m[(r, c)];
                    m[(i, c)] -= a;
                }
            }
        }

        lead += 1;
    }
}

fn pivot_info(
    m: &DMatrix<Rational32>,
) -> (Vec<Option<usize>>, Vec<usize>, Vec<usize>) {
    let rows = m.nrows();
    let cols = m.ncols();
    let var_cols = cols - 1; // ignore RHS

    let mut pivot_row_for_col = vec![None; var_cols];
    let mut pivot_cols = Vec::new();

    for r in 0..rows {
        // find first non-zero entry in this row (among variable columns)
        let mut pivot_col: Option<usize> = None;
        for c in 0..var_cols {
            if !m[(r, c)].is_zero() {
                pivot_col = Some(c);
                break;
            }
        }

        if let Some(c) = pivot_col {
            pivot_row_for_col[c] = Some(r);
            pivot_cols.push(c);
        }
    }

    let mut free_cols = Vec::new();
    for c in 0..var_cols {
        if pivot_row_for_col[c].is_none() {
            free_cols.push(c);
        }
    }

    (pivot_row_for_col, pivot_cols, free_cols)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input1 = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        assert_eq!("10", process(input1)?);

//         let input2 = "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}";
//         assert_eq!("12", process(input2)?);

//         let input3 = "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
//         assert_eq!("11", process(input3)?);

//         let input_all = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
// [...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
// [.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";
//         assert_eq!("33", process(input_all)?);

        Ok(())
    }
}
