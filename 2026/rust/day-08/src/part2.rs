use crate::part1::parse_input;

pub fn reduce_index(
    index: usize,
    input_length: usize,
) -> usize {
    let adjusted_index = index - input_length;
    let cycle = (8 * adjusted_index).isqrt().div_ceil(2);
    let nth_in_cycle =
        adjusted_index - (cycle * (cycle - 1)) / 2;
    let cycle_substring_start = cycle;
    let cycle_substring_length = cycle;
    let cycle_substring_end =
        cycle_substring_start + cycle_substring_length - 1;
    cycle_substring_end - (nth_in_cycle - 1)
}

fn resolve_index(
    mut index: usize,
    seed_len: usize,
) -> usize {
    while index > seed_len {
        index = reduce_index(index, seed_len);
    }
    index
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let (seed, password_start, password_length) =
        parse_input(input);
    let shift = 100000000000000;
    let password_start = password_start + shift;
    let password_end = password_start + password_length;
    let password = (password_start..password_end)
        .map(|index| {
            seed.chars()
                .nth(resolve_index(index, seed.len()) - 1)
                .expect("should always be a valid index")
        })
        .collect();
    Ok(password)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!("edebcaac", process(input)?);
        Ok(())
    }
}
