//! The nodes of cells collected block by block, one entry per cell id.

use crate::hash::IdMap;

/// A repeated id keeps its place and takes the later cell's nodes.
#[derive(Default)]
pub struct CellNodes {
    slots: IdMap<u32>,
    cells: Vec<(i32, std::ops::Range<usize>)>,
    nodes: Vec<i32>,
}

impl CellNodes {
    /// A cell with no id counts as id 0, and one past the end of `connectivity` as having no nodes.
    pub fn add_block(&mut self, count: usize, stride: usize, ids: &[i32], connectivity: &[i32]) {
        self.cells.reserve(count);
        self.nodes.reserve(count * stride);
        for c in 0..count {
            let id = ids.get(c).copied().unwrap_or(0);
            let [from, to] = [c * stride, (c + 1) * stride].map(|k| k.min(connectivity.len()));
            let start = self.nodes.len();
            self.nodes.extend_from_slice(&connectivity[from..to]);
            let range = start..self.nodes.len();
            match self.slots.get(id) {
                Some(slot) => self.cells[slot as usize].1 = range,
                None => {
                    self.slots.insert(id, self.cells.len() as u32);
                    self.cells.push((id, range));
                }
            }
        }
    }

    /// Ids with their nodes, in the order first seen.
    pub fn iter(&self) -> impl Iterator<Item = (i32, &[i32])> + '_ {
        self.cells.iter().map(|(id, range)| (*id, &self.nodes[range.clone()]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_id_keeps_its_place() {
        let mut c = CellNodes::default();
        c.add_block(2, 2, &[5, 6], &[1, 2, 3, 4]);
        c.add_block(2, 1, &[5], &[9]);
        let got: Vec<(i32, Vec<i32>)> = c.iter().map(|(id, n)| (id, n.to_vec())).collect();
        assert_eq!(got, [(5, vec![9]), (6, vec![3, 4]), (0, vec![])]);
    }
}
