use std::collections::HashMap;

use day_03::part2::{Point2D, Vector2D};
use miette::Result;

use crate::part1::{Identifier, Instruction, parse_input};

#[derive(Debug, Clone, Copy)]
pub enum State2<'a> {
    Resolved(Point2D<isize>),
    Unresolved(Instruction2<'a>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Instruction2<'a> {
    IsAt {
        unknown: Identifier<'a>,
        position: Point2D<isize>,
    },
    IsFrom {
        unknown: Identifier<'a>,
        known: Identifier<'a>,
        delta: Vector2D<isize>,
    },
    IsBetween {
        unknown: Identifier<'a>,
        known_a: Identifier<'a>,
        known_b: Identifier<'a>,
    },
    CompletesBetween {
        unknown: Identifier<'a>,
        midpoint: Identifier<'a>,
        known: Identifier<'a>,
    },
}

impl<'a> From<(Identifier<'a>, Instruction<'a>)>
    for Instruction2<'a>
{
    fn from(
        value: (Identifier<'a>, Instruction<'a>),
    ) -> Self {
        let (unknown, instruction) = value;
        match instruction {
            Instruction::IsAt(position) => {
                Instruction2::IsAt { unknown, position }
            }
            Instruction::IsFrom(known, delta) => {
                Instruction2::IsFrom {
                    unknown,
                    known,
                    delta,
                }
            }
            Instruction::IsBetween(known_a, known_b) => {
                Instruction2::IsBetween {
                    unknown,
                    known_a,
                    known_b,
                }
            }
        }
    }
}

impl<'a> Instruction2<'a> {
    /// Returns two identifiers that must lie at the exact same point
    /// according to `self` and `other`, if such an equivalence is implied.
    pub fn same_point_with(
        &self,
        other: &Self,
    ) -> Option<(Identifier<'a>, Identifier<'a>)> {
        use Instruction2::*;

        match (*self, *other) {
            (
                IsBetween {
                    unknown: u1,
                    known_a: a1,
                    known_b: b1,
                },
                IsBetween {
                    unknown: u2,
                    known_a: a2,
                    known_b: b2,
                },
            ) if u1 != u2
                && ((a1 == a2 && b1 == b2)
                    || (a1 == b2 && b1 == a2)) =>
            {
                Some((u1, u2))
            }

            (
                IsBetween {
                    unknown: m1,
                    known_a: a1,
                    known_b: b1,
                },
                IsBetween {
                    unknown: m2,
                    known_a: a2,
                    known_b: b2,
                },
            ) if m1 == m2 => {
                if a1 == a2 && b1 != b2 {
                    Some((b1, b2))
                } else if a1 == b2 && b1 != a2 {
                    Some((b1, a2))
                } else if b1 == a2 && a1 != b2 {
                    Some((a1, b2))
                } else if b1 == b2 && a1 != a2 {
                    Some((a1, a2))
                } else {
                    None
                }
            }

            (
                IsFrom {
                    unknown: u1,
                    known: k1,
                    delta: d1,
                },
                IsFrom {
                    unknown: u2,
                    known: k2,
                    delta: d2,
                },
            ) if k1 == k2 && d1 == d2 && u1 != u2 => {
                Some((u1, u2))
            }

            (
                IsFrom {
                    unknown: u1,
                    known: k1,
                    delta: d1,
                },
                IsFrom {
                    unknown: u2,
                    known: k2,
                    delta: d2,
                },
            ) if u1 == u2 && d1 == d2 && k1 != k2 => {
                Some((k1, k2))
            }

            (
                IsFrom {
                    unknown: u1,
                    known: k1,
                    delta: d1,
                },
                IsFrom {
                    unknown: u2,
                    known: k2,
                    delta: d2,
                },
            ) if k1 == u2 && d1 == -d2 && k2 != u1 => {
                Some((u1, k2))
            }

            (
                IsFrom {
                    unknown: u1,
                    known: k1,
                    delta: d1,
                },
                IsFrom {
                    unknown: u2,
                    known: k2,
                    delta: d2,
                },
            ) if k2 == u1 && d1 == -d2 && k1 != u2 => {
                Some((k1, u2))
            }

            _ => None,
        }
    }

    pub fn contains(
        &self,
        identifier: Identifier<'_>,
    ) -> bool {
        match *self {
            Instruction2::IsAt {
                unknown,
                position: _,
            } => unknown == identifier,
            Instruction2::IsFrom {
                unknown,
                known,
                delta: _,
            } => {
                unknown == identifier || known == identifier
            }
            Instruction2::IsBetween {
                unknown,
                known_a,
                known_b,
            } => {
                unknown == identifier
                    || known_a == identifier
                    || known_b == identifier
            }
            Instruction2::CompletesBetween {
                unknown,
                midpoint,
                known,
            } => {
                unknown == identifier
                    || midpoint == identifier
                    || known == identifier
            }
        }
    }

    pub fn rearrange(
        &self,
        for_ident: Identifier<'a>,
    ) -> Instruction2<'a> {
        use Instruction2::*;

        match *self {
            IsAt { unknown, .. }
            | IsFrom { unknown, .. }
            | IsBetween { unknown, .. }
            | CompletesBetween { unknown, .. }
                if unknown == for_ident =>
            {
                *self
            }

            IsFrom {
                unknown,
                known,
                delta,
            } if known == for_ident => IsFrom {
                unknown: for_ident,
                known: unknown,
                delta: -delta,
            },

            IsBetween {
                unknown,
                known_a,
                known_b,
            } if known_a == for_ident => CompletesBetween {
                unknown: for_ident,
                midpoint: unknown,
                known: known_b,
            },
            IsBetween {
                unknown,
                known_a,
                known_b,
            } if known_b == for_ident => CompletesBetween {
                unknown: for_ident,
                midpoint: unknown,
                known: known_a,
            },

            CompletesBetween {
                unknown,
                midpoint,
                known,
            } if midpoint == for_ident => IsBetween {
                unknown: for_ident,
                known_a: unknown,
                known_b: known,
            },
            CompletesBetween {
                unknown,
                midpoint,
                known,
            } if known == for_ident => CompletesBetween {
                unknown: for_ident,
                midpoint,
                known: unknown,
            },

            _ => todo!(
                "handle the case where a non-contained identifier is requested"
            ),
        }
    }

    pub fn resolve(
        &self,
        resolved: &HashMap<Identifier<'a>, Point2D<isize>>,
    ) -> std::result::Result<
        Point2D<isize>,
        Vec<Identifier<'a>>,
    > {
        match *self {
            Instruction2::IsAt { position, .. } => {
                Ok(position)
            }
            Instruction2::IsFrom {
                known, delta, ..
            } => match resolved.get(known) {
                Some(point) => Ok(*point + delta),
                None => Err(vec![known]),
            },
            Instruction2::IsBetween {
                known_a,
                known_b,
                ..
            } => {
                let point_a = resolved.get(known_a);
                let point_b = resolved.get(known_b);
                match (point_a, point_b) {
                    (Some(&a), Some(&b)) => {
                        Ok(a + (b - a) / 2)
                    }
                    _ => {
                        let mut missing = Vec::new();
                        if point_a.is_none() {
                            missing.push(known_a);
                        }
                        if point_b.is_none() {
                            missing.push(known_b);
                        }
                        Err(missing)
                    }
                }
            }
            Instruction2::CompletesBetween {
                midpoint,
                known,
                ..
            } => {
                let point_a = resolved.get(midpoint);
                let point_b = resolved.get(known);
                match (point_a, point_b) {
                    (Some(&m), Some(&k)) => Ok(m + (m - k)),
                    _ => {
                        let mut missing = Vec::new();
                        if point_a.is_none() {
                            missing.push(midpoint);
                        }
                        if point_b.is_none() {
                            missing.push(known);
                        }
                        Err(missing)
                    }
                }
            }
        }
    }

    pub fn dependencies(&self) -> Vec<Identifier<'a>> {
        match *self {
            Instruction2::IsAt { .. } => vec![],
            Instruction2::IsFrom { known, .. } => {
                vec![known]
            }
            Instruction2::IsBetween {
                known_a,
                known_b,
                ..
            } => vec![known_a, known_b],
            Instruction2::CompletesBetween {
                midpoint,
                known,
                ..
            } => vec![midpoint, known],
        }
    }

    pub fn identifiers(&self) -> Vec<Identifier<'a>> {
        match *self {
            Instruction2::IsAt { unknown, .. } => {
                vec![unknown]
            }
            Instruction2::IsFrom {
                unknown, known, ..
            } => vec![unknown, known],
            Instruction2::IsBetween {
                unknown,
                known_a,
                known_b,
            } => vec![unknown, known_a, known_b],
            Instruction2::CompletesBetween {
                unknown,
                midpoint,
                known,
            } => vec![unknown, midpoint, known],
        }
    }
}

fn apply_paired_equivalences<'a>(
    instructions: &'a [Instruction2<'a>],
    resolved: &mut HashMap<Identifier<'a>, Point2D<isize>>,
    pass: usize,
) -> bool {
    let mut progressed = false;

    for i in 0..instructions.len() {
        for j in (i + 1)..instructions.len() {
            let Some((id_a, id_b)) = instructions[i]
                .same_point_with(&instructions[j])
            else {
                continue;
            };

            match (
                resolved.get(id_a).copied(),
                resolved.get(id_b).copied(),
            ) {
                (Some(pos), None) => {
                    eprintln!(
                        "pass {pass}: paired {id_a:?} == {id_b:?} -> {id_b:?} = {pos:?}"
                    );
                    resolved.insert(id_b, pos);
                    progressed = true;
                }
                (None, Some(pos)) => {
                    eprintln!(
                        "pass {pass}: paired {id_a:?} == {id_b:?} -> {id_a:?} = {pos:?}"
                    );
                    resolved.insert(id_a, pos);
                    progressed = true;
                }
                _ => {}
            }
        }
    }

    progressed
}

fn resolve<'a>(
    instructions: &'a [Instruction2<'a>],
    resolved: &mut HashMap<Identifier<'a>, Point2D<isize>>,
    target: Identifier<'a>,
) -> Result<Point2D<isize>> {
    let mut pass = 0usize;
    eprintln!(
        "start resolve: target={target:?}, instructions={}, initial_resolved={}",
        instructions.len(),
        resolved.len()
    );

    loop {
        pass += 1;

        if let Some(&result) = resolved.get(target) {
            eprintln!(
                "pass {pass}: resolved target {target:?} = {result:?}"
            );
            return Ok(result);
        }

        let ready: Vec<_> = instructions
            .iter()
            .filter_map(|instruction| {
                let mut unknowns = instruction
                    .identifiers()
                    .into_iter()
                    .filter(|identifier| {
                        !resolved.contains_key(identifier)
                    });

                match (unknowns.next(), unknowns.next()) {
                    (Some(unknown), None) => {
                        Some((*instruction, unknown))
                    }
                    _ => None,
                }
            })
            .collect();

        eprintln!(
            "pass {pass}: ready={}, resolved={}",
            ready.len(),
            resolved.len()
        );

        if ready.is_empty() {
            if apply_paired_equivalences(
                instructions,
                resolved,
                pass,
            ) {
                continue;
            }

            eprintln!(
                "pass {pass}: no ready instructions left for {target:?}"
            );

            eprintln!(
                "--- resolved ({}) ---",
                resolved.len()
            );
            for (ident, point) in resolved.iter() {
                eprintln!("  {ident:?} => {point:?}");
            }

            eprintln!(
                "--- instructions with >= 1 unknown ---"
            );
            for instruction in instructions {
                let unknowns: Vec<_> = instruction
                    .identifiers()
                    .into_iter()
                    .filter(|ident| {
                        !resolved.contains_key(ident)
                    })
                    .collect();
                if !unknowns.is_empty() {
                    eprintln!(
                        "  {instruction:?} | unknowns: {unknowns:?}"
                    );
                }
            }

            miette::bail!(
                "could not resolve target identifier {:?}",
                target
            );
        }

        for (instruction, unknown) in ready {
            if resolved.contains_key(unknown) {
                continue;
            }

            let result = instruction
                .rearrange(unknown)
                .resolve(resolved)
                .expect(
                    "instruction has exactly one unknown",
                );

            eprintln!(
                "pass {pass}: {unknown:?} -> {result:?}"
            );
            resolved.insert(unknown, result);
        }
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let mut instructions: Vec<Instruction2> =
        parse_input(input)?
            .iter()
            .map(|&a| Instruction2::from(a))
            .collect();
    let mut resolved: HashMap<Identifier, Point2D<isize>> =
        instructions
            .iter()
            .filter_map(|instruction| match *instruction {
                Instruction2::IsAt {
                    unknown,
                    position,
                } => Some((unknown, position)),
                _ => None,
            })
            .collect();
    instructions.retain(|instruction| {
        !matches!(*instruction, Instruction2::IsAt { .. })
    });

    let result =
        resolve(&instructions, &mut resolved, "X")?;

    Ok(format!("{},{}", result.x, result.y))
}
