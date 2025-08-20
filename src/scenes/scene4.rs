use crate::core::{hittable::HittableList, vec3::{Point3, Vec3}};
use crate::rendering::{color::Color, background::Background, camera::Camera};
use super::scene3;

// Scene 4: Same as scene 3 but with dramatic low-angle camera and dark mood
// Returns: (world, background, camera, brightness)
pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    // Get scene 3 objects and modify the configuration
    let (world, _, _, _) = scene3::create(aspect_ratio);
    
    // Scene 4 configuration
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8), // Blue sky
        Color::new(0.8, 0.9, 1.0), // Light blue horizon
        1.0
    );
    let brightness = 1.0;
    
    // Scene 4: Custom dramatic camera
    let lookfrom = Point3::new(2.5, 0.3, 2.0);  // Low position, right side
    let lookat = Point3::new(-0.5, 1.2, 0.1);   // Look up at objects
    let vup = Vec3::new(0.0, 1.0, 0.0);         // Standard up
    let vfov = 45.0;                             // Wide field of view for drama
    let aperture = 0.05;                        // Slight depth of field
    let focus_dist = 4.0;                       // Focus on middle distance
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);
    
    (world, background, camera, brightness)
}