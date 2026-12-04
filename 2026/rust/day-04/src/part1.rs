use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl TryFrom<u8> for Color {
    type Error = miette::Report;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            b'r' => Ok(Self::Red),
            b'o' => Ok(Self::Orange),
            b'y' => Ok(Self::Yellow),
            b'g' => Ok(Self::Green),
            b'b' => Ok(Self::Blue),
            b'v' => Ok(Self::Violet),
            b'?' => Ok(Self::Unknown),
            _ => Err(miette::miette!(
                "Invalid color: '{value}'"
            )),
        }
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let sum = input
        .lines()
        .map(process_line)
        .sum::<miette::Result<usize>>()?;
    Ok(sum.to_string())
}

#[tracing::instrument]
pub fn process_line(input: &str) -> miette::Result<usize> {
    let parsed: Vec<_> = input
        .bytes()
        .filter_map(|b| Color::try_from(b).ok())
        .collect();
    for instruction_count in 1..input.len() {
        if (0..instruction_count).all(|step| {
            parsed
                .iter()
                .enumerate()
                .filter(|&(_, color)| *color != Color::Unknown)
                .filter(|(index, _)| (index % instruction_count) == step)
                .map(|(_, color)| color)
                .all_equal()
        }) {
            return Ok(instruction_count);
        }
    }

    Ok(input.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[test]
    fn test_process() -> miette::Result<()> {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!("16", process(input)?);
        Ok(())
    }

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_line(
        #[case] input: &str,
        #[case] expected: usize,
    ) -> miette::Result<()> {
        assert_eq!(expected, process_line(input)?);
        Ok(())
    }
}
