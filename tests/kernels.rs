//! Known answers on a box of 2 x 3 x 4 and a two-hexahedron bar. The consumers
//! compare every kernel with its TypeScript twin; these catch a break here first.
use kkss_common::cells::{metrics::{MetricsMesh, OUT_PER_CELL}, skin::SkinExtractor, surface_defects::SurfaceDefects, vtk};
use kkss_common::surface::{clip, edges, mass, ray_grid::RayGrid, stats, tri_grid::TriGrid, walks, weld};

/// The linear hexahedron in `metrics`.
const HEX_SHAPE: u32 = 8;
const SIZE: [f32; 3] = [2.0, 3.0, 4.0];
/// Outward quads over corners numbered x + 2y + 4z.
const QUADS: [[usize; 4]; 6] =
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];

fn corner(i: usize) -> [f32; 3] {
    std::array::from_fn(|a| if i >> a & 1 == 1 { SIZE[a] } else { 0.0 })
}

fn soup() -> Vec<f32> {
    QUADS
        .iter()
        .flat_map(|q| [q[0], q[1], q[2], q[0], q[2], q[3]])
        .flat_map(corner)
        .collect()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-12
}

#[test]
fn box_surface() {
    let w = weld::weld(&soup(), 1e6);
    assert_eq!((w.positions.len() / 3, w.indices.len()), (8, 36));
    let all: Vec<u32> = (0..12).collect();
    assert_eq!(edges::components(&w.indices).offsets, [0, 12]);
    assert_eq!(edges::edge_census(&w.indices, &all), edges::edge_census_all(&w.indices));
    assert!(near(stats::area_of_triangles(&w.positions, &w.indices, &all), 52.0));
    assert_eq!(stats::bounds_of_triangles(&w.positions, &w.indices, &all), [0., 0., 0., 2., 3., 4.]);

    let m = mass::from_soup_f32(&soup(), 1e6).unwrap();
    assert!(m.watertight && near(m.volume.abs(), 24.0) && near(m.area, 52.0));
    assert!((0..3).all(|a| near(m.volume_centroid[a], SIZE[a] as f64 / 2.0)));
    assert!(!mass::from_soup_f32(&soup()[9..], 1e6).is_some_and(|m| m.watertight));

    let (_, offsets) = walks::segment_facets(&w.positions, &w.indices, &all, 0.9);
    assert_eq!(offsets.len(), 7, "six flat faces");
}

#[test]
fn box_queries() {
    let w = weld::weld(&soup(), 1e6);
    let ray = RayGrid::build(w.positions.clone(), w.indices.clone());
    assert!(near(ray.cast_ray(-1.0, 1.1, 1.3, 1.0, 0.0, 0.0), 1.0));
    let grid = TriGrid::build(w.positions.iter().map(|&v| v as f64).collect(), w.indices.clone(), 1e6);
    assert_eq!(grid.triangle_count(), 12);
    assert!(near(grid.nearest([5.0, 1.0, 1.0]).unwrap(), 3.0));

    let c = clip::clip_triangles_to_plane(&w.positions, &w.indices, &[], false, [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], false)
        .unwrap();
    assert!(c.crossed);
    let kept: Vec<u32> = (0..c.indices.len() as u32 / 3).collect();
    assert!(near(stats::area_of_triangles(&c.positions, &c.indices, &kept), 12.0 + 2.0 * 3.0 + 2.0 * 4.0));
}

#[test]
fn hexahedra() {
    // Nodes 1..=12, a 2 x 1 x 1 bar of unit cubes.
    let id = |x: i32, y: i32, z: i32| 1 + x + 3 * (y + 2 * z);
    let ids: Vec<i32> = (1..=12).collect();
    let coords: Vec<f32> =
        ids.iter().flat_map(|i| [(i - 1) % 3, (i - 1) / 3 % 2, (i - 1) / 6]).map(|v| v as f32).collect();
    let conn: Vec<i32> = (0..2)
        .flat_map(|x| {
            [(0, 0), (1, 0), (1, 1), (0, 1)]
                .into_iter()
                .map(move |(dx, y)| id(x + dx, y, 0))
                .chain([(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().map(move |(dx, y)| id(x + dx, y, 1)))
        })
        .collect();
    let mut skin = SkinExtractor::new(&ids);
    skin.add_volume_block(vtk::HEXAHEDRON, &conn, 2, 8);
    skin.finish();
    assert_eq!(skin.group_count(), 1);
    assert_eq!(skin.group_face_count(0), 10, "the shared face is inside");

    let mut defects = SurfaceDefects::new(&ids, &coords);
    defects.add_block(4, 4, skin.group_connectivity(0), 10);
    assert!(defects.boundary_edges().is_empty() && defects.non_manifold_edges().is_empty());
    assert!(defects.inconsistent_faces().is_empty() && defects.degenerate_faces().is_empty());

    let tets = [0, 1, 2, 6, 0, 2, 3, 6, 0, 3, 7, 6, 0, 7, 4, 6, 0, 4, 5, 6, 0, 5, 1, 6];
    for cell in MetricsMesh::new(&ids, &coords).block(&conn, 2, 8, HEX_SHAPE, 8, 2, &tets).chunks(OUT_PER_CELL) {
        assert!(near(cell[0], 1.0) && near(cell[5], 1.0), "{cell:?}");
    }
}
