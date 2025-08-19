use std::rc::Rc;

use crate::core::{common, hittable::HittableList, vec3::Point3};
use crate::rendering::color::Color;
use crate::shapes::{
    cube::Cube,
    cylinder::Cylinder,
    material::{Dielectric, Emissive, Lambertian, Metal},
    plane::Plane,
    quad::Quad,
    sphere::Sphere,
};

// -------------------------------------------------------------------------------------------------------------------
// REQUIRED SCENES FOR PROJECT EVALUATION
// -------------------------------------------------------------------------------------------------------------------

// Scene 1: A scene with a sphere (ONLY a sphere - no other objects)
pub fn scene1() -> HittableList {
    let mut world = HittableList::new();

    // Ground plane 
    // let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    // world.add(Box::new(Plane::new(
    //     Point3::new(0.0, -0.5, 0.0),
    //     Point3::new(0.0, 1.0, 0.0),
    //     ground_material,
    // )));

    // ONLY a sphere - reflective metal (smaller size)
    let sphere_material = Rc::new(Metal::new(Color::new(0.7, 0.3, 0.3), 0.1));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 0.0, 0.0), // Centered at origin
        0.5, // Smaller radius
        sphere_material,
    )));

    // Light source
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 3.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(2.0, 3.0, 2.0),
    //     0.3,
    //     light_material,
    // )));

    world
}

// Scene 2: A scene with a flat plane and a cube with lower brightness
pub fn scene2() -> HittableList {
    let mut world = HittableList::new();

    // Ground plane
    let ground_material = Rc::new(Lambertian::new(Color::new(0.6, 0.6, 0.6)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Cube - proper size and position
    let cube_material = Rc::new(Lambertian::new(Color::new(0.7, 0.2, 0.2)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(0.0, 0.5, 0.0), // Centered on ground plane
        1.0, // Standard size
        cube_material,
    )));

    // Additional light source 
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 2.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(1.0, 3.0, 1.0),
    //     0.3,
    //     light_material,
    // )));

    world
}

// Scene 3: A scene with all objects (cube, sphere, cylinder, flat plane)
pub fn scene3() -> HittableList {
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
        Point3::new(-2.0, 0.5, 0.0), // Left side
        1.0, // Standard size
        cube_material,
    )));

    // Green cylinder - reasonable size
    let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.1));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, 0.0), // Center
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
    let quad_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.9)));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),  // Q: starting corner (bottom-left)
        Point3::new(6.0, 0.0, 0.0),    // u: horizontal side vector (6 units wide)
        Point3::new(0.0, 4.0, 0.0),    // v: vertical side vector (4 units tall)
        quad_material,
    )));

    // Light source
    // let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 3.0));
    // world.add(Box::new(Sphere::new(
    //     Point3::new(0.0, 4.0, 2.0),
    //     0.5,
    //     light_material,
    // )));

    world
}

// Scene 4: Same as scene 3 but with different camera position
pub fn scene4() -> HittableList {
    // Same scene as scene_all_objects, but will be rendered with different camera
    scene3()
}

// -------------------------------------------------------------------------------------------------------------------
// DEVELOPMENT/TESTING SCENES
// -------------------------------------------------------------------------------------------------------------------

// The original complex scene for testing
pub fn scene_complex() -> HittableList {
    let mut world = HittableList::new();

    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = common::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * common::random_double(),
                0.2,
                b as f64 + 0.9 * common::random_double(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Rc::new(Lambertian::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = common::random_double_range(0.0, 0.5);
                    let sphere_material = Rc::new(Metal::new(albedo, fuzz));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else {
                    // Glass
                    let sphere_material = Rc::new(Dielectric::new(1.5));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                }
            }
        }
    }

    let material1 = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));

    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));

    let material3 = Rc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Box::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));

    world
}

// Additional Scenes

pub fn scene_from_tutorial() -> HittableList {
    let mut world = HittableList::new();

    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, -1000.0, 0.0),
        1000.0,
        ground_material,
    )));

    for a in -11..11 {
        for b in -11..11 {
            let choose_mat = common::random_double();
            let center = Point3::new(
                a as f64 + 0.9 * common::random_double(),
                0.2,
                b as f64 + 0.9 * common::random_double(),
            );

            if (center - Point3::new(4.0, 0.2, 0.0)).length() > 0.9 {
                if choose_mat < 0.8 {
                    // Diffuse
                    let albedo = Color::random() * Color::random();
                    let sphere_material = Rc::new(Lambertian::new(albedo));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else if choose_mat < 0.95 {
                    // Metal
                    let albedo = Color::random_range(0.5, 1.0);
                    let fuzz = common::random_double_range(0.0, 0.5);
                    let sphere_material = Rc::new(Metal::new(albedo, fuzz));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                } else {
                    // Glass
                    let sphere_material = Rc::new(Dielectric::new(1.5));
                    world.add(Box::new(Sphere::new(center, 0.2, sphere_material)));
                }
            }
        }
    }

    let material1 = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 1.0, 0.0),
        1.0,
        material1,
    )));

    let material2 = Rc::new(Lambertian::new(Color::new(0.4, 0.2, 0.1)));
    world.add(Box::new(Sphere::new(
        Point3::new(-4.0, 1.0, 0.0),
        1.0,
        material2,
    )));

    let material3 = Rc::new(Metal::new(Color::new(0.7, 0.6, 0.5), 0.0));
    world.add(Box::new(Sphere::new(
        Point3::new(4.0, 1.0, 0.0),
        1.0,
        material3,
    )));

    world
}

pub fn scene_with_shapes() -> HittableList {
    let mut world = HittableList::new();

    // Ground plane
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Red cube
    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.0),
        1.0,
        cube_material,
    )));

    // Green cylinder
    let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.1));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, 0.0),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Blue sphere
    let sphere_material = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Light source - bright white sphere above the scene
    let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 3.0));
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 4.0, 2.0),
        0.5,
        light_material,
    )));

    // Back wall
    // let wall_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.9)));
    // world.add(Box::new(Plane::new(
    //     Point3::new(0.0, 0.0, -3.0),
    //     Point3::new(0.0, 0.0, 1.0),
    //     wall_material,
    // )));

    // Small test quad (back wall)
    let quad_material = Rc::new(Lambertian::new(Color::new(0.8, 0.4, 0.9)));
    world.add(Box::new(Quad::new(
        Point3::new(-1.5, 0.5, -2.0),  // Q: starting corner
        Point3::new(3.0, 0.0, 0.0),    // u: horizontal side vector (3 units wide)
        Point3::new(0.0, 2.0, 0.0),    // v: vertical side vector (2 units tall)
        quad_material,
    )));

    world
}
