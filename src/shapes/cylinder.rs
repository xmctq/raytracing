use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3, unit_vector}};
use crate::shapes::material::Material;

/// A cylinder shape in 3D space
/// 
/// Represents a finite cylinder with circular caps on both ends.
/// Defined by center point, radius, height, and axis direction.
pub struct Cylinder {
    center: Point3,  // Center point of the cylinder
    radius: f64,     // Radius of the circular cross-section
    height: f64,     // Height along the axis direction
    axis: Vec3,      // Unit vector defining the cylinder's axis direction
    mat: Rc<dyn Material>,  // Material for rendering
}

impl Cylinder {
    /// Creates a new cylinder with arbitrary axis direction
    pub fn new(center: Point3, radius: f64, height: f64, axis: Vec3, m: Rc<dyn Material>) -> Cylinder {
        Cylinder {
            center,
            radius,
            height,
            axis: unit_vector(axis),  // Normalize axis to unit vector
            mat: m,
        }
    }
    
    /// Creates a new cylinder aligned with the Y-axis (vertical)
    /// Convenience constructor for the most common orientation
    pub fn new_y_axis(center: Point3, radius: f64, height: f64, m: Rc<dyn Material>) -> Cylinder {
        Cylinder::new(center, radius, height, Vec3::new(0.0, 1.0, 0.0), m)
    }
}

impl Hittable for Cylinder {
    /// Ray-cylinder intersection for curved surface and both end caps
    /// 
    /// Tests three parts: curved cylindrical surface, top cap, and bottom cap.
    /// Returns the closest valid intersection.
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut closest_t = t_max;  // Track closest intersection
        let mut hit_found = false;  // Whether any intersection found
        let mut temp_rec = HitRecord::new();  // Temporary record for comparisons
        
        // Test intersection with curved cylindrical surface
        let oc = r.orgin() - self.center;
        // Project ray direction onto plane perpendicular to cylinder axis
        let ray_dir_perp = r.direction() - vec3::dot(r.direction(), self.axis) * self.axis;
        // Project origin-to-center vector onto same plane
        let oc_perp = oc - vec3::dot(oc, self.axis) * self.axis;
        
        // Solve quadratic equation for intersection with infinite cylinder
        let a = ray_dir_perp.length_squared();
        let half_b = vec3::dot(oc_perp, ray_dir_perp);
        let c = oc_perp.length_squared() - self.radius * self.radius;
        
        let discriminant = half_b * half_b - a * c;
        if discriminant >= 0.0 {  // Ray intersects infinite cylinder
            let sqrt_d = f64::sqrt(discriminant);
            
            let mut root = (-half_b - sqrt_d) / a;
            if root <= t_min || closest_t <= root {
                root = (-half_b + sqrt_d) / a;
            }
            
            if root > t_min && root < closest_t {
                let hit_point = r.at(root);
                // Check if hit point is within cylinder height bounds
                let height_along_axis = vec3::dot(hit_point - self.center, self.axis);
                
                if height_along_axis >= -self.height / 2.0 && height_along_axis <= self.height / 2.0 {
                    temp_rec.t = root;
                    temp_rec.p = hit_point;
                    
                    // Calculate normal vector for curved surface
                    let center_to_hit = temp_rec.p - self.center;
                    let radial_component = center_to_hit - vec3::dot(center_to_hit, self.axis) * self.axis;
                    let outward_normal = unit_vector(radial_component);
                    
                    temp_rec.set_face_normal(r, outward_normal);
                    temp_rec.mat = Some(self.mat.clone());
                    
                    closest_t = root;
                    hit_found = true;
                    *rec = temp_rec.clone();
                }
            }
        }
        
        // Test intersection with top circular cap
        let top_center = self.center + self.axis * (self.height / 2.0);
        let denom = vec3::dot(r.direction(), self.axis);
        if denom.abs() > 1e-8 {
            let t = vec3::dot(top_center - r.orgin(), self.axis) / denom;
            if t > t_min && t < closest_t {
                let hit_point = r.at(t);
                // Check if hit point is within the circular cap
                let distance_from_axis = (hit_point - top_center).length();
                if distance_from_axis <= self.radius {
                    temp_rec.t = t;
                    temp_rec.p = hit_point;
                    temp_rec.set_face_normal(r, self.axis);
                    temp_rec.mat = Some(self.mat.clone());
                    
                    closest_t = t;
                    hit_found = true;
                    *rec = temp_rec.clone();
                }
            }
        }
        
        // Test intersection with bottom circular cap
        let bottom_center = self.center - self.axis * (self.height / 2.0);
        let denom = vec3::dot(r.direction(), -self.axis);
        if denom.abs() > 1e-8 {
            let t = vec3::dot(bottom_center - r.orgin(), -self.axis) / denom;
            if t > t_min && t < closest_t {
                let hit_point = r.at(t);
                let distance_from_axis = (hit_point - bottom_center).length();
                if distance_from_axis <= self.radius {
                    temp_rec.t = t;
                    temp_rec.p = hit_point;
                    temp_rec.set_face_normal(r, -self.axis);
                    temp_rec.mat = Some(self.mat.clone());
                    
                    hit_found = true;
                    *rec = temp_rec.clone();
                }
            }
        }
        
        hit_found
    }
}