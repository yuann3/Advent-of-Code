//! 2D points, directions and grids. `y` grows downward, as in puzzle input.

use std::fmt;
use std::ops::{Add, AddAssign, Index, IndexMut, Mul, Neg, Sub, SubAssign};

/// A position or offset on a 2D grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Point {
    pub x: i64,
    pub y: i64,
}

impl Point {
    pub const ORIGIN: Point = Point::new(0, 0);

    pub const fn new(x: i64, y: i64) -> Self {
        Point { x, y }
    }

    pub fn manhattan(self, other: Point) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    /// The four orthogonal neighbours, clockwise from up.
    pub fn neighbors4(self) -> [Point; 4] {
        Dir::ALL.map(|dir| self + dir)
    }

    /// All eight neighbours, including diagonals.
    pub fn neighbors8(self) -> [Point; 8] {
        let Point { x, y } = self;
        [
            (x - 1, y - 1),
            (x, y - 1),
            (x + 1, y - 1),
            (x - 1, y),
            (x + 1, y),
            (x - 1, y + 1),
            (x, y + 1),
            (x + 1, y + 1),
        ]
        .map(|(x, y)| Point::new(x, y))
    }
}

impl From<(i64, i64)> for Point {
    fn from((x, y): (i64, i64)) -> Self {
        Point::new(x, y)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, rhs: Point) -> Point {
        Point::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, rhs: Point) -> Point {
        Point::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<i64> for Point {
    type Output = Point;
    fn mul(self, rhs: i64) -> Point {
        Point::new(self.x * rhs, self.y * rhs)
    }
}

impl Neg for Point {
    type Output = Point;
    fn neg(self) -> Point {
        Point::new(-self.x, -self.y)
    }
}

impl AddAssign for Point {
    fn add_assign(&mut self, rhs: Point) {
        *self = *self + rhs;
    }
}

impl SubAssign for Point {
    fn sub_assign(&mut self, rhs: Point) {
        *self = *self - rhs;
    }
}

impl Add<Dir> for Point {
    type Output = Point;
    fn add(self, rhs: Dir) -> Point {
        self + rhs.delta()
    }
}

impl AddAssign<Dir> for Point {
    fn add_assign(&mut self, rhs: Dir) {
        *self = *self + rhs;
    }
}

/// One of the four orthogonal directions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    /// All directions, clockwise from up.
    pub const ALL: [Dir; 4] = [Dir::Up, Dir::Right, Dir::Down, Dir::Left];

    /// The one-step offset, with up as `y - 1`.
    pub const fn delta(self) -> Point {
        match self {
            Dir::Up => Point::new(0, -1),
            Dir::Right => Point::new(1, 0),
            Dir::Down => Point::new(0, 1),
            Dir::Left => Point::new(-1, 0),
        }
    }

    pub const fn turn_right(self) -> Dir {
        match self {
            Dir::Up => Dir::Right,
            Dir::Right => Dir::Down,
            Dir::Down => Dir::Left,
            Dir::Left => Dir::Up,
        }
    }

    pub const fn turn_left(self) -> Dir {
        self.turn_right().turn_right().turn_right()
    }

    pub const fn opposite(self) -> Dir {
        self.turn_right().turn_right()
    }

    /// Reads `^ > v <`, `U R D L` or `N E S W`.
    pub fn from_char(c: char) -> Option<Dir> {
        match c {
            '^' | 'U' | 'N' => Some(Dir::Up),
            '>' | 'R' | 'E' => Some(Dir::Right),
            'v' | 'D' | 'S' => Some(Dir::Down),
            '<' | 'L' | 'W' => Some(Dir::Left),
            _ => None,
        }
    }
}

/// A rectangular grid indexed by [`Point`]. `grid[p]` panics outside the grid; `grid.get(p)` does not.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    /// A `width` by `height` grid with every cell set to `fill`.
    pub fn new(width: usize, height: usize, fill: T) -> Self
    where
        T: Clone,
    {
        Grid {
            cells: vec![fill; width * height],
            width,
            height,
        }
    }

    /// Parses puzzle input, converting each character with `f`. Blank lines are skipped.
    /// Panics when the rows have different lengths.
    pub fn parse(input: &str, f: impl Fn(char) -> T) -> Self {
        let rows: Vec<&str> = input.lines().filter(|row| !row.is_empty()).collect();
        let width = rows.first().map_or(0, |row| row.chars().count());
        let mut cells = Vec::with_capacity(width * rows.len());
        for (y, row) in rows.iter().enumerate() {
            let len = row.chars().count();
            assert_eq!(len, width, "row {y} has {len} cells but row 0 has {width}");
            cells.extend(row.chars().map(&f));
        }
        Grid {
            cells,
            width,
            height: rows.len(),
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn contains(&self, p: Point) -> bool {
        (0..self.width as i64).contains(&p.x) && (0..self.height as i64).contains(&p.y)
    }

    pub fn get(&self, p: Point) -> Option<&T> {
        self.contains(p).then(|| &self.cells[self.offset(p)])
    }

    pub fn get_mut(&mut self, p: Point) -> Option<&mut T> {
        if !self.contains(p) {
            return None;
        }
        let offset = self.offset(p);
        Some(&mut self.cells[offset])
    }

    /// Every point in the grid, row by row.
    pub fn points(&self) -> impl Iterator<Item = Point> + use<T> {
        let (width, height) = (self.width as i64, self.height as i64);
        (0..height).flat_map(move |y| (0..width).map(move |x| Point::new(x, y)))
    }

    /// Every cell with its point, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (Point, &T)> {
        self.points().zip(&self.cells)
    }

    /// The first point holding `value`, row by row.
    pub fn find(&self, value: &T) -> Option<Point>
    where
        T: PartialEq,
    {
        self.iter().find(|(_, cell)| *cell == value).map(|(p, _)| p)
    }

    /// The orthogonal neighbours of `p` that are inside the grid.
    pub fn neighbors4(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors4().into_iter().filter(|&n| self.contains(n))
    }

    /// The neighbours of `p`, including diagonals, that are inside the grid.
    pub fn neighbors8(&self, p: Point) -> impl Iterator<Item = Point> + '_ {
        p.neighbors8().into_iter().filter(|&n| self.contains(n))
    }

    /// A grid of the same size with `f` applied to every cell.
    pub fn map<U>(&self, f: impl FnMut(&T) -> U) -> Grid<U> {
        Grid {
            cells: self.cells.iter().map(f).collect(),
            width: self.width,
            height: self.height,
        }
    }

    fn offset(&self, p: Point) -> usize {
        p.y as usize * self.width + p.x as usize
    }
}

impl Grid<char> {
    /// Parses puzzle input into a grid of its characters.
    pub fn chars(input: &str) -> Self {
        Grid::parse(input, |c| c)
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;
    fn index(&self, p: Point) -> &T {
        self.get(p).unwrap_or_else(|| panic!("{p:?} is outside the {}x{} grid", self.width, self.height))
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, p: Point) -> &mut T {
        let (width, height) = (self.width, self.height);
        self.get_mut(p).unwrap_or_else(|| panic!("{p:?} is outside the {width}x{height} grid"))
    }
}

/// Prints the grid row by row, for debugging.
impl<T: fmt::Display> fmt::Display for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in self.cells.chunks(self.width.max(1)) {
            for cell in row {
                write!(f, "{cell}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAZE: &str = "#S.\n..#\n#.E\n";

    #[test]
    fn parses_and_indexes_by_point() {
        let grid = Grid::chars(MAZE);
        assert_eq!((grid.width(), grid.height()), (3, 3));
        assert_eq!(grid[Point::new(1, 0)], 'S');
        assert_eq!(grid.find(&'E'), Some(Point::new(2, 2)));
        assert_eq!(grid.get(Point::new(-1, 0)), None);
        assert_eq!(grid.get(Point::new(3, 0)), None);
        assert_eq!(grid.to_string(), MAZE);
    }

    #[test]
    #[should_panic(expected = "row 1 has 2 cells")]
    fn parse_rejects_ragged_rows() {
        Grid::chars("abc\nde\n");
    }

    #[test]
    fn neighbours_stay_inside_the_grid() {
        let grid = Grid::chars(MAZE);
        let corner: Vec<_> = grid.neighbors4(Point::ORIGIN).collect();
        assert_eq!(corner, [Point::new(1, 0), Point::new(0, 1)]);
        assert_eq!(grid.neighbors8(Point::new(1, 1)).count(), 8);
        assert_eq!(grid.neighbors8(Point::new(2, 2)).count(), 3);
    }

    #[test]
    fn index_mut_writes_the_cell() {
        let mut grid = Grid::new(2, 2, 0);
        grid[Point::new(1, 0)] = 7;
        assert_eq!(grid.to_string(), "07\n00\n");
        assert_eq!(grid.map(|v| v * 2)[Point::new(1, 0)], 14);
        assert!(grid.get_mut(Point::new(-1, 0)).is_none());
    }

    #[test]
    fn directions_turn_and_move() {
        assert_eq!(Dir::Up.turn_right(), Dir::Right);
        assert_eq!(Dir::Up.turn_left(), Dir::Left);
        assert_eq!(Dir::Left.opposite(), Dir::Right);
        let mut p = Point::ORIGIN;
        p += Dir::Down;
        p += Dir::Right;
        assert_eq!(p, Point::new(1, 1));
        assert_eq!(Dir::from_char('^'), Some(Dir::Up));
        assert_eq!(Point::new(1, 2).manhattan(Point::new(-2, 4)), 5);
    }
}
