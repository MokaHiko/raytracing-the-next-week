use std::{ops::RangeBounds, sync::Arc};

use crate::{
    Material, aabb,
    hit::{Hit, Hittable},
    ray::Ray,
    shape::Shape,
};

pub enum Node {
    Shape {
        shape: Shape,
        material: Arc<dyn Material>,
    },
}

impl Hittable for Node {
    fn intersect<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> Option<Hit> {
        match self {
            Node::Shape { shape, .. } => shape.intersect(r, range),
        }
    }

    fn aabb(&self) -> aabb::Aabb {
        match self {
            Node::Shape { shape, .. } => shape.aabb(),
        }
    }
}
