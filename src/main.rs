mod core;
mod rendering;
mod scenes;
mod shapes;

use std::io;

use crate::core::vec3::Point3;
use crate::rendering::camera::Camera;
use core::ray::ray_color;
use rendering::{
    camera::get_camera_view,
    color::{self},
};
use scenes::*;

fn main() {
    // Image
    // HIGH QUALITY SETTINGS - Final 800x600 images for project submission
    const IMAGE_WIDTH: i32 = 800;
    const IMAGE_HEIGHT: i32 = 600;
    const ASPECT_RATIO: f64 = IMAGE_WIDTH as f64 / IMAGE_HEIGHT as f64; // 800x600 = 4:3 ratio 
    const SAMPLES_PER_PIXEL: i32 = 100; // Higher anti-aliasing for smooth edges
    const MAX_DEPTH: i32 = 25; // Deep reflection/refraction bounces

    // TESTING SETTINGS (faster rendering)
    // const ASPECT_RATIO: f64 = 16.0 / 9.0;
    // const IMAGE_WIDTH: i32 = 400;
    // const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    // const SAMPLES_PER_PIXEL: i32 = 50; // Higher anti-aliasing for smooth edges
    // const MAX_DEPTH: i32 = 10; // Deep reflection/refraction bounces

    // Less than 1.0 = darker image / More than 1.0 = brighter image
    const BRIGHTNESS: f64 = 1.0; // Normal brightness for scene 3

    let world = scene3(); // Scene 3: All objects together 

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

    // New camera configuration system 
    // Available views: "top", "bottom", "left", "right", "front", "back", "front-left", "front-right", "back-left", "back-right"
    let zoom = 0.5; // Bigger = zoom in / Smaller = zoom out
    let cam = get_camera_view("front-right", ASPECT_RATIO, zoom);

    // Render
    print!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);

    for j in (0..IMAGE_HEIGHT).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..IMAGE_WIDTH {
            let mut pixel_color = rendering::color::Color::new(0.0, 0.0, 0.0);
            // Another loop for anti-aliasing - sample multiple rays per pixel
            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + core::common::random_double()) / (IMAGE_WIDTH - 1) as f64;
                let v = (j as f64 + core::common::random_double()) / (IMAGE_HEIGHT - 1) as f64;
                let r = cam.get_ray(u, v);

                pixel_color += ray_color(&r, &world, MAX_DEPTH);
            }
            color::write_color(
                &mut io::stdout(),
                pixel_color,
                SAMPLES_PER_PIXEL,
                BRIGHTNESS,
            );
        }
    }
    eprint!("\nDone.\n");
}
