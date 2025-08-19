use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3}};
use crate::shapes::material::Material;

pub struct Quad {
    q: Point3,     // Starting corner
    u: Vec3,       // First side vector  
    v: Vec3,       // Second side vector
    mat: Rc<dyn Material>,
    normal: Vec3,  // Cached normal vector
}

impl Quad {
    pub fn new(q: Point3, u: Vec3, v: Vec3, m: Rc<dyn Material>) -> Quad {
        let normal = vec3::unit_vector(vec3::cross(u, v));
        Quad { q, u, v, mat: m, normal }
    }
}

impl Hittable for Quad {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Find ray-plane intersection
        let denom = vec3::dot(self.normal, r.direction());
        
        // Ray is parallel to plane
        if denom.abs() < 1e-8 {
            return false;
        }
        
        // Calculate intersection parameter t
        let t = vec3::dot(self.q - r.orgin(), self.normal) / denom;
        
        if t <= t_min || t >= t_max {
            return false;
        }
        
        // Find intersection point
        let p = r.at(t);
        
        // Check if point is inside quad using parametric coordinates
        // We need to solve: p - q = alpha * u + beta * v
        // where 0 <= alpha <= 1 and 0 <= beta <= 1
        
        let w = p - self.q;
        
        // Use cross products to solve the 2D system in 3D space
        let cross_wu = vec3::cross(w, self.u);
        let cross_vu = vec3::cross(self.v, self.u);
        let cross_wv = vec3::cross(w, self.v);
        let cross_uv = vec3::cross(self.u, self.v);
        
        // Calculate parametric coordinates
        let denom_u = vec3::dot(cross_vu, self.normal);
        let denom_v = vec3::dot(cross_uv, self.normal);
        
        if denom_u.abs() < 1e-8 || denom_v.abs() < 1e-8 {
            return false;
        }
        
        let alpha = vec3::dot(cross_wu, self.normal) / denom_u;
        let beta = vec3::dot(cross_wv, self.normal) / denom_v;
        
        // Check if point is within quad bounds
        if alpha < 0.0 || alpha > 1.0 || beta < 0.0 || beta > 1.0 {
            return false;
        }
        
        // Fill hit record
        rec.t = t;
        rec.p = p;
        rec.set_face_normal(r, self.normal);
        rec.mat = Some(self.mat.clone());
        true
    }
}