use crate::vec3::{Point3, Vec3};
 
#[derive(Default)]
pub struct Ray {
    org: Point3,
    dir: Vec3,
}
 
impl Ray {
    pub fn new(orgin: Point3, direction: Vec3) -> Ray {
        Ray {
            org: orgin,
            dir: direction,
        }
    }
 
    pub fn orgin(&self) -> Point3 {
        self.org
    }
 
    pub fn direction(&self) -> Vec3 {
        self.dir
    }
 
    pub fn at(&self, t: f64) -> Point3 {
        self.org + t * self.dir
    }
}