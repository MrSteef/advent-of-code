#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut distance = 0;
    let mut current = 'r';
    for char in input.chars() {
        distance += get_step_distance(&current, &char);
        current = char;
    }
    Ok(distance.to_string())
}

pub fn get_step_distance(from: &char, to: &char) -> usize {
    match (from, to) {
        ('r', 'r') => 6,
        ('r', 'o') => 1,
        ('r', 'y') => 2,
        ('r', 'g') => 3,
        ('r', 'b') => 4,
        ('r', 'v') => 5,

        ('o', 'r') => 5,
        ('o', 'o') => 6,
        ('o', 'y') => 1,
        ('o', 'g') => 2,
        ('o', 'b') => 3,
        ('o', 'v') => 4,

        ('y', 'r') => 4,
        ('y', 'o') => 5,
        ('y', 'y') => 6,
        ('y', 'g') => 1,
        ('y', 'b') => 2,
        ('y', 'v') => 3,

        ('g', 'r') => 3,
        ('g', 'o') => 4,
        ('g', 'y') => 5,
        ('g', 'g') => 6,
        ('g', 'b') => 1,
        ('g', 'v') => 2,

        ('b', 'r') => 2,
        ('b', 'o') => 3,
        ('b', 'y') => 4,
        ('b', 'g') => 5,
        ('b', 'b') => 6,
        ('b', 'v') => 1,

        ('v', 'r') => 1,
        ('v', 'o') => 2,
        ('v', 'y') => 3,
        ('v', 'g') => 4,
        ('v', 'b') => 5,
        ('v', 'v') => 6,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "roygbv";
        assert_eq!("11", process(input)?);

        let input = "vbgyor";
        assert_eq!("30", process(input)?);

        let input = "vvvvvv";
        assert_eq!("35", process(input)?);
        Ok(())
    }
}
