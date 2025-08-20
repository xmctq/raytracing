use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3, unit_vector}};
use crate::shapes::material::Material;

/// An infinite plane in 3D space
/// 
/// Defined by a point on the plane and a normal vector.
/// Represents flat surfaces like floors, walls, or mirrors.
pub struct Plane {
    point: Point3,   // Any point that lies on the plane
    normal: Vec3,    // Unit vector perpendicular to the plane surface
    mat: Rc<dyn Material>,  // Material for rendering the plane
}

impl Plane {
    /// Creates a new plane from a point and normal vector
    /// The normal vector is automatically normalized to unit length
    pub fn new(point: Point3, normal: Vec3, m: Rc<dyn Material>) -> Plane {
        Plane {
            point,
            normal: unit_vector(normal),  // Ensure normal is unit length
            mat: m,
        }
    }
}

impl Hittable for Plane {
    /// Ray-plane intersection using the plane equation
    /// 
    /// Uses the formula: t = (plane_point - ray_origin) · normal / (ray_direction · normal)
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        // Check if ray is parallel to plane (denominator ≈ 0)
        let denom = vec3::dot(self.normal, r.direction());
        
        if denom.abs() < 1e-8 {
            return false;  // Ray is parallel to plane, no intersection
        }
        
        // Calculate intersection parameter t
        let t = vec3::dot(self.point - r.orgin(), self.normal) / denom;
        
        // Check if intersection is within valid range
        if t <= t_min || t >= t_max {
            return false;  // Hit is too close or too far
        }
        
        // Fill hit record with intersection details
        rec.t = t;  // Distance to intersection
        rec.p = r.at(t);  // Hit point in 3D space
        rec.set_face_normal(r, self.normal);  // Determine front/back face
        rec.mat = Some(self.mat.clone());  // Material for shading
        true  // Successful hit
    }
}