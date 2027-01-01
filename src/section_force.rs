//! Forces and moments added up over a section, and their parts along its normal.

use crate::vec3::{cross, dot, norm, sub, V3};

#[derive(Clone, Copy, Debug, Default)]
pub struct SectionForce {
    pub count: u64,
    pub area: f64,
    /// Sum of area times centre.
    first_moment: V3,
    pub force: V3,
    /// About the origin.
    moment: V3,
}

/// A section force about a reference point.
#[derive(Clone, Copy, Debug)]
pub struct Resultant {
    pub centroid: V3,
    pub force: V3,
    pub moment: V3,
    pub normal_force: f64,
    pub shear_force: f64,
    pub torsion_moment: f64,
    pub bending_moment: f64,
}

impl SectionForce {
    /// Adds a piece of `area` at `centre`. `moment` is about the origin and
    /// already includes the force's own lever arm.
    pub fn add(&mut self, area: f64, centre: V3, force: V3, moment: V3) {
        self.area += area;
        for k in 0..3 {
            self.first_moment[k] += centre[k] * area;
            self.force[k] += force[k];
            self.moment[k] += moment[k];
        }
    }

    pub fn centroid(&self) -> V3 {
        if self.area > 0.0 { self.first_moment.map(|v| v / self.area) } else { [0.0; 3] }
    }

    pub fn about(&self, reference: V3, normal: V3) -> Resultant {
        let force = self.force;
        let moment = sub(self.moment, cross(reference, force));
        let split = |v: V3| {
            let along = dot(v, normal);
            (along, norm([0, 1, 2].map(|k| v[k] - along * normal[k])))
        };
        let (normal_force, shear_force) = split(force);
        let (torsion_moment, bending_moment) = split(moment);
        Resultant {
            centroid: self.centroid(),
            force,
            moment,
            normal_force,
            shear_force,
            torsion_moment,
            bending_moment,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eccentric_normal_force_bends_the_section() {
        let mut s = SectionForce::default();
        let (centre, force) = ([0.0, 2.0, 0.0], [10.0, 0.0, 0.0]);
        s.add(1.0, centre, force, cross(centre, force));
        let r = s.about([0.0; 3], [1.0, 0.0, 0.0]);
        assert_eq!((r.normal_force, r.shear_force, r.torsion_moment, r.bending_moment), (10.0, 0.0, 0.0, 20.0));
        assert_eq!(s.about(centre, [1.0, 0.0, 0.0]).bending_moment, 0.0);
    }
}
