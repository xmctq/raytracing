use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3}};
use crate::shapes::material::Material;

/// A sphere shape in 3D space
/// 
/// Represents a perfect sphere defined by its center point and radius.
/// Used for rendering round objects like balls, planets, or bubbles.
pub struct Sphere {
    center: Point3,  // The center point of the sphere in 3D space
    radius: f64,     // The radius of the sphere (distance from center to surface)
    mat: Rc<dyn Material>,  // Shared reference to the material (how it reflects/absorbs light)
}
 
impl Sphere {
    /// Creates a new sphere with given center, radius, and material
    pub fn new(cen: Point3, r: f64, m: Rc<dyn Material>) -> Sphere {
        Sphere {
            center: cen,
            radius: r,
            mat: m,
        }
    }
}
 
impl Hittable for Sphere {
    /// Determines if a ray hits this sphere and calculates hit details
    /// 
    /// Uses the quadratic formula to solve the ray-sphere intersection equation:
    /// (ray_origin + t*ray_direction - sphere_center)² = radius²
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Vector from ray origin to sphere center
        let oc = r.orgin() - self.center;
        // Coefficients for quadratic equation: at² + 2bt + c = 0
        let a = r.direction().length_squared();  // a = |d|²
        let half_b = vec3::dot(oc, r.direction());  // b = oc·d (using half_b optimization)
        let c = oc.length_squared() - self.radius * self.radius;  // c = |oc|² - r²
        
        // Discriminant determines if ray hits sphere (>0 = hit, <0 = miss, =0 barely hits)
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return false;
        }
 
        let sqrt_d = f64::sqrt(discriminant);
 
        // Find the nearest valid intersection point
        // Try the closer intersection first (-sqrt_d)
        let mut root = (-half_b - sqrt_d) / a;
        if root <= t_min || t_max <= root {
            // If closer point is invalid, try the farther one (+sqrt_d)
            root = (-half_b + sqrt_d) / a;
            if root <= t_min || t_max <= root {
                return false;  // Both intersections are outside valid range
            }
        }
 
        // Fill in the hit record with intersection details
        rec.t = root;  // Distance along ray to hit point
        rec.p = r.at(rec.t);  // Actual hit point in 3D space
        
        // Calculate normal vector (points outward from sphere surface)
        let outward_normal = (rec.p - self.center) / self.radius;
        rec.set_face_normal(r, outward_normal);  // Determine if ray hits front or back face
        rec.mat = Some(self.mat.clone());  // Copy material reference for shading
        
        true  // Successful hit
    }
}