use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{Point3, Vec3}};
use crate::shapes::material::Material;

/// An axis-aligned bounding box (AABB) or cube shape in 3D space
/// 
/// Represents a rectangular box whose faces are parallel to the coordinate axes.
/// Defined by its minimum and maximum corner points.
pub struct Cube {
    min: Point3,     // Minimum corner (x_min, y_min, z_min) - bottom-left-back
    max: Point3,     // Maximum corner (x_max, y_max, z_max) - top-right-front  
    mat: Rc<dyn Material>,  // Shared reference to material for rendering
}

impl Cube {
    /// Creates a new cube from minimum and maximum corner points
    pub fn new(min: Point3, max: Point3, m: Rc<dyn Material>) -> Cube {
        Cube { min, max, mat: m }
    }
    
    /// Creates a new cube from its center point and size (length of each edge)
    /// Convenience constructor for creating symmetric cubes
    pub fn from_center_size(center: Point3, size: f64, m: Rc<dyn Material>) -> Cube {
        let half_size = size / 2.0;
        let min = center - Vec3::new(half_size, half_size, half_size);
        let max = center + Vec3::new(half_size, half_size, half_size);
        Cube { min, max, mat: m }
    }
}

impl Hittable for Cube {
    /// Ray-cube intersection using the slab method
    /// 
    /// Tests intersection with each pair of parallel faces (slabs).
    /// The cube is the intersection of three slabs (x, y, z).
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Track the intervals where ray is inside the cube
        let mut t_near = t_min;  // Where ray enters the cube
        let mut t_far = t_max;   // Where ray exits the cube
        let mut hit_normal = Vec3::new(0.0, 0.0, 0.0);  // Normal at hit point
        let mut is_front_face = true;  // Whether ray hits front face
        
        // Test each axis (x=0, y=1, z=2) for slab intersection - A cube is 3 pairs of parallel planes (slabs). The ray must be inside all 3 slabs simultaneously to hit the cube.
        for axis in 0..3 {
            // Get ray and cube components for this axis
            let origin_component = r.orgin()[axis];
            let direction_component = r.direction()[axis];
            let min_component = self.min[axis];
            let max_component = self.max[axis];
            
            // Handle rays parallel to cube faces (direction ≈ 0)
            if direction_component.abs() < 1e-8 {  // Very small number (1 × 10⁻⁸)
                // Ray is parallel to this slab - check if it's inside
                if origin_component < min_component || origin_component > max_component {
                    return false;  // Ray origin is outside slab, can never intersect
                }
            } else {
                // Calculate where ray intersects the slab boundaries
                let inv_dir = 1.0 / direction_component;
                let mut t0 = (min_component - origin_component) * inv_dir;  // Near intersection
                let mut t1 = (max_component - origin_component) * inv_dir;  // Far intersection
                
                // Ensure t0 <= t1 (swap if ray direction is negative)
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                
                // Update entry point if this slab constrains it more
                if t0 > t_near {
                    t_near = t0;
                    // Calculate normal for the face we're hitting
                    hit_normal = Vec3::new(0.0, 0.0, 0.0);
                    hit_normal[axis] = if direction_component > 0.0 { -1.0 } else { 1.0 };
                    is_front_face = direction_component < 0.0;
                }
                
                // Update exit point if this slab constrains it more  
                if t1 < t_far {
                    t_far = t1;
                }
                
                // Check if ray interval is still valid
                if t_near > t_far {
                    return false;  // Ray misses the cube
                }
            }
        }
        
        // Check if intersection is within valid range
        if t_near <= t_min || t_near >= t_max {
            return false;  // Hit is too close or too far
        }
        
        // Fill hit record with intersection details
        rec.t = t_near;  // Distance to intersection
        rec.p = r.at(t_near);  // Hit point in 3D space
        rec.normal = if is_front_face { hit_normal } else { -hit_normal };
        rec.front_face = is_front_face;
        rec.mat = Some(self.mat.clone());  // Material for shading
        true  // Successful hit
    }
}