use std::ops::RangeBounds;

use glam::Vec3;

use crate::{
    aabb,
    hit::{Hit, Hittable},
    ray::Ray,
};

pub enum Shape {
    Sphere(Sphere),
    DynamicSphere(DynamicSphere),
}

impl Hittable for Shape {
    fn intersect<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> Option<Hit> {
        match self {
            Shape::Sphere(sphere) => sphere.intersect(r, range),
            Shape::DynamicSphere(dyn_sphere) => dyn_sphere.intersect(r, range),
        }
    }

    fn aabb(&self) -> aabb::Aabb {
        match self {
            Shape::Sphere(sphere) => sphere.aabb(),
            Shape::DynamicSphere(dyn_sphere) => dyn_sphere.aabb(),
        }
    }
}

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
}

impl Hittable for Sphere {
    fn intersect<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> Option<Hit> {
        let origin_to_center = self.center - r.origin;
        let a = r.direction.length_squared();
        let h = r.direction.dot(origin_to_center);
        let c = origin_to_center.length_squared() - self.radius * self.radius;

        // discriminant
        let d = h * h - a * c;
        if d < 0.0 {
            return None;
        }

        // use `-` root of quadratic first
        let sqrtd = d.sqrt();
        let mut t = (h - sqrtd) / a;
        if !range.contains(&t) {
            // try `+` root
            t = (h + sqrtd) / a;
            if !range.contains(&t) {
                return None;
            }
        };

        let point = r.at(t);
        let normal = (point - self.center).normalize();
        // determine if ray come from is outside shape's surface
        let front_face = r.direction.dot(normal) < 0.0;
        let normal = if front_face { normal } else { normal * -1.0 };

        Some(Hit {
            point,
            normal,
            t,
            front_face,
        })
    }

    fn aabb(&self) -> aabb::Aabb {
        aabb::Aabb::new(self.center - self.radius, self.center + self.radius)
    }
}

pub struct DynamicSphere {
    pub(crate) sphere: Sphere,
    pub end: Vec3,
}

impl Hittable for DynamicSphere {
    fn intersect<T: RangeBounds<f32>>(&self, ray: &Ray, range: &T) -> Option<Hit> {
        let sphere = Sphere {
            center: self.sphere.center * (1.0 - ray.time) + self.end * ray.time,
            ..self.sphere
        };

        sphere.intersect(ray, range)
    }

    fn aabb(&self) -> aabb::Aabb {
        let start = self.sphere.aabb();
        let end = Sphere {
            center: self.end,
            ..self.sphere
        }
        .aabb();

        start.union(&end)
    }
}
