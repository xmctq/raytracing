mod core;
mod rendering;
mod scenes;
mod shapes;

use std::io;

use crate::core::vec3::Point3;
use crate::rendering::camera::Camera;
use core::ray::ray_color;
use rendering::{
    background::Background,
    camera::get_camera_view,
    color::{self},
};
use scenes::*;

fn main() {
    // Image
    // HIGH QUALITY SETTINGS - Final 800x600 images for project submission - Raytracer shoots 240 million rays (800×600×500) through each pixel
    const IMAGE_WIDTH: i32 = 800;
    const IMAGE_HEIGHT: i32 = 600;
    const ASPECT_RATIO: f64 = IMAGE_WIDTH as f64 / IMAGE_HEIGHT as f64; // 800x600 = 4:3 ratio 
    const SAMPLES_PER_PIXEL: i32 = 500; // Higher anti-aliasing for smooth edges
    const MAX_DEPTH: i32 = 50; // Deep reflection/refraction bounces - How many reflection each ray can make    

    // TESTING SETTINGS (faster rendering)
    // const ASPECT_RATIO: f64 = 16.0 / 9.0;
    // const IMAGE_WIDTH: i32 = 400;
    // const IMAGE_HEIGHT: i32 = (IMAGE_WIDTH as f64 / ASPECT_RATIO) as i32;
    // const SAMPLES_PER_PIXEL: i32 = 50; // Higher anti-aliasing for smooth edges
    // const MAX_DEPTH: i32 = 10; // Deep reflection/refraction bounces

    // Get scene configuration (world, background, camera, brightness)
    let (world, background, cam, brightness) = scene4(ASPECT_RATIO);

    // Render
    print!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT);

    for j in (0..IMAGE_HEIGHT).rev() {
        eprint!("\rScanlines remaining: {} ", j);
        for i in 0..IMAGE_WIDTH {
            // Pixel color accumulator
            let mut pixel_color = rendering::color::Color::new(0.0, 0.0, 0.0);
            // Another loop for anti-aliasing - sample multiple rays per pixel
            for _ in 0..SAMPLES_PER_PIXEL {
                let u = (i as f64 + core::common::random_double()) / (IMAGE_WIDTH - 1) as f64;
                let v = (j as f64 + core::common::random_double()) / (IMAGE_HEIGHT - 1) as f64;

                // Create ray from camera through pixel (u,v) coordinates
                let r = cam.get_ray(u, v);

                // Color calculation for the ray
                pixel_color += ray_color(&r, &world, MAX_DEPTH, &background);
            }
            // Write the pixel's color to output stream
            color::write_color(
                &mut io::stdout(),
                pixel_color,
                SAMPLES_PER_PIXEL,
                brightness,
            );
        }
    }
    eprint!("\nDone.\n");
}
