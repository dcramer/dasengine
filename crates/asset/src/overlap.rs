//! Faces that compete for the same pixels. Use the geometric normal, even where paint smooths a corner.

use crate::{POINT_BYTES, Packed, levels::corner};
use das_math::{DVec3, Vec3};

/// Metres. Allow for rounding when a model is packed.
const GAP: f32 = 0.001;

/// Two triangles of the finest mesh that cover the same patch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Overlap {
    /// Zero-based triangle numbers in the finest level.
    pub triangles: [usize; 2],
    /// A point inside the patch, in the same coordinates as the mesh.
    pub at: Vec3,
    /// Square metres.
    pub area: f32,
}

struct Face {
    index: usize,
    points: [Vec3; 3],
    low: Vec3,
    high: Vec3,
    normal: DVec3,
}

impl Packed {
    /// Finds same-facing, nearly parallel triangles within 1 mm of each other's plane.
    /// Only the finest level is checked. Sharing an edge or a point is fine.
    /// Results are ordered by area, largest first.
    pub fn coplanar_overlaps(&self) -> Vec<Overlap> {
        let points = self.points.as_chunks::<POINT_BYTES>().0;
        let order = match self.levels.first() {
            Some(level) => &self.order[level.first as usize..][..level.count as usize],
            None => &self.order,
        };
        let mut faces = Vec::with_capacity(order.len() / 3);
        let mut low = Vec3::from_array([f32::INFINITY; 3]);
        let mut high = -low;
        for (index, triangle) in order.as_chunks::<3>().0.iter().enumerate() {
            let [a, b, c] = triangle.map(|i| corner(&points[i as usize]).at);
            let Some(normal) = (b.wide() - a.wide()).cross(c.wide() - a.wide()).direction() else {
                continue;
            };
            let face = Face { index, points: [a, b, c], low: a.min(b).min(c), high: a.max(b).max(c), normal };
            low = low.min(face.low);
            high = high.max(face.high);
            faces.push(face);
        }

        // Sweep along the longest side. Stop as soon as all later boxes are out of reach.
        let span = high - low;
        let axis = if span.x >= span.y.max(span.z) {
            0
        } else if span.y >= span.z {
            1
        } else {
            2
        };
        let start = |face: &Face| face.low.to_array()[axis];
        faces.sort_by(|a, b| start(a).total_cmp(&start(b)));
        let mut found = Vec::new();
        for (i, a) in faces.iter().enumerate() {
            let end = a.high.to_array()[axis] + GAP;
            for b in &faces[i + 1..] {
                if start(b) > end {
                    break;
                }
                let gap = a.low.max(b.low) - a.high.min(b.high);
                if gap.x.max(gap.y).max(gap.z) <= GAP
                    && a.normal.dot(b.normal) > 0.99999
                    && a.near(b)
                    && b.near(a)
                    && let Some(patch) = a.intersection(b)
                {
                    found.push(patch);
                }
            }
        }
        found.sort_by(|a, b| b.area.total_cmp(&a.area));
        found
    }
}

impl Face {
    fn near(&self, other: &Self) -> bool {
        let origin = self.points[0].wide();
        other.points.iter().all(|p| (p.wide() - origin).dot(self.normal).abs() <= f64::from(GAP))
    }

    // Clip the other triangle against the three inward edge planes. The average of the vertices
    // lies inside the convex result, even when neither original triangle has a corner in the other.
    fn intersection(&self, other: &Self) -> Option<Overlap> {
        let mut polygon = Vec::from(other.points.map(Vec3::wide));
        let mut clipped = Vec::with_capacity(6);
        for i in 0..3 {
            let origin = self.points[i].wide();
            let inward = self.normal.cross(self.points[(i + 1) % 3].wide() - origin);
            let distance = |p: DVec3| (p - origin).dot(inward);
            let mut previous = *polygon.last()?;
            let mut before = distance(previous);
            for &p in &polygon {
                let here = distance(p);
                if before * here < 0.0 {
                    clipped.push(previous.blend(p, before / (before - here)));
                }
                if here >= 0.0 {
                    clipped.push(p);
                }
                (previous, before) = (p, here);
            }
            std::mem::swap(&mut polygon, &mut clipped);
            clipped.clear();
        }
        let first = *polygon.first()?;
        let twice_area =
            polygon.windows(2).map(|pair| (pair[0] - first).cross(pair[1] - first).length()).sum::<f64>();
        // Discard point and edge contacts, including roundoff from clipping.
        #[cfg(not(fault = "shared_edges_fight"))]
        if twice_area <= 2e-12 {
            return None;
        }
        let at = polygon.iter().fold(DVec3::ZERO, |sum, &p| sum + p) / polygon.len() as f64;
        let mut triangles = [self.index, other.index];
        triangles.sort();
        Some(Overlap { triangles, at: at.narrow(), area: (twice_area * 0.5) as f32 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Level, Paint, put_point};

    #[test]
    fn only_faces_with_a_common_patch_can_fight() {
        let (x, y, z) = (Vec3::X, Vec3::Y, Vec3::Z);
        let base = [Vec3::ZERO, x, y];
        let check = |second: [Vec3; 3]| {
            let mut mesh = Packed { order: (0..6).collect(), ..Packed::default() };
            for at in base.into_iter().chain(second) {
                put_point(&mut mesh.points, at, z, [0.0; 2], &Paint::default());
            }
            let found = mesh.coplanar_overlaps();
            mesh.order.extend([0, 1, 2]);
            mesh.levels =
                vec![Level { first: 0, count: 6, off: 0.0 }, Level { first: 6, count: 3, off: 0.1 }];
            assert_eq!(mesh.coplanar_overlaps(), found);
            found
        };
        let same = check(base);
        assert_eq!(same.len(), 1);
        assert_eq!(same[0].triangles, [0, 1]);
        assert_eq!(same[0].area, 0.5);
        let near = check(base.map(|p| p + x * 0.5 + z * 0.0009));
        assert_eq!(near.len(), 1);
        assert_eq!(near[0].area, 0.125);
        assert!(near[0].at.x > 0.5 && near[0].at.x + near[0].at.y < 1.0);
        assert!(check(base.map(|p| p + z * 0.002)).is_empty());
        assert!(check([x, x + y, y]).is_empty());
        assert!(check([x, x * 2.0, x + y]).is_empty());
        assert!(check([x, x + y, y].map(|p| p + x * 0.1)).is_empty());
        // A strip across the centre. Neither triangle has a vertex inside the other.
        let strip = [x * 0.25 - y, x * 0.5 - y, x * 0.25 + y * 2.0];
        assert_eq!(check(strip).len(), 1);
        assert!(check([Vec3::ZERO, y, x]).is_empty(), "back faces are culled");
        assert!(check([Vec3::ZERO, x, z]).is_empty());
        assert!(check([x; 3]).is_empty());
    }
}
