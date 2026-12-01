use itertools::Itertools;
use miette::miette;

use crate::parser::manual;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (_rest, machines) = manual(input)
        .map_err(|e| miette!("parse error: {e:?}"))?;

    let total = machines
        .iter()
        .map(|machine| {
            (0..machine.buttons.len())
                .find(|&n| {
                    machine
                        .buttons
                        .iter()
                        .combinations(n)
                        .any(|button_set| {
                            press_buttons(
                                machine.indicators.len(),
                                &button_set,
                            ) == machine.indicators
                        })
                })
                .unwrap()
        })
        .sum::<usize>();

    Ok(total.to_string())
}

fn press_buttons(
    nr_of_indicators: usize,
    buttons: &[&Vec<usize>],
) -> Vec<bool> {
    let counts = buttons.iter().copied().flatten().counts();
    (0..nr_of_indicators)
        .map(|index| {
            counts
                .get(&index)
                .map_or(false, |count| count % 2 == 1)
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
pub struct Machine {
    pub indicators: Vec<bool>,
    pub buttons: Vec<Vec<usize>>,
    pub jolts: Vec<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        assert_eq!("2", process(input)?);
        Ok(())
    }
}
