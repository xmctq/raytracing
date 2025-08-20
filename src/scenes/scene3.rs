use std::rc::Rc;

use crate::core::{hittable::HittableList, vec3::{Point3, Vec3}};
use crate::rendering::{color::Color, background::Background, camera::Camera};
use crate::shapes::{
    cube::Cube,
    cylinder::Cylinder,
    material::{Dielectric, Lambertian, Metal},
    plane::Plane,
    quad::Quad,
    sphere::Sphere,
};

// Scene 3: A scene with all objects (cube, sphere, cylinder, flat plane)
// Returns: (world, background, camera, brightness)
pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {

    // Scene 3 configuration
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8), // Blue sky
        Color::new(0.8, 0.9, 1.0), // Light blue horizon
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Red cube - reasonable size
    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2), // Left side
        1.0, // Standard size
        cube_material,
    )));

    // Green cylinder - reasonable size
    let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.1));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5), // Center
        0.5, // Radius
        2.0, // Height
        cylinder_material,
    )));

    // Blue sphere (glass) - reasonable size
    let sphere_material = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0), // Right side
        1.0, // Standard radius
        sphere_material,
    )));

    // Background quad behind the objects
    // let quad_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.9)));
    // world.add(Box::new(Quad::new(
    //     Point3::new(-3.0, 0.0, -2.5),  // Q: starting corner (bottom-left)
    //     Point3::new(6.0, 0.0, 0.0),    // u: horizontal side vector (6 units wide)
    //     Point3::new(0.0, 4.0, 0.0),    // v: vertical side vector (4 units tall)
    //     quad_material,
    // )));

    // Light source
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 3.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(0.0, 4.0, 2.0),
    //     0.5,
    //     light_material,
    // )));
    
    // Custom camera: 

    let lookfrom = Point3::new(-1.0, 2.5, 6.0); // Elevated front-left position
    let lookat = Point3::new(0.0, 0.8, 0.2);    // Look slightly above center
    let vup = Vec3::new(0.0, 1.0, 0.0);         // Standard up
    let vfov = 50.0;                             // Moderate field of view
    let aperture = 0.0;                         // Sharp focus
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);
    

    (world, background, camera, brightness)
}