use std::collections::BTreeSet;
use std::ops::{Add, Div, Neg, Sub};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Point2D<T> {
    pub x: T,
    pub y: T,
}

impl<T> Point2D<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T> Sub for Point2D<T>
where
    T: Sub<Output = T>,
{
    type Output = Vector2D<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        let dx = self.x - rhs.x;
        let dy = self.y - rhs.y;
        Vector2D::<T>::new(dx, dy)
    }
}

impl<T> Add<Vector2D<T>> for Point2D<T>
where
    T: Add<Output = T>,
{
    type Output = Point2D<T>;

    fn add(self, rhs: Vector2D<T>) -> Self::Output {
        Point2D::new(self.x + rhs.dx, self.y + rhs.dy)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Vector2D<T> {
    pub dx: T,
    pub dy: T,
}

impl<T> Div<T> for Vector2D<T>
where
    T: Div<Output = T> + Copy,
{
    type Output = Self;

    fn div(self, rhs: T) -> Self::Output {
        Self::new(self.dx / rhs, self.dy / rhs)
    }
}

impl<T> Neg for Vector2D<T>
where
    T: Neg<Output = T> + Copy,
{
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self::new(-self.dx, -self.dy)
    }
}

impl<T> Vector2D<T> {
    pub fn new(dx: T, dy: T) -> Self {
        Self { dx, dy }
    }

    fn rotate_90(self) -> Self
    where
        T: Neg<Output = T>,
    {
        Self {
            dx: -self.dy,
            dy: self.dx,
        }
    }
}

#[tracing::instrument]
pub fn process(input: &str) -> miette::Result<String> {
    let mut trees: BTreeSet<Point2D<isize>> = BTreeSet::new();
    let mut max_x: isize = 0;
    let mut max_y: isize = 0;

    for (y, line) in input.lines().enumerate() {
        for (x, char) in line.bytes().enumerate() {
            if char == b'#' {
                let x = x as isize;
                let y = y as isize;
                trees.insert(Point2D::new(x, y));
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }

    let mut count = 0;

    for &a in trees.iter() {
        // we can skip the right column and bottom row
        // they will never be able to find a point b to the bottom-right
        if a.x == max_x || a.y == max_y {
            continue;
        }

        for &b in
            // take all the secondary points b to the bottom-right of it
            // this makes sure we count every square exactly once
            trees
                .iter()
                .filter(|b| b.x > a.x && b.y >= a.y)
        {
            // get the vector from a to b
            // since we filtered b to be points to the bottom right of a
            // this vector will always point to the bottom right
            // (or it points right, for a grid-aligned square)
            let delta = b - a;

            // rotate the vector 90 degrees (clockwise)
            // this gives us a vector pointing to the bottom left
            // (or it points to the bottom, for a grid-aligned square)
            let rotated = delta.rotate_90();

            // a-c and b-d are perpendicular to a-b, with the same length
            // meaning that a,b,c,d forms a square by definition
            let c = a + rotated;
            let d = b + rotated;

            // skip unnecessary searches in the BTreeSets
            // if c or d is already outside the search space
            //
            // these two checks alone are enough
            // all other out-of-bounds follow from the invariants
            if d.y > max_y || c.x < 0 {
                continue;
            }

            // a,b,c,d will always be relatively positioned like
            //
            // not grid-aligned    | grid-aligned
            // b bottom-right of a | b right of a
            // --------------------+-------------
            // .a..                | a..b
            // ...b                | ....
            // c...                | ....
            // ..d.                | c..d
            //
            // you might notice that d is also to the bottom right of a
            // the inner loop would indeed also check that case
            // that iteration would check these locations for c and d
            //
            // ....a..
            // .c....#
            // ...#...
            // .....b.
            // ..d....

            if trees.contains(&c) && trees.contains(&d) {
                count += 1;
            }
        }
    }

    Ok(count.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    use rstest::rstest;

    #[rstest]
    #[case(
        "#...#
.....
.....
.....
#...#",
        "1"
    )]
    #[case(
        ".#...
....#
.....
#....
...#.",
        "1"
    )]
    #[case(
        "..#..
.....
#...#
.....
..#..",
        "1"
    )]
    #[case(
        "....#..
.......
#......
.......
......#
.......
..#....",
        "1"
    )]
    #[case(
        "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        "6"
    )]
    #[case(
        "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        "6"
    )]
    #[case(
        "#.###
.##.#
##.##
.#.#.
.##.#",
        "5"
    )]
    #[case(
        "#######
#######
#######
#######
#######
#######
#######",
        "196"
    )]
    fn test_process(
        #[case] input: &str,
        #[case] expected: &str,
    ) -> miette::Result<()> {
        assert_eq!(expected, process(input)?);
        Ok(())
    }
}
