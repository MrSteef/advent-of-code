use std::collections::{BTreeMap, HashSet};

use miette::{IntoDiagnostic, Result, miette};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

impl Position {
    pub fn is_within(self, side_length: usize) -> bool {
        self.x < side_length && self.y < side_length
    }

    pub fn step_in(
        self,
        dir: Direction,
        side_length: usize,
    ) -> Option<Self> {
        let (dx, dy) = dir.delta();
        let next = Self {
            x: self.x.checked_add_signed(dx)?,
            y: self.y.checked_add_signed(dy)?,
        };
        next.is_within(side_length).then_some(next)
    }

    pub fn rotate_cw(self, side_length: usize) -> Self {
        Self {
            x: side_length - 1 - self.y,
            y: self.x,
        }
    }

    pub fn flip_horizontal(
        self,
        side_length: usize,
    ) -> Self {
        Self {
            x: side_length - 1 - self.x,
            y: self.y,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const ALL: [Self; 4] =
        [Self::Up, Self::Down, Self::Left, Self::Right];

    pub fn delta(self) -> (isize, isize) {
        match self {
            Self::Up => (0, -1),
            Self::Down => (0, 1),
            Self::Left => (-1, 0),
            Self::Right => (1, 0),
        }
    }
}

#[derive(Clone)]
pub struct Grid {
    pub side_length: usize,
    pub slots: Vec<Vec<Option<usize>>>,
}

impl std::fmt::Debug for Grid {
    fn fmt(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        writeln!(f)?;

        for y in 0..self.side_length {
            if y > 0 {
                self.fmt_vertical_connectors(f)?;
            }
            self.fmt_row(f, y)?;
        }

        Ok(())
    }
}

impl Grid {
    pub fn new_square(side_length: usize) -> Self {
        let slots =
            vec![vec![None; side_length]; side_length];
        Self { side_length, slots }
    }

    pub fn iter_positions(
        &self,
    ) -> impl Iterator<Item = Position> + use<> {
        let side_length = self.side_length;
        (0..side_length).flat_map(move |y| {
            (0..side_length).map(move |x| Position { x, y })
        })
    }

    /// # Panics
    /// Panics if `pos` is out of bounds.
    pub fn get_slot(&self, pos: Position) -> Option<usize> {
        self.slots[pos.y][pos.x]
    }

    /// # Panics
    /// Panics if `pos` is out of bounds.
    pub fn set_slot(
        &mut self,
        pos: Position,
        value: usize,
    ) {
        self.slots[pos.y][pos.x] = Some(value);
    }

    pub fn is_occupied(&self, pos: Position) -> bool {
        self.get_slot(pos).is_some()
    }

    pub fn find_id(
        &self,
        target_id: usize,
    ) -> Option<Position> {
        self.iter_positions().find(|&pos| {
            self.get_slot(pos) == Some(target_id)
        })
    }

    pub fn number_of_neighbours(
        &self,
        pos: Position,
    ) -> usize {
        Direction::ALL
            .iter()
            .filter(|&&dir| {
                pos.step_in(dir, self.side_length).is_some()
            })
            .count()
    }

    pub fn remaining_degrees_of_freedom(
        &self,
        pos: Position,
    ) -> usize {
        Direction::ALL
            .iter()
            .filter_map(|&dir| {
                pos.step_in(dir, self.side_length)
            })
            .filter(|&neighbour_pos| {
                !self.is_occupied(neighbour_pos)
            })
            .count()
    }

    pub fn is_forced(&self, pos: Position) -> bool {
        self.remaining_degrees_of_freedom(pos) <= 2
    }

    pub fn fits_in_slot(
        &self,
        pos: Position,
        neighbour_ids: &[usize],
    ) -> bool {
        if neighbour_ids.len()
            != self.number_of_neighbours(pos)
        {
            return false;
        }

        Direction::ALL.iter().all(|&dir| {
            match pos
                .step_in(dir, self.side_length)
                .and_then(|neighbour_pos| {
                    self.get_slot(neighbour_pos)
                }) {
                Some(placed_id) => {
                    neighbour_ids.contains(&placed_id)
                }
                None => true,
            }
        })
    }

    pub fn populate_first_corner(
        &mut self,
        connections: &[(usize, Vec<usize>)],
        placed: &mut HashSet<usize>,
    ) -> Result<usize> {
        let &(corner_id, _) = connections
            .iter()
            .find(|(_id, neighbours)| neighbours.len() == 2)
            .ok_or_else(|| miette!("no corner found"))?;

        let origin = Position { x: 0, y: 0 };
        self.set_slot(origin, corner_id);
        placed.insert(corner_id);
        Ok(corner_id)
    }

    fn find_next_forced_slot(&self) -> Option<Position> {
        self.iter_positions().find(|&pos| {
            !self.is_occupied(pos) && self.is_forced(pos)
        })
    }

    pub fn populate_next_cell(
        &mut self,
        connections: &[(usize, Vec<usize>)],
        placed: &mut HashSet<usize>,
    ) -> Result<Option<usize>> {
        let Some(pos) = self.find_next_forced_slot() else {
            return Ok(None);
        };

        let &(id, _) = connections
            .iter()
            .find(|(id, neighbours)| {
                !placed.contains(id)
                    && self.fits_in_slot(pos, neighbours)
            })
            .ok_or_else(|| {
                miette!(
                    "no fitting id found for slot ({}, {})",
                    pos.x,
                    pos.y
                )
            })?;

        self.set_slot(pos, id);
        placed.insert(id);
        Ok(Some(id))
    }

    pub fn get_center(&self) -> Option<usize> {
        let mid = self.side_length / 2;
        self.get_slot(Position { x: mid, y: mid })
    }

    fn fmt_vertical_connectors(
        &self,
        f: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        for x in 0..self.side_length {
            if x > 0 {
                write!(f, "  ")?;
            }
            write!(f, "|")?;
        }
        writeln!(f)
    }

    fn fmt_row(
        &self,
        f: &mut std::fmt::Formatter<'_>,
        y: usize,
    ) -> std::fmt::Result {
        for x in 0..self.side_length {
            if x > 0 {
                write!(f, "--")?;
            }
            match self.get_slot(Position { x, y }) {
                Some(id) => write!(f, "{id}")?,
                None => write!(f, ".")?,
            }
        }
        writeln!(f)
    }
}

pub fn solve_grid(input: &str) -> Result<Grid> {
    let parsed = parse_input(input)?;
    let reflected = reflect(parsed);
    let with_ids: Vec<(usize, Vec<usize>)> =
        reflected.into_iter().collect();
    let side_length =
        (with_ids.len() as f64).sqrt() as usize;

    let mut grid = Grid::new_square(side_length);
    let mut placed = HashSet::with_capacity(with_ids.len());

    grid.populate_first_corner(&with_ids, &mut placed)?;
    while grid
        .populate_next_cell(&with_ids, &mut placed)?
        .is_some()
    {}

    Ok(grid)
}

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let grid = solve_grid(input)?;
    let center = grid
        .get_center()
        .ok_or_else(|| miette!("center not populated"))?;
    Ok(center.to_string())
}

pub fn reflect(
    input: BTreeMap<usize, Vec<usize>>,
) -> BTreeMap<usize, Vec<usize>> {
    let mut output = input.clone();

    for (&from, tos) in &input {
        output.entry(from).or_default();
        for &to in tos {
            output.entry(to).or_default().push(from);
        }
    }

    for neighbours in output.values_mut() {
        neighbours.sort_unstable();
        neighbours.dedup();
    }

    output
}

pub fn parse_input(
    input: &str,
) -> Result<BTreeMap<usize, Vec<usize>>> {
    let mut adj: BTreeMap<usize, Vec<usize>> =
        BTreeMap::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (from, to) = line
            .split_once('-')
            .ok_or_else(|| miette!("input line {line} must contain a dash '-'"))?;

        let from: usize = from.parse().into_diagnostic()?;
        let tos: Vec<usize> = to
            .split(',')
            .map(|id| id.parse().into_diagnostic())
            .collect::<Result<Vec<_>>>()?;

        adj.entry(from).or_default().extend(tos);
    }

    Ok(adj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() -> Result<()> {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!("6", process(input)?);
        Ok(())
    }
}
