use std::ops::{Bound, RangeBounds};

use glam::Vec3;

use crate::ray::Ray;

/// 3D axis aligned bounding box.
#[derive(Debug, Clone, Copy)]
pub struct Aabb {
    /// Extrema of bounding box.
    pub interval: (Vec3, Vec3),
}

impl Aabb {
    pub const EMPTY: Aabb = Aabb {
        interval: (Vec3::INFINITY, Vec3::NEG_INFINITY),
    };

    /// Creates a new `Aabb` from the extrema of 2 points.
    pub fn new(start: Vec3, end: Vec3) -> Self {
        Self {
            interval: (start.min(end), start.max(end)),
        }
    }

    /// Creates a new `Aabb` from the extrema of itself and another.
    pub fn union(&self, other: &Self) -> Self {
        Self::new(
            self.interval.0.min(other.interval.0),
            self.interval.1.max(other.interval.1),
        )
    }

    /// Returns true if [`Ray`] with range overlaps with [`Aabb`].
    pub fn did_hit<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> bool {
        let t_min = match range.start_bound() {
            Bound::Included(&v) | Bound::Excluded(&v) => v,
            Bound::Unbounded => f32::NEG_INFINITY,
        };

        let t_max = match range.end_bound() {
            Bound::Included(&v) | Bound::Excluded(&v) => v,
            Bound::Unbounded => f32::INFINITY,
        };

        // find collision `t` params for x,y,z
        let inverse_dir = r.direction.recip();
        let t0 = (self.interval.0 - r.origin) * inverse_dir;
        let t1 = (self.interval.1 - r.origin) * inverse_dir;

        // per axis entry and exit times
        let entry_t = t0.min(t1);
        let exit_t = t0.max(t1);

        entry_t.max_element().max(t_min) < exit_t.min_element().min(t_max)
    }
}
