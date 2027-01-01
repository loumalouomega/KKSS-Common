//! Node numbers and coordinates.

use crate::hash::NodeIndex;
use crate::vec3::V3;

/// Row `row` of `coords`, NaN where the array is too short.
#[inline]
pub fn point_at(coords: &[f32], row: usize) -> V3 {
    match coords.get(row * 3..).and_then(|c| c.first_chunk()) {
        Some(&[x, y, z]) => [x as f64, y as f64, z as f64],
        None => [0, 1, 2].map(|k| coords.get(row * 3 + k).map_or(f64::NAN, |&v| v as f64)),
    }
}

/// Coordinates looked up by node id.
pub struct Nodes {
    pub index: NodeIndex,
    pub coords: Vec<f32>,
}

impl Nodes {
    pub fn new(ids: &[i32], coords: Vec<f32>) -> Nodes {
        Nodes { index: NodeIndex::new(ids), coords }
    }

    #[inline]
    pub fn at(&self, row: usize) -> V3 {
        point_at(&self.coords, row)
    }

    #[inline]
    pub fn get(&self, id: i32) -> Option<V3> {
        self.index.at(id).map(|row| self.at(row))
    }

    /// Sum of the coordinates of the nodes that exist, and how many do.
    #[inline]
    pub fn sum(&self, ids: &[i32]) -> (V3, usize) {
        let mut sum = [0.0; 3];
        let mut found = 0;
        for p in ids.iter().filter_map(|&id| self.get(id)) {
            for k in 0..3 {
                sum[k] += p[k];
            }
            found += 1;
        }
        (sum, found)
    }

    /// Mean position of the nodes that exist, or `None` when none does.
    pub fn mean(&self, ids: &[i32]) -> Option<V3> {
        let (sum, found) = self.sum(ids);
        (found > 0).then(|| sum.map(|v| v / found as f64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_nodes_are_skipped() {
        let n = Nodes::new(&[7, 9], vec![0.0, 1.0, 2.0, 4.0, 5.0, 6.0]);
        assert_eq!((n.get(9), n.get(8)), (Some([4.0, 5.0, 6.0]), None));
        assert_eq!((n.mean(&[7, 8, 9]), n.mean(&[8])), (Some([2.0, 3.0, 4.0]), None));
        let short = point_at(&n.coords[..5], 1);
        assert!(short[0] == 4.0 && short[1] == 5.0 && short[2].is_nan());
    }
}
