use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{self, Point3, Vec3, unit_vector}};
use crate::shapes::material::Material;

pub struct Cylinder {
    center: Point3,
    radius: f64,
    height: f64,
    axis: Vec3,
    mat: Rc<dyn Material>,
}

impl Cylinder {
    pub fn new(center: Point3, radius: f64, height: f64, axis: Vec3, m: Rc<dyn Material>) -> Cylinder {
        Cylinder {
            center,
            radius,
            height,
            axis: unit_vector(axis),
            mat: m,
        }
    }
    
    pub fn new_y_axis(center: Point3, radius: f64, height: f64, m: Rc<dyn Material>) -> Cylinder {
        Cylinder::new(center, radius, height, Vec3::new(0.0, 1.0, 0.0), m)
    }
}

impl Hittable for Cylinder {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut closest_t = t_max;
        let mut hit_found = false;
        let mut temp_rec = HitRecord::new();
        
        // Check curved surface
        let oc = r.orgin() - self.center;
        let ray_dir_perp = r.direction() - vec3::dot(r.direction(), self.axis) * self.axis;
        let oc_perp = oc - vec3::dot(oc, self.axis) * self.axis;
        
        let a = ray_dir_perp.length_squared();
        let half_b = vec3::dot(oc_perp, ray_dir_perp);
        let c = oc_perp.length_squared() - self.radius * self.radius;
        
        let discriminant = half_b * half_b - a * c;
        if discriminant >= 0.0 {
            let sqrt_d = f64::sqrt(discriminant);
            
            let mut root = (-half_b - sqrt_d) / a;
            if root <= t_min || closest_t <= root {
                root = (-half_b + sqrt_d) / a;
            }
            
            if root > t_min && root < closest_t {
                let hit_point = r.at(root);
                let height_along_axis = vec3::dot(hit_point - self.center, self.axis);
                
                if height_along_axis >= -self.height / 2.0 && height_along_axis <= self.height / 2.0 {
                    temp_rec.t = root;
                    temp_rec.p = hit_point;
                    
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
        
        // Check top cap
        let top_center = self.center + self.axis * (self.height / 2.0);
        let denom = vec3::dot(r.direction(), self.axis);
        if denom.abs() > 1e-8 {
            let t = vec3::dot(top_center - r.orgin(), self.axis) / denom;
            if t > t_min && t < closest_t {
                let hit_point = r.at(t);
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
        
        // Check bottom cap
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