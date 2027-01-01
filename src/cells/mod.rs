//! Meshes of numbered nodes and cells, with VTK cell types.

pub mod cell_locator;
pub mod cell_nodes;
pub mod decomposition;
pub mod display;
pub mod field_average;
pub mod geom_kernel;
pub mod iso;
pub mod metrics;
pub mod nearest;
pub mod nodes;
pub mod quadratic;
pub mod refine_shared;
pub mod sampler;
pub mod skin;
pub mod surface_defects;
pub mod surface_tris;

/// VTK cell type numbers.
pub mod vtk {
    pub const VERTEX: u32 = 1;
    pub const LINE: u32 = 3;
    pub const TRIANGLE: u32 = 5;
    pub const QUAD: u32 = 9;
    pub const TETRA: u32 = 10;
    pub const HEXAHEDRON: u32 = 12;
    pub const WEDGE: u32 = 13;
    pub const PYRAMID: u32 = 14;
    pub const QUADRATIC_EDGE: u32 = 21;
    pub const QUADRATIC_TRIANGLE: u32 = 22;
    pub const QUADRATIC_QUAD: u32 = 23;
    pub const QUADRATIC_TETRA: u32 = 24;
    pub const QUADRATIC_HEXAHEDRON: u32 = 25;
    pub const QUADRATIC_WEDGE: u32 = 26;
    pub const QUADRATIC_PYRAMID: u32 = 27;
    pub const BIQUADRATIC_QUAD: u32 = 28;
    pub const TRIQUADRATIC_HEXAHEDRON: u32 = 29;
    pub const QUADRATIC_WEDGE_18: u32 = 32;
}
