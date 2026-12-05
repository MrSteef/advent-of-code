use miette::miette;

use crate::part1::{apply, parse_actions};

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let input = input.lines().next().unwrap();
    let available_actions = parse_actions(input).map_err(|e| miette!(e))?;

    let mut seen = [false; 10_000];
    let mut pending = vec![0usize];
    let mut sum = 0usize;

    while let Some(input) = pending.pop() {
        for &action in &available_actions {
            let output = apply(input, action);
            let output = if output > 9999 { input } else { output };

            if !seen[output] {
                seen[output] = true;
                pending.push(output);
                sum += output;
            }
        }
    }

    Ok(sum.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!("35332647", process(input)?);
        Ok(())
    }
}
