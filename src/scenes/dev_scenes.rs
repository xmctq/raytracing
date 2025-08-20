use std::rc::Rc;

use crate::core::{common, hittable::HittableList, vec3::{Point3, Vec3}};
use crate::rendering::{color::Color, background::Background, camera::Camera};
use crate::shapes::{
    cube::Cube,
    cylinder::Cylinder,
    material::{Dielectric, Emissive, Lambertian, Metal},
    plane::Plane,
    quad::Quad,
    sphere::Sphere,
};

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

    // Small test quad (back wall)
    let quad_material = Rc::new(Lambertian::new(Color::new(0.8, 0.4, 0.9)));
    world.add(Box::new(Quad::new(
        Point3::new(-1.5, 0.5, -2.0),  // Q: starting corner
        Vec3::new(3.0, 0.0, 0.0),    // u: horizontal side vector (3 units wide)
        Vec3::new(0.0, 2.0, 0.0),    // v: vertical side vector (2 units tall)
        quad_material,
    )));

    world
}

// =============================================================================
// MATERIAL TEST SCENES - Test all shapes with different materials
// =============================================================================

/// Test Scene: All shapes with Lambertian (diffuse) materials
/// Like scene3 but every shape uses different colored Lambertian materials
pub fn test_all_shapes_lambertian(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8), // Blue sky
        Color::new(0.8, 0.9, 1.0), // Light blue horizon
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - Gray Lambertian
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Red Lambertian cube
    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2),
        1.0,
        cube_material,
    )));

    // Green Lambertian cylinder
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.1, 0.8, 0.1)));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Blue Lambertian sphere
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.1, 0.1, 0.8)));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Purple Lambertian quad (background wall)
    let quad_material = Rc::new(Lambertian::new(Color::new(0.6, 0.2, 0.8)));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        quad_material,
    )));

    let lookfrom = Point3::new(-1.0, 2.5, 6.0);
    let lookat = Point3::new(0.0, 0.8, 0.2);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: All shapes with Metal materials
/// Like scene3 but every shape uses different colored Metal materials with varying fuzziness
pub fn test_all_shapes_metal(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8),
        Color::new(0.8, 0.9, 1.0),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - Gray Lambertian (for contrast)
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Red Metal cube (sharp reflection)
    let cube_material = Rc::new(Metal::new(Color::new(0.8, 0.1, 0.1), 0.0));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2),
        1.0,
        cube_material,
    )));

    // Green Metal cylinder (slightly fuzzy)
    let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.2));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Blue Metal sphere (medium fuzziness)
    let sphere_material = Rc::new(Metal::new(Color::new(0.1, 0.1, 0.8), 0.4));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Gold Metal quad (very fuzzy)
    let quad_material = Rc::new(Metal::new(Color::new(0.8, 0.6, 0.2), 0.8));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        quad_material,
    )));

    let lookfrom = Point3::new(-1.0, 2.5, 6.0);
    let lookat = Point3::new(0.0, 0.8, 0.2);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: All shapes with Dielectric (glass) materials
/// Like scene3 but every shape uses Dielectric materials with different refractive indices
pub fn test_all_shapes_dielectric(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8),
        Color::new(0.8, 0.9, 1.0),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - Gray Lambertian (for contrast)
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Glass cube (standard glass - n=1.5)
    let cube_material = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2),
        1.0,
        cube_material,
    )));

    // Water cylinder (water - n=1.33)
    let cylinder_material = Rc::new(Dielectric::new(1.33));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Diamond sphere (diamond - n=2.42)
    let sphere_material = Rc::new(Dielectric::new(2.42));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Ice quad (ice - n=1.31)
    let quad_material = Rc::new(Dielectric::new(1.31));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        quad_material,
    )));

    let lookfrom = Point3::new(-1.0, 2.5, 6.0);
    let lookat = Point3::new(0.0, 0.8, 0.2);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: All shapes with Emissive (light-emitting) materials
/// Like scene3 but every shape glows with different colors and intensities
pub fn test_all_shapes_emissive(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.1, 0.1, 0.1), // Dark background to show emissive materials
        Color::new(0.2, 0.2, 0.2),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - Dark Lambertian (for contrast)
    let ground_material = Rc::new(Lambertian::new(Color::new(0.1, 0.1, 0.1)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Glowing red cube
    let cube_material = Rc::new(Emissive::new(Color::new(1.0, 0.0, 0.0), 2.0));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2),
        1.0,
        cube_material,
    )));

    // Glowing green cylinder
    let cylinder_material = Rc::new(Emissive::new(Color::new(0.0, 1.0, 0.0), 1.5));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Glowing blue sphere
    let sphere_material = Rc::new(Emissive::new(Color::new(0.0, 0.0, 1.0), 3.0));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Glowing white quad (background light)
    let quad_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 0.5));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        quad_material,
    )));

    let lookfrom = Point3::new(-1.0, 2.5, 6.0);
    let lookat = Point3::new(0.0, 0.8, 0.2);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: Mixed materials showcase
/// Each shape uses a different material type to show variety
pub fn test_all_shapes_mixed_materials(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.3, 0.5, 0.8),
        Color::new(0.8, 0.9, 1.0),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - Gray Lambertian
    let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Red Lambertian cube (diffuse)
    let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 0.5, 0.2),
        1.0,
        cube_material,
    )));

    // Green Metal cylinder (reflective)
    let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.1));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, -0.5),
        0.5,
        2.0,
        cylinder_material,
    )));

    // Glass sphere (transparent)
    let sphere_material = Rc::new(Dielectric::new(1.5));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // Glowing orange quad (light source)
    let quad_material = Rc::new(Emissive::new(Color::new(1.0, 0.5, 0.0), 1.0));
    world.add(Box::new(Quad::new(
        Point3::new(-3.0, 0.0, -2.5),
        Vec3::new(6.0, 0.0, 0.0),
        Vec3::new(0.0, 4.0, 0.0),
        quad_material,
    )));

    let lookfrom = Point3::new(-1.0, 2.5, 6.0);
    let lookat = Point3::new(0.0, 0.8, 0.2);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: Simple shadow demonstration - bright front light, dark everything else
/// Single bright light source in front to cast clear shadows on objects
pub fn test_shadows_lambertian(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.05, 0.05, 0.05), // Very dark background
        Color::new(0.1, 0.1, 0.1),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Ground plane - White/light gray to show shadows clearly
    let ground_material = Rc::new(Lambertian::new(Color::new(0.9, 0.9, 0.9)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Dark red cube - will cast shadow
    let cube_material = Rc::new(Lambertian::new(Color::new(0.3, 0.1, 0.1)));
    world.add(Box::new(Cube::from_center_size(
        Point3::new(-2.0, 1.0, 0.0),
        2.0,
        cube_material,
    )));

    // Dark green cylinder - will cast shadow  
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.1, 0.3, 0.1)));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.0, 0.0),
        0.8,
        2.0,
        cylinder_material,
    )));

    // Dark blue sphere - will cast shadow
    let sphere_material = Rc::new(Lambertian::new(Color::new(0.1, 0.1, 0.3)));
    world.add(Box::new(Sphere::new(
        Point3::new(2.0, 1.0, 0.0),
        1.0,
        sphere_material,
    )));

    // SINGLE BRIGHT LIGHT SOURCE positioned in front
    // This will be the main (only) light source
    let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 15.0)); // Very bright white light
    world.add(Box::new(Sphere::new(
        Point3::new(0.0, 4.0, 6.0),  // In front of objects, high up
        0.5,  // Medium size light source
        light_material,
    )));

    // Camera positioned to see the shadows from the side
    let lookfrom = Point3::new(4.0, 2.5, 4.0);  // Side view to see shadows
    let lookat = Point3::new(0.0, 0.5, 0.0);    // Look at ground level
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 50.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}

/// Test Scene: Single cylinder shadow test
/// Just one cylinder to test if it's casting shadows properly
pub fn test_cylinder_shadow(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let background = Background::new(
        Color::new(0.05, 0.05, 0.05), // Very dark background
        Color::new(0.1, 0.1, 0.1),
        1.0
    );
    let brightness = 1.0;

    let mut world = HittableList::new();

    // Bright white ground plane to show shadows clearly
    let ground_material = Rc::new(Lambertian::new(Color::new(0.95, 0.95, 0.95)));
    world.add(Box::new(Plane::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        ground_material,
    )));

    // Single red cylinder - centered and elevated
    let cylinder_material = Rc::new(Lambertian::new(Color::new(0.8, 0.2, 0.2)));
    world.add(Box::new(Cylinder::new_y_axis(
        Point3::new(0.0, 1.5, 0.0),  // Elevated center (height/2 = 1.5)
        1.0,  // Larger radius for bigger shadow
        3.0,  // Tall cylinder for long shadow
        cylinder_material,
    )));

    // VERY BRIGHT light source positioned to cast clear shadow
    let light_material = Rc::new(Emissive::new(Color::new(1.0, 1.0, 1.0), 20.0)); // Extra bright
    world.add(Box::new(Sphere::new(
        Point3::new(-3.0, 5.0, 3.0),  // High and to the side for clear shadow
        0.3,  // Small light for sharp shadows
        light_material,
    )));

    // Camera positioned to see the cylinder and its shadow
    let lookfrom = Point3::new(3.0, 2.0, 5.0);  // Side view
    let lookat = Point3::new(0.0, 1.0, 0.0);    // Look at cylinder center
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 45.0;
    let aperture = 0.0;
    let focus_dist = (lookfrom - lookat).length();
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);

    (world, background, camera, brightness)
}