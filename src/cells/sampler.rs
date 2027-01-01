//! Interpolation of a nodal field at arbitrary points of a mesh.

use super::cell_locator::{collect_block_meshio, Locator, Simplex};
use crate::hash::NodeIndex;
use crate::vec3::V3;

/// A mesh being collected block by block, with one field given at some of its nodes.
pub struct NodalSampler {
    nodes: NodeIndex,
    coords: Vec<f32>,
    /// Row of `values` of each node, or `NO_ROW` when it has no finite value.
    node_row: Vec<u32>,
    values: Vec<f64>,
    components: usize,
    tets: Vec<Simplex>,
    tris: Vec<Simplex>,
}

/// What [`NodalSampler::sample`] found: one row of values per point, zero where not covered.
pub struct Samples {
    pub components: usize,
    pub values: Vec<f64>,
    pub covered: Vec<bool>,
}

impl Samples {
    pub fn row(&self, point: usize) -> &[f64] {
        &self.values[point * self.components..(point + 1) * self.components]
    }
}

const NO_ROW: u32 = u32::MAX;

impl NodalSampler {
    /// `field_ids` names the node of each row of `values`. `tets` and `tris`
    /// reserve room for that many simplices.
    pub fn new(
        node_ids: &[i32],
        coords: Vec<f32>,
        components: usize,
        field_ids: &[i32],
        values: Vec<f64>,
        tets: usize,
        tris: usize,
    ) -> NodalSampler {
        let components = components.max(1);
        let rows = NodeIndex::new(field_ids);
        let usable = |row: &u32| {
            let start = *row as usize * components;
            values.get(start..start + components).is_some_and(|v| v.iter().all(|x| x.is_finite()))
        };
        let node_row =
            node_ids.iter().map(|&id| rows.get(id).filter(usable).unwrap_or(NO_ROW)).collect();
        NodalSampler {
            nodes: NodeIndex::new(node_ids),
            coords,
            node_row,
            values,
            components,
            tets: Vec::with_capacity(tets),
            tris: Vec::with_capacity(tris),
        }
    }

    pub fn add_block(&mut self, vtk: Option<i32>, count: usize, stride: usize, connectivity: &[i32]) {
        collect_block_meshio(
            vtk,
            count,
            stride,
            connectivity,
            &self.nodes,
            &self.coords,
            &mut self.tets,
            &mut self.tris,
        );
    }

    /// Samples at `points` (three numbers each), in the volume cells when there
    /// are any and in the surface cells otherwise. A point is covered when it lies
    /// in a cell whose corners all have a finite value.
    pub fn sample(&self, points: &[f64], count: usize) -> Result<Samples, String> {
        let simplices = if self.tets.is_empty() { &self.tris } else { &self.tets };
        if simplices.is_empty() {
            return Err("The mesh has no cells to sample from.".to_string());
        }
        let locator = Locator::build(simplices)?;
        let width = self.components;
        let mut out = Samples {
            components: width,
            values: vec![0.0; count * width],
            covered: vec![false; count],
        };
        let mut sums = vec![0.0f64; width];
        for i in 0..count {
            let at = |k: usize| points.get(i * 3 + k).copied().unwrap_or(f64::NAN);
            let p: V3 = [at(0), at(1), at(2)];
            let Some((si, weights, len)) = locator.locate(simplices, p) else {
                continue;
            };
            sums.fill(0.0);
            let mut covered = 0.0f64;
            for (&id, &w) in simplices[si].ids.iter().zip(&weights).take(len as usize) {
                let Some(row) = self.nodes.at(id).map(|n| self.node_row[n]).filter(|&r| r != NO_ROW) else {
                    continue;
                };
                covered += w;
                let row = &self.values[row as usize * width..][..width];
                for (sum, v) in sums.iter_mut().zip(row) {
                    *sum += w * v;
                }
            }
            if (covered - 1.0).abs() < 1e-9 && sums.iter().all(|v| v.is_finite()) {
                out.covered[i] = true;
                out.values[i * width..(i + 1) * width].copy_from_slice(&sums);
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn linear_field_on_one_tetrahedron() {
        let coords = vec![0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let field = |values: Vec<f64>| {
            let mut s = NodalSampler::new(&[1, 2, 3, 4], coords.clone(), 1, &[4, 3, 2, 1], values, 1, 0);
            s.add_block(Some(10), 1, 4, &[1, 2, 3, 4]);
            s.sample(&[0.25, 0.25, 0.25, 5.0, 0.0, 0.0], 2).unwrap()
        };
        let s = field(vec![3.0, 2.0, 1.0, 0.0]);
        assert_eq!((s.row(0), &s.covered[..]), (&[1.5][..], &[true, false][..]));
        // A corner with no value leaves the point uncovered.
        assert_eq!(field(vec![f64::NAN, 2.0, 1.0, 0.0]).covered, [false, false]);
        assert!(NodalSampler::new(&[1], vec![0.0; 3], 1, &[], vec![], 0, 0).sample(&[], 0).is_err());
    }
}
