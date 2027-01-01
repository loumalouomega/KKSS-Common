//! Averages of a field from nodes to cells and from cells to nodes.

use super::cell_nodes::CellNodes;
use crate::hash::{FxHashMap, NodeIndex};

/// Rows of values by id.
pub struct Rows<'a> {
    pub index: &'a NodeIndex,
    pub values: &'a [f64],
    pub components: usize,
}

impl Rows<'_> {
    /// Adds `1 / share` of a row to `out`. Missing numbers count as NaN.
    fn add(&self, row: usize, share: f64, out: &mut [f64]) {
        for (k, o) in out.iter_mut().enumerate() {
            *o += self.values.get(row * self.components + k).copied().unwrap_or(f64::NAN) / share;
        }
    }
}

/// The mean of each cell's nodes. A cell with a node that has no value is left out.
pub fn nodes_to_cells(cells: &CellNodes, field: &Rows) -> (Vec<i32>, Vec<f64>) {
    let (mut ids, mut values) = (Vec::new(), Vec::new());
    let mut rows = Vec::new();
    for (id, nodes) in cells.iter() {
        rows.clear();
        rows.extend(nodes.iter().map_while(|&n| field.index.at(n)));
        if rows.len() < nodes.len() {
            continue;
        }
        let start = values.len();
        values.resize(start + field.components, 0.0);
        for &row in &rows {
            field.add(row, nodes.len() as f64, &mut values[start..]);
        }
        ids.push(id);
    }
    (ids, values)
}

/// The mean, at each node, of the cells around it that have a value. Nodes come
/// in the order the cells mention them.
pub fn cells_to_nodes(cells: &CellNodes, field: &Rows) -> (Vec<i32>, Vec<f64>) {
    let mut slots: FxHashMap<i32, u32> = FxHashMap::default();
    let (mut ids, mut counts) = (Vec::new(), Vec::new());
    // The slot of every node mention, so the second pass needs no lookup.
    let mut mentions: Vec<u32> = Vec::new();
    let valued = || cells.iter().filter_map(|(id, nodes)| Some((field.index.at(id)?, nodes)));
    for (_, nodes) in valued() {
        for &n in nodes {
            let slot = *slots.entry(n).or_insert_with(|| {
                ids.push(n);
                counts.push(0u32);
                ids.len() as u32 - 1
            });
            counts[slot as usize] += 1;
            mentions.push(slot);
        }
    }
    let c = field.components;
    let mut values = vec![0.0; ids.len() * c];
    let mut mention = mentions.iter();
    for (row, nodes) in valued() {
        for &slot in mention.by_ref().take(nodes.len()) {
            let slot = slot as usize;
            field.add(row, counts[slot] as f64, &mut values[slot * c..(slot + 1) * c]);
        }
    }
    (ids, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn averages_on_two_lines() {
        let mut cells = CellNodes::default();
        cells.add_block(3, 2, &[10, 11, 12], &[1, 2, 2, 3, 3, 4]);
        let nodal = NodeIndex::new(&[1, 2, 3]);
        let field = Rows { index: &nodal, values: &[1.0, 3.0, 7.0], components: 1 };
        assert_eq!(nodes_to_cells(&cells, &field), (vec![10, 11], vec![2.0, 5.0]));
        let elemental = NodeIndex::new(&[10, 11]);
        let field = Rows { index: &elemental, values: &[1.0, 10.0, 3.0, 30.0], components: 2 };
        let want = (vec![1, 2, 3], vec![1.0, 10.0, 2.0, 20.0, 3.0, 30.0]);
        assert_eq!(cells_to_nodes(&cells, &field), want);
    }
}
