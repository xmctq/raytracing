use std::rc::Rc;

use crate::core::{hittable::{HitRecord, Hittable}, ray::Ray, vec3::{Point3, Vec3}};
use crate::shapes::material::Material;

pub struct Cube {
    min: Point3,
    max: Point3,
    mat: Rc<dyn Material>,
}

impl Cube {
    pub fn new(min: Point3, max: Point3, m: Rc<dyn Material>) -> Cube {
        Cube { min, max, mat: m }
    }
    
    pub fn from_center_size(center: Point3, size: f64, m: Rc<dyn Material>) -> Cube {
        let half_size = size / 2.0;
        let min = center - Vec3::new(half_size, half_size, half_size);
        let max = center + Vec3::new(half_size, half_size, half_size);
        Cube { min, max, mat: m }
    }
}

impl Hittable for Cube {
    fn hit(&self, r: &Ray, t_min: f64, t_max: f64, rec: &mut HitRecord) -> bool {
        let mut t_near = t_min;
        let mut t_far = t_max;
        let mut hit_normal = Vec3::new(0.0, 0.0, 0.0);
        let mut is_front_face = true;
        
        for axis in 0..3 {
            let origin_component = r.orgin()[axis];
            let direction_component = r.direction()[axis];
            let min_component = self.min[axis];
            let max_component = self.max[axis];
            
            if direction_component.abs() < 1e-8 {
                if origin_component < min_component || origin_component > max_component {
                    return false;
                }
            } else {
                let inv_dir = 1.0 / direction_component;
                let mut t0 = (min_component - origin_component) * inv_dir;
                let mut t1 = (max_component - origin_component) * inv_dir;
                
                if t0 > t1 {
                    std::mem::swap(&mut t0, &mut t1);
                }
                
                if t0 > t_near {
                    t_near = t0;
                    hit_normal = Vec3::new(0.0, 0.0, 0.0);
                    hit_normal[axis] = if direction_component > 0.0 { -1.0 } else { 1.0 };
                    is_front_face = direction_component < 0.0;
                }
                
                if t1 < t_far {
                    t_far = t1;
                }
                
                if t_near > t_far {
                    return false;
                }
            }
        }
        
        if t_near <= t_min || t_near >= t_max {
            return false;
        }
        
        rec.t = t_near;
        rec.p = r.at(t_near);
        rec.normal = if is_front_face { hit_normal } else { -hit_normal };
        rec.front_face = is_front_face;
        rec.mat = Some(self.mat.clone());
        true
    }
}