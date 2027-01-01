//! Shared kernels of the KKSS family. Lengths are in caller units.
//!
//! Every function takes plain slices and returns plain values. There is no
//! wasm-bindgen, no Kratos entity name and no case data here. CAD-Preview, Mesh and KKSS link
//! this crate into their own Wasm cores and keep the bindings there.

pub mod area;
pub mod cells;
pub mod facet;
pub mod field_component;
#[cfg(feature = "formats")]
pub mod formats;
pub mod hash;
pub mod jsmath;
pub mod section_force;
pub mod surface;
pub mod tensor;
pub mod vec3;
#[cfg(all(target_arch = "wasm32", feature = "wasm-api"))]
mod wasm;

pub use area::{signed_double_areas, AreaError};
pub use jsmath::{hypot3, js_max, js_min, js_round};
