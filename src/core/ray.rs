use crate::rendering::{color::Color, background::Background};
use crate::core::{vec3::{Point3, Vec3, self as vec3}, hittable::{Hittable, HitRecord}, common};
 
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

pub fn ray_color(r: &Ray, world: &dyn Hittable, depth: i32, background: &Background) -> Color {
    // If we've exceeded the ray bounce limit, no more light is gathered
    if depth <= 0 {
        return Color::new(0.0, 0.0, 0.0);
    }

    let mut rec = HitRecord::new();

    // The 0.001 fix an issue - Shadow acne happens because when a reflected ray starts exactly on the surface of an object, floating-point errors can make it think it immediately hits the same surface again. This causes tiny dark artifacts ("acne") in the shadows.
    if world.hit(r, 0.001, common::INFINITY, &mut rec) {
        let material = rec.mat.as_ref().unwrap();
        
        // Check if material emits light
        let emitted = material.emitted();
        
        let mut attenuation = Color::default();
        let mut scattered = Ray::default();
        if material.scatter(r, &rec, &mut attenuation, &mut scattered) {
            return emitted + attenuation * ray_color(&scattered, world, depth - 1, background);
        }
        return emitted; // If it doesn't scatter, just return emitted light
    }
    // Use configurable background
    background.get_color(r.direction())
}