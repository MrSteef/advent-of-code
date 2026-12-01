use std::collections::HashMap;

use itertools::Itertools;
use miette::IntoDiagnostic;

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut counts = HashMap::<u32, u32>::new();

    for line in input.lines() {
        let number =
            line.parse::<u32>().into_diagnostic()?;
        *counts.entry(number).or_default() += 1;
    }

    let top_three = counts
        .iter()
        .sorted_unstable_by_key(|&(_, count)| {
            std::cmp::Reverse(count)
        })
        .take(3);

    let product = top_three
        .map(|(number, _frequency)| number)
        .product::<u32>();

    Ok(product.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!("186276", process(input)?);
        Ok(())
    }
}
