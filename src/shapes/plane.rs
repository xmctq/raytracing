use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3, unit_vector}};
use crate::shapes::material::Material;

pub struct Plane {
    point: Point3,
    normal: Vec3,
    mat: Rc<dyn Material>,
}

impl Plane {
    pub fn new(point: Point3, normal: Vec3, m: Rc<dyn Material>) -> Plane {
        Plane {
            point,
            normal: unit_vector(normal),
            mat: m,
        }
    }
}

impl Hittable for Plane {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let denom = vec3::dot(self.normal, r.direction());
        
        if denom.abs() < 1e-8 {
            return false;
        }
        
        let t = vec3::dot(self.point - r.orgin(), self.normal) / denom;
        
        if t <= t_min || t >= t_max {
            return false;
        }
        
        rec.t = t;
        rec.p = r.at(t);
        rec.set_face_normal(r, self.normal);
        rec.mat = Some(self.mat.clone());
        true
    }
}