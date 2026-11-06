use std::ops::{Bound, RangeBounds};

use crate::{
    aabb,
    hit::{Hit, Hittable},
    node::Node,
    ray::Ray,
};

enum BvhNodeVariant {
    /// Bounding volume with zero entries.
    Empty,
    /// Index into [`Bvh::bvs`] slice.
    Bv(usize),
    /// Index into [`Bvh::nodes`] slice.
    Node(usize),
}

impl BvhNodeVariant {
    fn intersect<T: RangeBounds<f32>>(
        &self,
        bvh: &Bvh,
        r: &Ray,
        range: &T,
    ) -> Option<(usize, Hit)> {
        match self {
            BvhNodeVariant::Empty => None,
            BvhNodeVariant::Bv(ibvh) => bvh.bvs[*ibvh].intersect(bvh, r, range),
            BvhNodeVariant::Node(inode) => {
                bvh.nodes[*inode].intersect(r, range).map(|n| (*inode, n))
            }
        }
    }
}

/// Bounding volume node.
struct BvhNode {
    aabb: aabb::Aabb,
    left: BvhNodeVariant,
    right: BvhNodeVariant,
}

impl BvhNode {
    fn intersect<T: RangeBounds<f32>>(
        &self,
        bvh: &Bvh,
        r: &Ray,
        range: &T,
    ) -> Option<(usize, Hit)> {
        if self.aabb.did_hit(r, range) {
            let left = self.left.intersect(bvh, r, range);
            let right = match &left {
                // clip the right-hand search to the nearest hit on the left
                Some((_, h)) => {
                    let clipped = (range.start_bound().cloned(), Bound::Excluded(h.t));
                    self.right.intersect(bvh, r, &clipped)
                }
                None => self.right.intersect(bvh, r, range),
            };

            [left, right]
                .into_iter()
                .flatten()
                .min_by(|(_, a), (_, b)| a.t.total_cmp(&b.t))
        } else {
            None
        }
    }
}

pub struct Bvh {
    bvs: Vec<BvhNode>,
    nodes: Vec<Node>,
}

impl Bvh {
    pub fn new(mut nodes: Vec<Node>) -> Self {
        let count = nodes.len();

        // reserve index 0 for root
        let mut bvs = vec![];
        bvs.push(BvhNode {
            aabb: aabb::Aabb::EMPTY,
            left: BvhNodeVariant::Empty,
            right: BvhNodeVariant::Empty,
        });

        bvs[0] = Bvh::build(&mut bvs, &mut nodes, 0, count);
        Self { bvs, nodes }
    }

    pub fn intersect<T: RangeBounds<f32>>(&self, r: &Ray, range: &T) -> Option<(&Node, Hit)> {
        if let Some((idx, hit)) = self.bvs[0].intersect(self, r, range) {
            Some((&self.nodes[idx], hit))
        } else {
            None
        }
    }

    fn build(bvs: &mut Vec<BvhNode>, nodes: &mut [Node], start: usize, end: usize) -> BvhNode {
        match end - start {
            2 => {
                let left = &nodes[start];
                let right = &nodes[start + 1];
                let aabb = left.aabb().union(&right.aabb());
                BvhNode {
                    left: BvhNodeVariant::Node(start),
                    right: BvhNodeVariant::Node(start + 1),
                    aabb,
                }
            }
            1 => {
                let left = &nodes[start];
                let aabb = left.aabb();
                BvhNode {
                    left: BvhNodeVariant::Node(start),
                    right: BvhNodeVariant::Empty,
                    aabb,
                }
            }
            _ => {
                let aabb = nodes[start..end]
                    .iter()
                    .fold(aabb::Aabb::EMPTY, |acc, e| acc.union(&e.aabb()));

                // find largest axis to sort by
                let bounds = aabb.interval.1 - aabb.interval.0;
                let max_dim = bounds.max_position();

                nodes[start..end].sort_by(|a, b| {
                    let a = a.aabb().interval.1[max_dim];
                    let b = b.aabb().interval.1[max_dim];
                    a.total_cmp(&b)
                });

                let mid = start + (end - start) / 2;

                let bv_left = Bvh::build(bvs, nodes, start, mid);
                bvs.push(bv_left);
                let left = bvs.len() - 1;

                let bv_right = Bvh::build(bvs, nodes, mid, end);
                bvs.push(bv_right);
                let right = bvs.len() - 1;

                BvhNode {
                    aabb,
                    left: BvhNodeVariant::Bv(left),
                    right: BvhNodeVariant::Bv(right),
                }
            }
        }
    }
}
