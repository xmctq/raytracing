use std::rc::Rc;

use crate::core::{hittable::HittableList, vec3::Point3};
use crate::rendering::{color::Color, background::Background, camera::{Camera, get_camera_view}};
use crate::shapes::{
    cube::Cube,
    material::Lambertian,
    plane::Plane,
};

// Scene 2: A scene with a flat plane and a cube with lower brightness
// Returns: (world, background, camera, brightness)
pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {

    // Scene 2 configuration
    let background = Background::default_dark(); // Dark background for strong shadows
    let camera_view = "front-right".to_string();
    let camera_zoom = 2.5;
    let brightness = 1.0;
    
    let mut world = HittableList::new();

    // Ground plane
    let ground_material = Rc::new(Lambertian::new(Color::new(0.6, 0.6, 0.6)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, -0.5, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Cube - proper size and position
    let cube_material = Rc::new(Lambertian::new(Color::new(0.7, 0.2, 0.2)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(0.0, 0.0, 0.0),
        0.8, // Standard size
        cube_material,
    )));

    // Additional light source 
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 2.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(1.0, 3.0, 1.0),
    //     0.3,
    //     light_material,
    // )));
    
    let camera = get_camera_view(&camera_view, aspect_ratio, camera_zoom);
    
    (world, background, camera, brightness)
}