use nom::{
    IResult, Parser,
    branch::alt,
    character::complete::{
        char, digit1, line_ending, space0, space1,
    },
    combinator::{map_res, value},
    multi::{many1, separated_list1},
    sequence::{delimited, preceded},
};

use crate::part1::Machine;

/// Parse indicator light diagram: `[.##.]` -> `Vec<bool>`
pub fn indicator_lights(
    input: &str,
) -> IResult<&str, Vec<bool>> {
    delimited(
        char('['),
        many1(alt((
            value(true, char('#')),
            value(false, char('.')),
        ))),
        char(']'),
    )
    .parse(input)
}

/// Parse a single button wiring schematic: `(0,2,3)` -> `Vec<usize>`
pub fn button_wiring(
    input: &str,
) -> IResult<&str, Vec<usize>> {
    delimited(
        char('('),
        separated_list1(
            char(','),
            map_res(digit1, str::parse::<usize>),
        ),
        char(')'),
    )
    .parse(input)
}

/// Parse joltage requirements: `{3,5,4,7}` -> `Vec<u32>`
pub fn joltage_requirements(
    input: &str,
) -> IResult<&str, Vec<i32>> {
    delimited(
        char('{'),
        separated_list1(
            char(','),
            map_res(digit1, str::parse::<i32>),
        ),
        char('}'),
    )
    .parse(input)
}

/// Parse a full machine line, e.g.
/// `[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}`
pub fn machine_line(input: &str) -> IResult<&str, Machine> {
    let (input, _) = space0(input)?;
    let (input, indicators) = indicator_lights(input)?;
    let (input, _) = space1(input)?;

    // one or more button schematics
    let (input, buttons) =
        many1(preceded(space0, button_wiring))
            .parse(input)?;

    let (input, _) = space1(input)?;
    let (input, jolts) = joltage_requirements(input)?;
    let (input, _) = space0(input)?;

    Ok((
        input,
        Machine {
            indicators,
            buttons,
            jolts,
        },
    ))
}

/// Parse the whole manual: multiple lines, one machine per line
pub fn manual(input: &str) -> IResult<&str, Vec<Machine>> {
    separated_list1(line_ending, machine_line).parse(input)
}

#[cfg(test)]
mod tests {
    use miette::IntoDiagnostic;

    use super::*;

    #[test]
    fn test_indicator_lights_parser() -> miette::Result<()>
    {
        let input = "[..####..#.#..]";
        let (rest, vec) =
            indicator_lights(input).into_diagnostic()?;
        assert!(rest.is_empty());
        assert_eq!(
            vec,
            vec![
                false, false, true, true, true, true,
                false, false, true, false, true, false,
                false
            ]
        );
        Ok(())
    }

    #[test]
    fn test_machine_line_parser_first_example()
    -> miette::Result<()> {
        let input = "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}";
        let (rest, machine) =
            machine_line(input).into_diagnostic()?;
        assert!(rest.is_empty());

        assert_eq!(
            machine.indicators,
            vec![false, true, true, false]
        );

        assert_eq!(
            machine.buttons,
            vec![
                vec![3],
                vec![1, 3],
                vec![2],
                vec![2, 3],
                vec![0, 2],
                vec![0, 1],
            ]
        );

        assert_eq!(machine.jolts, vec![3, 5, 4, 7]);

        Ok(())
    }

    #[test]
    fn test_manual_parser_multiple_lines()
    -> miette::Result<()> {
        let input = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}
";

        let (rest, machines) =
            manual(input).into_diagnostic()?;
        // allow trailing newline
        assert!(rest.trim().is_empty());
        assert_eq!(machines.len(), 3);

        // spot-check a few values
        assert_eq!(
            machines[0].indicators,
            vec![false, true, true, false]
        );
        assert_eq!(machines[0].jolts, vec![3, 5, 4, 7]);

        assert_eq!(
            machines[1].indicators,
            vec![false, false, false, true, false]
        );
        assert_eq!(
            machines[1].buttons[0],
            vec![0, 2, 3, 4]
        );

        assert_eq!(
            machines[2].buttons.last().unwrap(),
            &vec![1, 2]
        );
        assert_eq!(
            machines[2].jolts,
            vec![10, 11, 11, 5, 10, 5]
        );

        Ok(())
    }
}
