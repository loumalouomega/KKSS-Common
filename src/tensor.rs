//! Symmetric 3x3 tensors, stored by rows, and the frames they are rotated into.

use crate::vec3::{cross, dot, norm, sub, V3};

pub type Tensor = [f64; 9];
/// Three unit vectors, one per row.
pub type Basis = [V3; 3];

/// Where a field row keeps its xx, yy, zz, xy, yz and xz numbers. A negative
/// index means the component is absent and reads 0.
#[derive(Clone, Copy, Debug)]
pub struct TensorLayout {
    pub indices: [i32; 6],
    /// Multiplies the three shear numbers (0.5 for engineering shear strain).
    pub shear_factor: f64,
}

impl TensorLayout {
    /// The tensor of the row starting `row`, or `None` when any number is missing or not finite.
    #[inline]
    pub fn read(&self, row: &[f64]) -> Option<Tensor> {
        let get = |k: usize| match self.indices[k] {
            i if i < 0 => 0.0,
            i => row.get(i as usize).copied().unwrap_or(f64::NAN),
        };
        let shear = |k: usize| get(k) * self.shear_factor;
        let (xx, yy, zz) = (get(0), get(1), get(2));
        let (xy, yz, xz) = (shear(3), shear(4), shear(5));
        // `v * 0` is NaN for infinity and NaN, so one comparison covers all six.
        let finite = (xx * 0.0 + yy * 0.0 + zz * 0.0 + xy * 0.0 + yz * 0.0 + xz * 0.0) == 0.0;
        finite.then_some([xx, xy, xz, xy, yy, yz, xz, yz, zz])
    }
}

/// xx, yy, zz, xy, yz, xz.
#[inline]
pub fn six_components(t: &Tensor) -> [f64; 6] {
    [t[0], t[4], t[8], t[1], t[5], t[2]]
}

pub fn from_six_components([xx, yy, zz, xy, yz, xz]: [f64; 6]) -> Tensor {
    [xx, xy, xz, xy, yy, yz, xz, yz, zz]
}

#[inline]
pub fn trace(t: &Tensor) -> f64 {
    t[0] + t[4] + t[8]
}

/// Sum of the squares of the nine deviatoric components.
#[inline]
pub fn deviator_squared(t: &Tensor) -> f64 {
    let m = trace(t) / 3.0;
    let dev = [t[0] - m, t[1], t[2], t[3], t[4] - m, t[5], t[6], t[7], t[8] - m];
    dev.iter().fold(0.0, |sum, v| sum + v * v)
}

#[inline]
pub fn von_mises(t: &Tensor) -> f64 {
    (1.5 * deviator_squared(t)).sqrt()
}

/// Eigenvalues from largest to smallest.
pub fn principal_values(t: &Tensor) -> V3 {
    let [a, b, c, d, e, f] = six_components(t);
    let p1 = d * d + f * f + e * e;
    if p1 == 0.0 {
        let mut v = [a, b, c];
        v.sort_by(|x, y| y.partial_cmp(x).unwrap_or(std::cmp::Ordering::Equal));
        return v;
    }
    let q = (a + b + c) / 3.0;
    let p2 = (a - q) * (a - q) + (b - q) * (b - q) + (c - q) * (c - q) + 2.0 * p1;
    let p = (p2 / 6.0).sqrt();
    let n = [
        (a - q) / p, d / p, f / p,
        d / p, (b - q) / p, e / p,
        f / p, e / p, (c - q) / p,
    ];
    let det = n[0] * (n[4] * n[8] - n[5] * n[7]) - n[1] * (n[3] * n[8] - n[5] * n[6])
        + n[2] * (n[3] * n[7] - n[4] * n[6]);
    let phi = (det / 2.0).max(-1.0).min(1.0).acos() / 3.0;
    let e1 = q + 2.0 * p * phi.cos();
    let e3 = q + 2.0 * p * (phi + 2.0 * std::f64::consts::PI / 3.0).cos();
    [e1, 3.0 * q - e1 - e3, e3]
}

/// The tensor's components in `basis`.
pub fn rotate(t: &Tensor, basis: &Basis) -> Tensor {
    let mut m = [[0.0; 3]; 3];
    for (row, b) in m.iter_mut().zip(basis) {
        for (j, v) in row.iter_mut().enumerate() {
            *v = b[0] * t[j] + b[1] * t[3 + j] + b[2] * t[6 + j];
        }
    }
    let mut out = [0.0; 9];
    for (i, row) in m.iter().enumerate() {
        for (j, b) in basis.iter().enumerate() {
            out[i * 3 + j] = dot(*row, *b);
        }
    }
    out
}

/// A cylindrical frame around an axis.
#[derive(Clone, Copy, Debug)]
pub struct Cylinder {
    pub axis: V3,
    pub origin: V3,
    /// The radial direction to use on the axis itself.
    pub reference: Option<V3>,
}

fn unit(v: V3) -> Result<V3, String> {
    let n = norm(v);
    if !(n > 0.0) {
        return Err("Cylindrical axis/reference vector must be non-zero.".to_string());
    }
    Ok([v[0] / n, v[1] / n, v[2] / n])
}

impl Cylinder {
    /// Radial, hoop and axial directions at a point.
    pub fn basis_at(&self, p: V3) -> Result<Basis, String> {
        let ez = unit(self.axis)?;
        let across = |v: V3| {
            let along = dot(v, ez);
            [v[0] - along * ez[0], v[1] - along * ez[1], v[2] - along * ez[2]]
        };
        let radial = across(sub(p, self.origin));
        let r = norm(radial);
        let er = if r > 1e-12 {
            [radial[0] / r, radial[1] / r, radial[2] / r]
        } else {
            let fallback = if ez[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
            unit(across(self.reference.unwrap_or(fallback)))?
        };
        Ok([er, unit(cross(ez, er))?, ez])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f64], b: &[f64]) {
        assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12), "{a:?} {b:?}");
    }

    #[test]
    fn invariants_of_known_states() {
        let uniaxial = from_six_components([5.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!((von_mises(&uniaxial), principal_values(&uniaxial)), (5.0, [5.0, 0.0, 0.0]));
        let shear = from_six_components([0.0, 0.0, 0.0, 2.0, 0.0, 0.0]);
        close(&[von_mises(&shear)], &[12f64.sqrt()]);
        close(&principal_values(&shear), &[2.0, 0.0, -2.0]);
    }

    #[test]
    fn layout_reads_absent_and_missing_components() {
        let plane = TensorLayout { indices: [0, 1, -1, 2, -1, -1], shear_factor: 0.5 };
        assert_eq!(plane.read(&[1.0, 2.0, 6.0]).map(|t| six_components(&t)), Some([1.0, 2.0, 0.0, 3.0, 0.0, 0.0]));
        assert_eq!(plane.read(&[1.0, 2.0]), None);
    }

    #[test]
    fn cylindrical_frames() {
        let c = Cylinder { axis: [0.0, 0.0, 2.0], origin: [1.0, 0.0, 0.0], reference: None };
        let b = c.basis_at([1.0, 3.0, 9.0]).unwrap();
        close(&b.concat(), &[0.0, 1.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        let hoop = rotate(&from_six_components([4.0, 0.0, 0.0, 0.0, 0.0, 0.0]), &b);
        close(&six_components(&hoop), &[0.0, 4.0, 0.0, 0.0, 0.0, 0.0]);
        // On the axis the fallback direction applies.
        close(&c.basis_at([1.0, 0.0, 0.0]).unwrap()[0], &[1.0, 0.0, 0.0]);
        assert!(Cylinder { axis: [0.0; 3], ..c }.basis_at([0.0; 3]).is_err());
    }

    #[test]
    fn a_row_with_a_gap_has_no_tensor() {
        let layout = TensorLayout { indices: [0, 1, 2, 3, 4, -1], shear_factor: 0.5 };
        let row = [1.0, -2.0, 1e308, 4.0, 6.0];
        assert_eq!(layout.read(&row), Some([1.0, 2.0, 0.0, 2.0, -2.0, 3.0, 0.0, 3.0, 1e308]));
        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            for k in 0..5 {
                let mut row = row;
                row[k] = bad;
                assert_eq!(layout.read(&row), None);
            }
        }
        assert_eq!(layout.read(&row[..4]), None);
    }
}
