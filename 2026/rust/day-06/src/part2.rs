use miette::{Result, miette};

use crate::part1::{Grid, Position, solve_grid};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Orientation {
    rotations_cw: u8,
    flipped_h: bool,
}

impl Orientation {
    const ALL: [Self; 8] = [
        Self {
            rotations_cw: 0,
            flipped_h: false,
        },
        Self {
            rotations_cw: 0,
            flipped_h: true,
        },
        Self {
            rotations_cw: 1,
            flipped_h: false,
        },
        Self {
            rotations_cw: 1,
            flipped_h: true,
        },
        Self {
            rotations_cw: 2,
            flipped_h: false,
        },
        Self {
            rotations_cw: 2,
            flipped_h: true,
        },
        Self {
            rotations_cw: 3,
            flipped_h: false,
        },
        Self {
            rotations_cw: 3,
            flipped_h: true,
        },
    ];

    fn apply(
        self,
        mut pos: Position,
        side_length: usize,
    ) -> Position {
        for _ in 0..self.rotations_cw {
            pos = pos.rotate_cw(side_length);
        }
        if self.flipped_h {
            pos = pos.flip_horizontal(side_length);
        }
        pos
    }
}

fn relative_offset(
    from: Position,
    to: Position,
) -> (isize, isize) {
    (
        to.x as isize - from.x as isize,
        to.y as isize - from.y as isize,
    )
}

fn matches_anchors(
    grid: &Grid,
    orientation: Orientation,
    anchors: &[(usize, (isize, isize))],
) -> Result<bool> {
    let Some((_, first_target)) = anchors.first() else {
        return Ok(false);
    };

    let first_pos =
        find_oriented_id(grid, orientation, anchors[0].0)?;

    for &(id, target) in &anchors[1..] {
        let pos = find_oriented_id(grid, orientation, id)?;
        let expected = (
            target.0 - first_target.0,
            target.1 - first_target.1,
        );
        if relative_offset(first_pos, pos) != expected {
            return Ok(false);
        }
    }

    Ok(true)
}

fn find_oriented_id(
    grid: &Grid,
    orientation: Orientation,
    id: usize,
) -> Result<Position> {
    let raw_pos = grid.find_id(id).ok_or_else(|| {
        miette!("id {id} not found in grid")
    })?;
    Ok(orientation.apply(raw_pos, grid.side_length))
}

fn find_orientation(
    grid: &Grid,
    anchors: &[(usize, (isize, isize))],
) -> Result<Orientation> {
    for orientation in Orientation::ALL {
        if matches_anchors(grid, orientation, anchors)? {
            return Ok(orientation);
        }
    }

    Err(miette!(
        "no grid orientation matched the target anchors"
    ))
}

fn locate_id_with_anchors(
    grid: &Grid,
    anchors: &[(usize, (isize, isize))],
    target_id: usize,
) -> Result<(isize, isize)> {
    let (anchor_id, anchor_target) =
        anchors.first().ok_or_else(|| {
            miette!("at least one anchor is required")
        })?;

    let orientation = find_orientation(grid, anchors)?;
    let anchor_oriented =
        find_oriented_id(grid, orientation, *anchor_id)?;
    let target_oriented =
        find_oriented_id(grid, orientation, target_id)?;

    let shift_x =
        anchor_target.0 - anchor_oriented.x as isize;
    let shift_y =
        anchor_target.1 - anchor_oriented.y as isize;

    Ok((
        target_oriented.x as isize + shift_x,
        target_oriented.y as isize + shift_y,
    ))
}

#[tracing::instrument]
pub fn process(input: &str) -> Result<String> {
    let grid = solve_grid(input)?;
    let anchors =
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];

    let (x, y) =
        locate_id_with_anchors(&grid, &anchors, 2026)?;
    Ok(format!("{x},{y}"))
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
        let grid = solve_grid(input)?;
        let anchors =
            [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];

        let (x, y) =
            locate_id_with_anchors(&grid, &anchors, 7)?;
        assert_eq!("12,22", format!("{x},{y}"));
        Ok(())
    }
}
