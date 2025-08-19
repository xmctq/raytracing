mod core;
mod rendering;
mod shapes;

use std::io;
use std::rc::Rc;

use core::{common, hittable::HittableList, ray::ray_color, vec3::Point3};
use rendering::{
    camera::{Camera, get_camera_view},
    color::{self, Color},
};
use shapes::{
    cube::Cube,
    cylinder::Cylinder,
    material::{Dielectric, Lambertian, Metal},
    plane::Plane,
    quad::Quad,
    sphere::Sphere,
};

fn main() {
    // Image
    const ASPECT_RATIO: f64 = 16.0 / 9.0;
    const IMAGE_WIDTH: i32 = 400;
    const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    const SAMPLES_PER_PIXEL: i32 = 20; // Number of rays per pixel for anti-aliasing.
    const MAX_DEPTH: i32 = 10; // Maximum number of bounces per ray (reflections, refractions).

    // World

    let world = scene_with_shapes();

    // Camera
    // Original configuration (commented out):
    // let lookfrom = Point3::new(3.0, 8.0, 0.0);
    // let lookat = Point3::new(0.0, 0.0, 0.0);
    // let vup = Point3::new(0.0, 0.0, -1.0); // Normal cases y = 1 but for top view z = -1 
    // let dist_to_focus = 10.0; // distance between camera and target
    // let aperture = 0.1; // big lens = more noticeable blur

    // let cam = Camera::new(
    //     lookfrom,
    //     lookat,
    //     vup,
    //     20.0,
    //     ASPECT_RATIO,
    //     aperture,
    //     dist_to_focus,
    // );

    // New camera configuration system - change to: "top", "bottom", "left", "right", "front", or "back"
    let cam = get_camera_view("top", ASPECT_RATIO);

    // Render
    print!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);

    for j in (0..IMAGE_HEIGHT).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..IMAGE_WIDTH {
            let mut pixel_color = Color::new(0.0, 0.0, 0.0);
            // Another loop for anti-aliasing - sample multiple rays per pixel
            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + common::random_double()) / (IMAGE_WIDTH - 1) as f64;
                let v = (j as f64 + common::random_double()) / (IMAGE_HEIGHT - 1) as f64;
                let r = cam.get_ray(u, v);

                pixel_color += ray_color(&r, &world, MAX_DEPTH);
            }
            color::write_color(&mut io::stdout(), pixel_color, SAMPLES_PER_PIXEL);
        }
    }
    eprint!("\nDone.\n");
}

// -------------------------------------------------------------------------------------------------------------------

fn scene1() -> HittableList {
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

fn scene_with_shapes() -> HittableList {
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
