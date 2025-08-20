use std::rc::Rc;

use crate::core::{hittable::HittableList, vec3::Point3};
use crate::rendering::{background::Background, color::Color, camera::{Camera, get_camera_view}};
use crate::shapes::{
    material::{Lambertian, Metal},
    plane::Plane,
    sphere::Sphere,
};

// Scene 1: A scene with a sphere (ONLY a sphere - no other objects)
// Returns: (world, background, camera, brightness)
pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    // Scene 1 configuration
    let background = Background::default_bright();
    let camera_view = "front-right".to_string();
    let camera_zoom = 3.0;
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, -0.5, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // ONLY a sphere - reflective metal (smaller size)
    let sphere_material = Rc::new(Metal::new(Color::new(0.7, 0.3, 0.3), 0.1));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, 0.0), // Centered at origin
        0.5,                        // Smaller radius
        sphere_material,
    )));

    // Light source
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 3.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(2.0, 3.0, 2.0),
    //     0.3,
    //     light_material,
    // )));

    let camera = get_camera_view(&camera_view, aspect_ratio, camera_zoom);
    (world, background, camera, brightness)
}
