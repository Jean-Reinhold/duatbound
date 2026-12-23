//! A uniform grid that answers "which foes are near this point".

use glam::Vec2;

const CELL: f32 = 72.0;

#[derive(Clone, Debug, Default)]
pub struct Grid {
    origin: Vec2,
    columns: usize,
    rows: usize,
    /// `starts[c]..starts[c + 1]` are the items of cell `c`.
    starts: Vec<u32>,
    items: Vec<u32>,
    cells: Vec<u32>,
}

impl Grid {
    pub fn rebuild(&mut self, half: Vec2, points: impl ExactSizeIterator<Item = Vec2>) {
        self.origin = -half;
        self.columns = (half.x * 2.0 / CELL).ceil() as usize + 1;
        self.rows = (half.y * 2.0 / CELL).ceil() as usize + 1;
        let count = points.len();
        self.starts.clear();
        self.starts.resize(self.columns * self.rows + 1, 0);
        self.cells.clear();
        for point in points {
            let (column, row) = self.cell_of(point);
            let cell = row * self.columns + column;
            self.cells.push(cell as u32);
            self.starts[cell + 1] += 1;
        }
        for cell in 1..self.starts.len() {
            self.starts[cell] += self.starts[cell - 1];
        }
        self.items.clear();
        self.items.resize(count, 0);
        // Walk backwards so that every cell keeps its items in order.
        let mut ends: Vec<u32> = self.starts[1..].to_vec();
        for (item, &cell) in self.cells.iter().enumerate().rev() {
            let end = &mut ends[cell as usize];
            *end -= 1;
            self.items[*end as usize] = item as u32;
        }
    }

    /// Points outside the grid belong to the nearest border cell.
    fn cell_of(&self, point: Vec2) -> (usize, usize) {
        let local = (point - self.origin) / CELL;
        (
            (local.x.max(0.0) as usize).min(self.columns - 1),
            (local.y.max(0.0) as usize).min(self.rows - 1),
        )
    }

    /// Visits every item whose cell touches the square around `at`. The caller
    /// checks the exact distance.
    pub fn near(&self, at: Vec2, radius: f32) -> impl Iterator<Item = usize> + '_ {
        let (left, top) = self.cell_of(at - Vec2::splat(radius));
        let (right, bottom) = self.cell_of(at + Vec2::splat(radius));
        (top..=bottom).flat_map(move |row| {
            let first = self.starts[row * self.columns + left] as usize;
            let last = self.starts[row * self.columns + right + 1] as usize;
            self.items[first..last].iter().map(|&item| item as usize)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn near_finds_everything_a_full_scan_finds() {
        let half = Vec2::new(700.0, 480.0);
        let mut rng = Rng::new(3);
        // Some points lie outside, as the serpent does.
        let points: Vec<Vec2> = (0..400)
            .map(|_| Vec2::new(rng.range(-900.0, 900.0), rng.range(-700.0, 700.0)))
            .collect();
        let mut grid = Grid::default();
        grid.rebuild(half, points.iter().copied());
        for _ in 0..200 {
            let at = Vec2::new(rng.range(-900.0, 900.0), rng.range(-700.0, 700.0));
            let radius = rng.range(5.0, 300.0);
            let found: Vec<usize> = grid.near(at, radius).collect();
            for (index, point) in points.iter().enumerate() {
                if point.distance(at) <= radius {
                    assert_eq!(found.iter().filter(|&&item| item == index).count(), 1);
                }
            }
        }
    }
}
