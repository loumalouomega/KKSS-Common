//! The triangles or tetrahedra each VTK cell type is split into for measures,
//! sampling and location. Higher-order cells use their corners only.

/// How one cell type is split. Every list holds local corner numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decomposition {
    /// Topological dimension; 0 for points and unknown types.
    pub dim: u8,
    /// Corners used, or 0 for a type that is not split (points, lines, polyhedra, unknown).
    pub corners: usize,
    pub tris: &'static [[u8; 3]],
    pub tets: &'static [[u8; 4]],
}

const NONE: Decomposition = Decomposition { dim: 0, corners: 0, tris: &[], tets: &[] };
const TRIANGLE: Decomposition = surface(3, &[[0, 1, 2]]);
const QUAD: Decomposition = surface(4, &[[0, 1, 2], [0, 2, 3]]);
const TETRA: Decomposition = volume(4, &[[0, 1, 2, 3]]);
const PYRAMID: Decomposition = volume(5, &[[0, 1, 2, 4], [0, 2, 3, 4]]);
const WEDGE: Decomposition = volume(6, &[[0, 1, 2, 3], [1, 2, 3, 4], [2, 3, 4, 5]]);
/// meshio++ `simplexify` of a linear wedge: the meshio wedge node order swaps
/// VTK corners 1/2 and 4/5 (`MESHIO_TO_VTK_ORDER.wedge`), so its local tet
/// table maps to these VTK-local sets. Quadratic wedges are unpermuted.
const MESHIO_WEDGE: Decomposition = volume(6, &[[0, 2, 1, 3], [2, 1, 3, 5], [1, 3, 5, 4]]);
const HEXAHEDRON: Decomposition = volume(
    8,
    &[[0, 1, 2, 6], [0, 2, 3, 6], [0, 3, 7, 6], [0, 7, 4, 6], [0, 4, 5, 6], [0, 5, 1, 6]],
);

const fn surface(corners: usize, tris: &'static [[u8; 3]]) -> Decomposition {
    Decomposition { dim: 2, corners, tris, tets: &[] }
}

const fn volume(corners: usize, tets: &'static [[u8; 4]]) -> Decomposition {
    Decomposition { dim: 3, corners, tris: &[], tets }
}

impl Decomposition {
    /// Whether the cell is split at all.
    pub fn is_split(&self) -> bool {
        self.corners > 0
    }

    /// Triangles or tetrahedra per cell.
    pub fn pieces(&self) -> usize {
        self.tris.len() + self.tets.len()
    }
}

/// The split of a VTK cell type. An unknown or negative type is not split.
pub fn decomposition(vtk_type: i32) -> Decomposition {
    match vtk_type {
        3 | 21 => Decomposition { dim: 1, ..NONE },
        5 | 22 => TRIANGLE,
        9 | 23 | 28 => QUAD,
        10 | 24 => TETRA,
        14 | 27 => PYRAMID,
        13 | 26 => WEDGE,
        12 | 25 | 29 => HEXAHEDRON,
        42 => Decomposition { dim: 3, ..NONE },
        _ => NONE,
    }
}

/// [`decomposition`] with meshio++'s diagonals for a linear wedge.
pub fn meshio_decomposition(vtk_type: i32) -> Decomposition {
    if vtk_type == 13 { MESHIO_WEDGE } else { decomposition(vtk_type) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_cover_the_corners_of_every_split_type() {
        for t in -1..100 {
            for d in [decomposition(t), meshio_decomposition(t)] {
                assert_eq!(d.is_split(), d.pieces() > 0);
                let used: std::collections::BTreeSet<u8> =
                    d.tris.iter().flatten().chain(d.tets.iter().flatten()).copied().collect();
                assert!(used.into_iter().eq(0..d.corners as u8));
                assert_eq!(d.dim == 2, !d.tris.is_empty());
            }
        }
    }

    /// Each table fills its reference cell exactly.
    #[test]
    fn tetrahedra_fill_the_reference_cells() {
        let hex = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]];
        let wedge = [[0, 0, 0], [1, 0, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [0, 1, 1]];
        let pyramid = [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1]];
        let six_volumes = |d: Decomposition, p: &[[i32; 3]]| -> i32 {
            let at = |t: &[u8; 4], k: usize| {
                let (a, b) = (p[t[0] as usize], p[t[k] as usize]);
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]]
            };
            d.tets
                .iter()
                .map(|t| {
                    let (u, v, w) = (at(t, 1), at(t, 2), at(t, 3));
                    (u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0])
                        + u[2] * (v[0] * w[1] - v[1] * w[0]))
                        .abs()
                })
                .sum()
        };
        assert_eq!(six_volumes(decomposition(12), &hex), 6);
        assert_eq!(six_volumes(decomposition(13), &wedge), 3);
        assert_eq!(six_volumes(meshio_decomposition(13), &wedge), 3);
        assert_eq!(six_volumes(decomposition(14), &pyramid), 2);
    }
}
