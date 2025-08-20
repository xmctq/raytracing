use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3}};
use crate::shapes::material::Material;

/// A quadrilateral (four-sided polygon) in 3D space
/// 
/// Defined by a corner point and two vectors representing the sides.
/// Forms a parallelogram: vertices are q, q+u, q+u+v, q+v
pub struct Quad {
    q: Point3,     // Starting corner point
    u: Vec3,       // First side vector (from q to adjacent corner)
    v: Vec3,       // Second side vector (from q to other adjacent corner)
    mat: Rc<dyn Material>,  // Material for rendering
    normal: Vec3,  // Cached normal vector (perpendicular to quad surface)
}

impl Quad {
    /// Creates a new quadrilateral from corner point and two side vectors
    /// The normal vector is computed as the cross product of u and v
    pub fn new(q: Point3, u: Vec3, v: Vec3, m: Rc<dyn Material>) -> Quad {
        let normal = vec3::unit_vector(vec3::cross(u, v));  // Right-hand rule normal
        Quad { q, u, v, mat: m, normal }
    }
}

impl Hittable for Quad {
    /// Ray-quadrilateral intersection using parametric coordinates
    /// 
    /// First finds ray-plane intersection, then checks if the point
    /// lies within the quadrilateral bounds using barycentric coordinates.
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Step 1: Find ray-plane intersection (same as infinite plane)
        let denom = vec3::dot(self.normal, r.direction());
        
        // Check if ray is parallel to quad plane
        if denom.abs() < 1e-8 {
            return false;  // No intersection
        }
        
        // Calculate intersection parameter t
        let t = vec3::dot(self.q - r.orgin(), self.normal) / denom;
        
        if t <= t_min || t >= t_max {
            return false;  // Hit is outside valid range
        }
        
        // Find intersection point in 3D space
        let p = r.at(t);
        
        // Step 2: Check if intersection point is inside the quadrilateral
        // Solve: p - q = alpha * u + beta * v
        // where 0 ≤ alpha ≤ 1 and 0 ≤ beta ≤ 1 for point inside quad
        
        let w = p - self.q;  // Vector from quad corner to intersection point
        
        // Use cross products to solve the 2D parametric system in 3D space
        let cross_wu = vec3::cross(w, self.u);
        let cross_vu = vec3::cross(self.v, self.u);
        let cross_wv = vec3::cross(w, self.v);
        let cross_uv = vec3::cross(self.u, self.v);
        
        // Calculate denominators for parametric coordinates
        let denom_u = vec3::dot(cross_vu, self.normal);
        let denom_v = vec3::dot(cross_uv, self.normal);
        
        if denom_u.abs() < 1e-8 || denom_v.abs() < 1e-8 {
            return false;  // Degenerate case
        }
        
        // Calculate parametric coordinates (alpha, beta)
        let alpha = vec3::dot(cross_wu, self.normal) / denom_u;
        let beta = vec3::dot(cross_wv, self.normal) / denom_v;
        
        // Check if point is within quadrilateral bounds
        if alpha < 0.0 || alpha > 1.0 || beta < 0.0 || beta > 1.0 {
            return false;  // Point is outside quad
        }
        
        // Fill hit record with intersection details
        rec.t = t;
        rec.p = p;
        rec.set_face_normal(r, self.normal);
        rec.mat = Some(self.mat.clone());
        true  // Successful hit
    }
}