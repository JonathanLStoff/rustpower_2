use super::covers::{subpart_box, BoundingBox, TOTAL_SUBPARTS};
use crate::core::spatial::Vector3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubpartRayHit {
    pub subpart_index: usize,
    pub distance: f64,
    pub hit_point: Vector3,
    pub box_bounds: BoundingBox,
}

pub fn raytrace_subparts(
    origin: Vector3,
    dir: Vector3,
    active_mask: u32,
    thicknesses: &[f64; TOTAL_SUBPARTS],
) -> Option<SubpartRayHit> {
    let mut closest_hit: Option<SubpartRayHit> = None;

    for (part, &th) in thicknesses.iter().enumerate().take(TOTAL_SUBPARTS) {
        if (active_mask & (1 << part)) == 0 {
            continue;
        }

        let bbox = subpart_box(part, th);

        if let Some(dist) = bbox.intersect_ray(origin, dir) {
            let hit_pt = Vector3::new(
                origin.x + dir.x * dist,
                origin.y + dir.y * dist,
                origin.z + dir.z * dist,
            );

            if closest_hit.is_none() || dist < closest_hit.unwrap().distance {
                closest_hit = Some(SubpartRayHit {
                    subpart_index: part,
                    distance: dist,
                    hit_point: hit_pt,
                    box_bounds: bbox,
                });
            }
        }
    }

    closest_hit
}

pub struct RenderHighlight;

impl RenderHighlight {

    pub fn wireframe_edges(bbox: &BoundingBox) -> Vec<[Vector3; 2]> {
        let (x1, y1, z1) = (bbox.min.x, bbox.min.y, bbox.min.z);
        let (x2, y2, z2) = (bbox.max.x, bbox.max.y, bbox.max.z);

        vec![

            [Vector3::new(x1, y1, z1), Vector3::new(x2, y1, z1)],
            [Vector3::new(x2, y1, z1), Vector3::new(x2, y1, z2)],
            [Vector3::new(x2, y1, z2), Vector3::new(x1, y1, z2)],
            [Vector3::new(x1, y1, z2), Vector3::new(x1, y1, z1)],

            [Vector3::new(x1, y2, z1), Vector3::new(x2, y2, z1)],
            [Vector3::new(x2, y2, z1), Vector3::new(x2, y2, z2)],
            [Vector3::new(x2, y2, z2), Vector3::new(x1, y2, z2)],
            [Vector3::new(x1, y2, z2), Vector3::new(x1, y2, z1)],

            [Vector3::new(x1, y1, z1), Vector3::new(x1, y2, z1)],
            [Vector3::new(x2, y1, z1), Vector3::new(x2, y2, z1)],
            [Vector3::new(x2, y1, z2), Vector3::new(x2, y2, z2)],
            [Vector3::new(x1, y1, z2), Vector3::new(x1, y2, z2)],
        ]
    }

    pub fn breaking_stage(progress: f32) -> u32 {
        let clamped = progress.clamp(0.0, 1.0);
        (clamped * 9.0).floor() as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_raytrace_hit_detection_on_face() {
        let mut thicknesses = [0.125; TOTAL_SUBPARTS];
        thicknesses[0] = 0.125;
        thicknesses[1] = 0.125;
        let active_mask = (1 << 0) | (1 << 1);

        let origin = Vector3::new(0.5, 2.0, 0.5);
        let dir = Vector3::new(0.0, -1.0, 0.0);

        let hit = raytrace_subparts(origin, dir, active_mask, &thicknesses);
        assert!(hit.is_some());
        let h = hit.unwrap();
        assert_eq!(h.subpart_index, 1);
        assert!((h.distance - 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_wireframe_edge_generation() {
        let bbox = BoundingBox::new(0.0, 0.0, 0.0, 1.0, 0.25, 1.0);
        let edges = RenderHighlight::wireframe_edges(&bbox);
        assert_eq!(edges.len(), 12);
    }

    #[test]
    fn test_breaking_stages() {
        assert_eq!(RenderHighlight::breaking_stage(0.0), 0);
        assert_eq!(RenderHighlight::breaking_stage(0.5), 4);
        assert_eq!(RenderHighlight::breaking_stage(1.0), 9);
    }
}
