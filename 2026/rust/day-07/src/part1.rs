use std::collections::{HashMap, VecDeque};

use day_03::part2::{Point2D, Vector2D};
use miette::{Result, miette};
#[allow(unused_imports)]
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_until},
    character::complete::{
        char, digit1, line_ending, not_line_ending, one_of,
        space1,
    },
    combinator::{
        all_consuming, map_parser, map_res, opt, recognize,
        rest,
    },
    multi::separated_list1,
    sequence::{
        delimited, preceded, separated_pair, terminated,
    },
};

#[derive(Debug, Clone, Copy)]
pub enum State<'a> {
    Resolved(Point2D<isize>),
    Unresolved(Instruction<'a>),
}

#[derive(Debug, Clone, Copy)]
pub enum Instruction<'a> {
    IsAt(Point2D<isize>),
    IsFrom(Identifier<'a>, Vector2D<isize>),
    IsBetween(Identifier<'a>, Identifier<'a>),
}

type Identifier<'a> = &'a str;

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let parsed = parse_input(input)?;
    let states = resolve(parsed, "SHOVEL")?;

    match states.get("SHOVEL") {
        Some(State::Resolved(shovel)) => {
            Ok(format!("{},{}", shovel.x, shovel.y))
        }
        Some(State::Unresolved(_)) => {
            Err(miette!("the shovel was never resolved"))
        }
        None => Err(miette!("the shovel went missing")),
    }
}

pub fn resolve<'a>(
    parsed: Vec<(Identifier<'a>, Instruction<'a>)>,
    target: Identifier<'a>,
) -> Result<HashMap<Identifier<'a>, State<'a>>> {
    let mut states: HashMap<Identifier<'a>, State<'a>> =
        parsed
            .into_iter()
            .map(|(ident, instruction)| {
                let state = match instruction {
                    Instruction::IsAt(point) => {
                        State::Resolved(point)
                    }
                    unresolved => {
                        State::Unresolved(unresolved)
                    }
                };
                (ident, state)
            })
            .collect();

    let mut queue = VecDeque::from([target]);

    while let Some(identifier) = queue.pop_front() {
        step_resolution(
            identifier,
            &mut states,
            &mut queue,
        )?;
    }

    Ok(states)
}

fn step_resolution<'a>(
    identifier: Identifier<'a>,
    states: &mut HashMap<Identifier<'a>, State<'a>>,
    queue: &mut VecDeque<Identifier<'a>>,
) -> Result<()> {
    let instruction = match states.get(identifier) {
        Some(State::Resolved(_)) => return Ok(()),
        Some(State::Unresolved(instr)) => *instr,
        None => {
            return Err(miette!("the target was not found"));
        }
    };

    match instruction {
        Instruction::IsAt(point) => {
            states
                .insert(identifier, State::Resolved(point));
        }
        Instruction::IsFrom(other_ident, vector) => {
            if let Some(other_point) =
                resolved_point(states, other_ident)?
            {
                states.insert(
                    identifier,
                    State::Resolved(other_point + vector),
                );
            } else {
                queue.push_front(identifier);
                queue.push_front(other_ident);
            }
        }
        Instruction::IsBetween(ident_a, ident_b) => {
            match (
                resolved_point(states, ident_a)?,
                resolved_point(states, ident_b)?,
            ) {
                (Some(point_a), Some(point_b)) => {
                    let midpoint =
                        point_a + (point_b - point_a) / 2;
                    states.insert(
                        identifier,
                        State::Resolved(midpoint),
                    );
                }
                (point_a, point_b) => {
                    queue.push_front(identifier);
                    if point_b.is_none() {
                        queue.push_front(ident_b);
                    }
                    if point_a.is_none() {
                        queue.push_front(ident_a);
                    }
                }
            }
        }
    }

    Ok(())
}

fn resolved_point<'a>(
    states: &HashMap<Identifier<'a>, State<'a>>,
    identifier: Identifier<'a>,
) -> Result<Option<Point2D<isize>>> {
    match states.get(identifier) {
        Some(State::Resolved(point)) => Ok(Some(*point)),
        Some(State::Unresolved(_)) => Ok(None),
        None => Err(miette!("an item went missing")),
    }
}

pub fn parse_input(
    input: &str,
) -> Result<Vec<(Identifier<'_>, Instruction<'_>)>> {
    all_consuming(terminated(
        separated_list1(line_ending, parse_line),
        opt(line_ending),
    ))
    .parse(input)
    .map(|(_, instructions)| instructions)
    .map_err(|e| miette!("failed to parse input: {e}"))
}

pub fn parse_line(
    input: &str,
) -> IResult<&str, (Identifier<'_>, Instruction<'_>)> {
    map_parser(
        not_line_ending,
        all_consuming(alt((
            parse_is_at,
            parse_is_from,
            parse_is_between,
        ))),
    )
    .parse(input)
}

pub fn parse_is_at(
    input: &str,
) -> IResult<&str, (Identifier<'_>, Instruction<'_>)> {
    (
        take_until(" is at "),
        tag(" is at "),
        parse_point,
    )
        .parse(input)
        .map(|(remaining, (ident, _, point))| {
            (
                remaining,
                (ident, Instruction::IsAt(point)),
            )
        })
}

pub fn parse_is_from(
    input: &str,
) -> IResult<&str, (Identifier<'_>, Instruction<'_>)> {
    (
        take_until(" is "),
        tag(" is "),
        parse_vector,
        tag(" from "),
        rest,
    )
        .parse(input)
        .map(
            |(
                remaining,
                (ident, _, vector, _, other_ident),
            )| {
                (
                    remaining,
                    (
                        ident,
                        Instruction::IsFrom(
                            other_ident,
                            vector,
                        ),
                    ),
                )
            },
        )
}

pub fn parse_is_between(
    input: &str,
) -> IResult<&str, (Identifier<'_>, Instruction<'_>)> {
    (
        take_until(" is between "),
        tag(" is between "),
        take_until(" and "),
        tag(" and "),
        rest,
    )
        .parse(input)
        .map(
            |(
                remaining,
                (ident, _, ident_a, _, ident_b),
            )| {
                (
                    remaining,
                    (
                        ident,
                        Instruction::IsBetween(
                            ident_a, ident_b,
                        ),
                    ),
                )
            },
        )
}

pub fn parse_point(
    input: &str,
) -> IResult<&str, Point2D<isize>> {
    separated_pair(isize_num, tag(","), isize_num)
        .map(|(x, y)| Point2D::new(x, y))
        .parse(input)
}

pub fn parse_vector(
    input: &str,
) -> IResult<&str, Vector2D<isize>> {
    separated_pair(isize_num, tag(","), isize_num)
        .map(|(dx, dy)| Vector2D::new(dx, dy))
        .parse(input)
}

fn isize_num(input: &str) -> IResult<&str, isize> {
    map_res(
        recognize((opt(one_of("+-")), digit1)),
        str::parse::<isize>,
    )
    .parse(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        assert_eq!("10185,13797", process(input)?);
        Ok(())
    }
}
