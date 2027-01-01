//! Strict uniform-grid point locator over a model's cell decomposition into
//! simplices, shared by the Rust/WASM streamline and particle tracers to mirror
//! `src/parser/cellLocator.ts` (roadmap item 87 follow-up).

use super::decomposition::{decomposition, meshio_decomposition};
use crate::hash::{FxHashMap, NodeIndex};
pub use crate::jsmath::{max_or_last as js_max, min_or_last as js_min};
pub use crate::vec3::V3;
use crate::vec3::{cross, dot, norm, sub};

pub const CONTAIN_EPS: f64 = 1e-9;

/// How many tetrahedra and triangles `collect_block` makes of one such cell.
pub fn simplices_per_cell(cell_type: Option<i32>) -> Option<(usize, usize)> {
    Some(decomposition(cell_type?)).filter(|d| d.is_split()).map(|d| (d.tets.len(), d.tris.len()))
}

/// Chained two-argument lengths. Point location depends on this rounding.
pub fn hypot3(a: f64, b: f64, c: f64) -> f64 {
    a.hypot(b).hypot(c)
}

pub fn tet_weights(p: V3, a: V3, b: V3, c: V3, d: V3) -> Option<[f64; 4]> {
    let v0 = sub(b, a);
    let v1 = sub(c, a);
    let v2 = sub(d, a);
    let det = dot(v0, cross(v1, v2));
    if !(det.abs() > 0.0) {
        return None;
    }
    let vp = sub(p, a);
    let w1 = dot(vp, cross(v1, v2)) / det;
    let w2 = dot(v0, cross(vp, v2)) / det;
    let w3 = dot(v0, cross(v1, vp)) / det;
    Some([1.0 - w1 - w2 - w3, w1, w2, w3])
}

pub fn tri_weights(p: V3, a: V3, b: V3, c: V3) -> Option<[f64; 3]> {
    let n = cross(sub(b, a), sub(c, a));
    let nn = dot(n, n);
    if !(nn > 0.0) {
        return None;
    }
    let w0 = dot(cross(sub(b, p), sub(c, p)), n) / nn;
    let w1 = dot(cross(sub(c, p), sub(a, p)), n) / nn;
    Some([w0, w1, 1.0 - w0 - w1])
}

/// Barycentric weights of `p` in a tetrahedron (`len` 4) or triangle (`len` 3) whose
/// corners are `corners`, or `None` when it lies outside. A triangle holds every
/// point that projects into it.
#[inline]
pub fn weights_inside(corners: &[f64; 12], len: u8, p: V3) -> Option<([f64; 4], u8)> {
    let at = |i: usize| [corners[i * 3], corners[i * 3 + 1], corners[i * 3 + 2]];
    let inside = |w: &[f64]| w.iter().all(|x| *x >= -CONTAIN_EPS);
    match len {
        4 => tet_weights(p, at(0), at(1), at(2), at(3)).filter(|w| inside(w)).map(|w| (w, 4)),
        3 => tri_weights(p, at(0), at(1), at(2))
            .filter(|w| inside(w))
            .map(|[a, b, c]| ([a, b, c, 0.0], 3)),
        _ => None,
    }
}

#[derive(Clone)]
pub struct Simplex {
    pub p: [f64; 12],
    pub min: V3,
    pub max: V3,
    pub diag2: f64,
    pub ids: [i32; 4],
    pub len: u8,
}

#[derive(Clone, Copy)]
pub struct BlockMeta {
    pub vtk: Option<i32>,
    pub count: usize,
    pub stride: usize,
}

fn build_simplex(corners: &[i32], pts: &[V3], t: &[u8], out: &mut Vec<Simplex>) {
    let len = t.len();
    let mut p = [0.0f64; 12];
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    let mut ids = [0i32; 4];
    for (j, &k) in t.iter().enumerate() {
        let idx = k as usize;
        let pt = pts[idx];
        p[j * 3] = pt[0];
        p[j * 3 + 1] = pt[1];
        p[j * 3 + 2] = pt[2];
        ids[j] = corners[idx];
        for a in 0..3 {
            if pt[a] < min[a] {
                min[a] = pt[a];
            }
            if pt[a] > max[a] {
                max[a] = pt[a];
            }
        }
    }
    let diag2 = (max[0] - min[0]).powi(2)
        + (max[1] - min[1]).powi(2)
        + (max[2] - min[2]).powi(2);
    out.push(Simplex {
        p,
        min,
        max,
        diag2,
        ids,
        len: len as u8,
    });
}

pub fn collect_block(
    vtk_type: Option<i32>,
    count: usize,
    stride: usize,
    connectivity: &[i32],
    node_index: &NodeIndex,
    coords: &[f32],
    tets: &mut Vec<Simplex>,
    tris: &mut Vec<Simplex>,
) {
    collect_block_flavor(vtk_type, count, stride, connectivity, node_index, coords, tets, tris, false);
}

/// Like `collect_block`, but decomposes cells exactly as meshio++'s
/// `simplexify` does (the linear wedge diagonal differs).
pub fn collect_block_meshio(
    vtk_type: Option<i32>,
    count: usize,
    stride: usize,
    connectivity: &[i32],
    node_index: &NodeIndex,
    coords: &[f32],
    tets: &mut Vec<Simplex>,
    tris: &mut Vec<Simplex>,
) {
    collect_block_flavor(vtk_type, count, stride, connectivity, node_index, coords, tets, tris, true);
}

fn collect_block_flavor(
    vtk_type: Option<i32>,
    count: usize,
    stride: usize,
    connectivity: &[i32],
    node_index: &NodeIndex,
    coords: &[f32],
    tets: &mut Vec<Simplex>,
    tris: &mut Vec<Simplex>,
    meshio: bool,
) {
    let split = if meshio { meshio_decomposition } else { decomposition };
    let decomp = split(vtk_type.unwrap_or(-1));
    if stride == 0 || !decomp.is_split() {
        return;
    }
    for c in 0..count {
        let base = c * stride;
        let mut corners = [0i32; 8];
        let mut pts = [[0.0f64; 3]; 8];
        let mut ok = true;
        for k in 0..stride {
            let Some(&id) = connectivity.get(base + k) else {
                ok = false;
                break;
            };
            let Some(idx) = node_index.get(id) else {
                ok = false;
                break;
            };
            let o = idx as usize * 3;
            let p = [
                coords.get(o).copied().unwrap_or(f32::NAN) as f64,
                coords.get(o + 1).copied().unwrap_or(f32::NAN) as f64,
                coords.get(o + 2).copied().unwrap_or(f32::NAN) as f64,
            ];
            if k < 8 {
                corners[k] = id;
                pts[k] = p;
            }
        }
        if !ok {
            continue;
        }
        for t in decomp.tets {
            build_simplex(&corners, &pts, t, tets);
        }
        for t in decomp.tris {
            build_simplex(&corners, &pts, t, tris);
        }
    }
}

/// The boxes overlapping each cell of a uniform grid, in ascending order.
///
/// One flat list with an offset per grid cell; a grid with far more cells than
/// boxes (a nearly flat model) keeps a hash map instead, so memory stays bounded.
enum Buckets {
    Dense { start: Vec<u32>, items: Vec<u32> },
    Sparse(FxHashMap<i64, Vec<u32>>),
}

impl Buckets {
    /// `dims` are the grid's cell counts; `boxes` yields each box's bounds.
    fn build<'a, I>(boxes: I, count: usize, origin: V3, h: f64, dims: [i64; 3]) -> Buckets
    where
        I: Iterator<Item = (&'a V3, &'a V3)> + Clone,
    {
        let [nx, ny, nz] = dims;
        let range = |min: &V3, max: &V3| {
            let mut lo = [0i64; 3];
            let mut hi = [0i64; 3];
            for a in 0..3 {
                lo[a] = js_max(0.0, ((min[a] - origin[a]) / h).floor()) as i64;
                hi[a] = js_min((dims[a] - 1) as f64, ((max[a] - origin[a]) / h).floor()) as i64;
            }
            (lo, hi)
        };
        // An inverted range (a box outside the grid) visits nothing.
        let visit = |f: &mut dyn FnMut(i64, u32)| {
            for (si, (min, max)) in boxes.clone().enumerate() {
                let (lo, hi) = range(min, max);
                for ix in lo[0]..=hi[0] {
                    for iy in lo[1]..=hi[1] {
                        for iz in lo[2]..=hi[2] {
                            f((ix * ny + iy) * nz + iz, si as u32);
                        }
                    }
                }
            }
        };
        let cells = nx as f64 * ny as f64 * nz as f64;
        if cells > count as f64 * 8.0 + 1024.0 {
            let mut map: FxHashMap<i64, Vec<u32>> =
                FxHashMap::with_capacity_and_hasher(count, Default::default());
            visit(&mut |k, si| map.entry(k).or_default().push(si));
            return Buckets::Sparse(map);
        }
        let mut start = vec![0u32; cells as usize + 1];
        visit(&mut |k, _| start[k as usize + 1] += 1);
        for i in 1..start.len() {
            start[i] += start[i - 1];
        }
        let mut items = vec![0u32; start[start.len() - 1] as usize];
        let mut next = start.clone();
        visit(&mut |k, si| {
            let at = &mut next[k as usize];
            items[*at as usize] = si;
            *at += 1;
        });
        Buckets::Dense { start, items }
    }

    /// `None` when no box overlaps the cell.
    #[inline]
    fn get(&self, key: i64) -> Option<&[u32]> {
        match self {
            Buckets::Dense { start, items } => {
                let (a, b) = (start[key as usize] as usize, start[key as usize + 1] as usize);
                (a < b).then(|| &items[a..b])
            }
            Buckets::Sparse(map) => map.get(&key).map(|v| v.as_slice()),
        }
    }
}

/// A uniform grid over a list of boxes, with about one grid cell per box.
pub struct BoxGrid {
    pub cell: f64,
    pub min: V3,
    pub dims: [i64; 3],
    /// Length of the diagonal of everything the grid covers.
    pub diag: f64,
    buckets: Buckets,
}

impl BoxGrid {
    /// `None` when the boxes cover no length at all, or there are none.
    pub fn build<'a, I>(boxes: I, count: usize) -> Option<BoxGrid>
    where
        I: Iterator<Item = (&'a V3, &'a V3)> + Clone,
    {
        if count == 0 {
            return None;
        }
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for (lo, hi) in boxes.clone() {
            for a in 0..3 {
                if lo[a] < min[a] {
                    min[a] = lo[a];
                }
                if hi[a] > max[a] {
                    max[a] = hi[a];
                }
            }
        }
        let ext = sub(max, min);
        let volume = js_max(ext[0] * ext[1] * ext[2], 0.0);
        let diag = norm(ext);
        let n = count as f64;
        let mut cell = if volume > 0.0 { (volume / n).cbrt() } else { 0.0 };
        if !(cell > 0.0) {
            let area = js_max(ext[0] * ext[1], js_max(ext[1] * ext[2], ext[0] * ext[2]));
            cell = if area > 0.0 { (area / n).sqrt() } else { diag };
        }
        if !(cell > 0.0) {
            return None;
        }
        let dims = ext.map(|e| js_max(1.0, (e / cell).ceil()) as i64);
        let buckets = Buckets::build(boxes, count, min, cell, dims);
        Some(BoxGrid { cell, min, dims, diag, buckets })
    }

    /// The boxes overlapping a grid cell, ascending; `None` when there are none.
    #[inline]
    pub fn at(&self, [ix, iy, iz]: [i64; 3]) -> Option<&[u32]> {
        self.buckets.get((ix * self.dims[1] + iy) * self.dims[2] + iz)
    }

    /// The boxes overlapping the grid cell nearest to `p`.
    #[inline]
    pub fn near(&self, p: V3) -> Option<&[u32]> {
        let mut cell = [0i64; 3];
        for a in 0..3 {
            let at = ((p[a] - self.min[a]) / self.cell).floor();
            let at = js_min((self.dims[a] - 1) as f64, js_max(0.0, at));
            if at.is_nan() {
                return None;
            }
            cell[a] = at as i64;
        }
        self.at(cell)
    }
}

pub struct Locator {
    grid: BoxGrid,
}

impl Locator {
    pub fn build(simplices: &[Simplex]) -> Result<Locator, String> {
        BoxGrid::build(simplices.iter().map(|s| (&s.min, &s.max)), simplices.len())
            .map(|grid| Locator { grid })
            .ok_or_else(|| "The mesh has no cell with an interior (triangle, quad or volume cell) to interpolate in.".to_string())
    }

    pub fn locate(
        &self,
        simplices: &[Simplex],
        p: V3,
    ) -> Option<(usize, [f64; 4], u8)> {
        let BoxGrid { cell, min, dims, .. } = self.grid;
        let slack = cell * 1e-6;
        for a in 0..3 {
            let far = min[a] + dims[a] as f64 * cell + slack;
            if !p[a].is_finite() || p[a] < min[a] - slack || p[a] > far {
                return None;
            }
        }
        self.grid.near(p)?.iter().find_map(|&i| {
            let s = &simplices[i as usize];
            weights_inside(&s.p, s.len, p).map(|(weights, len)| (i as usize, weights, len))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dense_and_sparse_buckets_agree() {
        let boxes: Vec<(V3, V3)> = (0..40)
            .map(|i| {
                let x = (i * 7 % 10) as f64;
                let y = (i * 3 % 10) as f64;
                ([x, y, 0.0], [x + 1.5, y + 0.5, 0.5])
            })
            .collect();
        let dims = [12, 11, 1];
        let it = boxes.iter().map(|(a, b)| (a, b));
        let dense = Buckets::build(it.clone(), 40, [0.0; 3], 1.0, dims);
        // A claimed count of 0 leaves only the constant allowance, so a finer grid goes sparse.
        let sparse = Buckets::build(it, 0, [0.0; 3], 0.1, [120, 110, 10]);
        assert!(matches!(dense, Buckets::Dense { .. }));
        assert!(matches!(sparse, Buckets::Sparse(_)));
        for ix in 0..12i64 {
            for iy in 0..11i64 {
                let want: Vec<u32> = (0..40u32)
                    .filter(|&i| {
                        let (a, b) = boxes[i as usize];
                        a[0].floor() as i64 <= ix && ix <= b[0].floor() as i64
                            && a[1].floor() as i64 <= iy && iy <= b[1].floor() as i64
                    })
                    .collect();
                let got = dense.get(ix * 11 + iy).unwrap_or(&[]);
                assert_eq!(got, &want[..]);
            }
        }
        assert_eq!(sparse.get((5 * 110 + 5) * 10), sparse.get((5 * 110 + 5) * 10 + 1));
    }
}
