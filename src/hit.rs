use std::ops::RangeBounds;

use crate::{aabb::Aabb, ray::Ray};
use glam::Vec3;

/// Returned by [`Hittable::intersect`].
#[derive(Debug)]
pub struct Hit {
    pub point: Vec3,
    /// Unit normal always opposite to ray.
    pub normal: Vec3,
    /// `true` if ray came from outside the surface.
    pub front_face: bool,
    /// Parameter `t` of intersecting ray.
    pub t: f32,
}

pub trait Hittable {
    /// Intersects `r` with object surface.
    ///
    /// Returns the ray parameter `t` of hit point `P(t) = O + tD`
    /// or [`None`] if misses.
    fn intersect<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> Option<Hit>;

    /// Returns an [`Aabb`] that would contain this hittable object.
    fn aabb(&self) -> Aabb;
}
