# Ray Tracer Documentation

A Rust-based ray tracer capable of rendering various 3D geometric objects with realistic lighting and camera controls.

## Resources

This ray tracer was built using the following main resources:

- [The Ray Tracing Road to Rust](https://the-ray-tracing-road-to-rust.vercel.app/)
- [I Spent One Week Learning Raytracing, Should You?](https://www.rustadventure.dev/i-spent-one-week-learning-raytracing-should-you)
- [Ray Tracing: The Next Week](https://raytracing.github.io/books/RayTracingTheNextWeek.html)

## Features

This ray tracer includes the following capabilities:

- **Geometric Objects**: Sphere, Cube, Flat Plane, and Cylinder rendering
- **Lighting System**: Brightness control and material-based lighting
- **Camera System**: Configurable camera position and orientation  
- **Material Types**: Lambertian (matte), Metal (reflective), Dielectric (glass), and Emissive (light source)
- **Anti-aliasing**: Multiple samples per pixel for smooth edges
- **PPM Output**: Standard PPM image format for easy viewing

## Getting Started

### Prerequisites
- Rust (latest stable version)
- Cargo (comes with Rust)

### Building and Running
```bash
# Build the project
cargo build --release

# Run with output to file
cargo run > output.ppm

# View the generated image
# Open output.ppm in any image viewer that supports PPM format
```

## Creating Objects

### Sphere
Create a sphere by specifying center position, radius, and material:

```rust
use crate::shapes::sphere::Sphere;
use crate::shapes::material::{Lambertian, Metal, Dielectric};
use crate::rendering::color::Color;
use crate::core::vec3::Point3;
use std::rc::Rc;

// Create a red lambertian (matte) sphere
let sphere_material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
let sphere = Sphere::new(
    Point3::new(0.0, 0.0, 0.0), // Center at origin
    0.5,                        // Radius
    sphere_material             // Material
);

// Create a metal sphere
let metal_material = Rc::new(Metal::new(Color::new(0.8, 0.8, 0.9), 0.1)); // Color and fuzziness
let metal_sphere = Sphere::new(Point3::new(2.0, 1.0, 0.0), 1.0, metal_material);

// Create a glass sphere  
let glass_material = Rc::new(Dielectric::new(1.5)); // Refractive index
let glass_sphere = Sphere::new(Point3::new(-2.0, 1.0, 0.0), 1.0, glass_material);
```

### Cube
Create a cube using either min/max coordinates or center position with size:

```rust
use crate::shapes::cube::Cube;

// Method 1: Using min and max corners
let cube_material = Rc::new(Lambertian::new(Color::new(0.8, 0.1, 0.1)));
let cube = Cube::new(
    Point3::new(-0.5, 0.0, -0.5), // Min corner
    Point3::new(0.5, 1.0, 0.5),   // Max corner  
    cube_material
);

// Method 2: Using center position and size (recommended)
let cube2 = Cube::from_center_size(
    Point3::new(-2.0, 0.5, 0.0), // Center position
    1.0,                         // Size (creates 1x1x1 cube)
    cube_material
);
```

### Flat Plane
Create an infinite plane by specifying a point on the plane and its normal vector:

```rust
use crate::shapes::plane::Plane;

// Create a horizontal ground plane
let ground_material = Rc::new(Lambertian::new(Color::new(0.5, 0.5, 0.5)));
let ground_plane = Plane::new(
    Point3::new(0.0, 0.0, 0.0),   // Point on the plane
    Point3::new(0.0, 1.0, 0.0),   // Normal vector (pointing up)
    ground_material
);

// Create a vertical wall plane
let wall_material = Rc::new(Lambertian::new(Color::new(0.8, 0.8, 0.9)));
let wall_plane = Plane::new(
    Point3::new(0.0, 0.0, -3.0),  // Point on the plane  
    Point3::new(0.0, 0.0, 1.0),   // Normal vector (pointing forward)
    wall_material
);
```

### Cylinder
Create a cylinder by specifying center, radius, height, and axis direction:

```rust
use crate::shapes::cylinder::Cylinder;

// Method 1: Custom axis direction
let cylinder_material = Rc::new(Metal::new(Color::new(0.1, 0.8, 0.1), 0.1));
let cylinder = Cylinder::new(
    Point3::new(0.0, 1.0, 0.0),   // Center position
    0.5,                          // Radius
    2.0,                          // Height  
    Vec3::new(0.0, 1.0, 0.0),     // Axis direction (Y-axis)
    cylinder_material
);

// Method 2: Y-axis aligned cylinder (recommended for vertical cylinders)  
let cylinder_y = Cylinder::new_y_axis(
    Point3::new(0.0, 1.0, 0.0),   // Center position
    0.5,                          // Radius
    2.0,                          // Height
    cylinder_material
);
```

## Controlling Brightness

Brightness is controlled globally in the main rendering loop. Modify the `BRIGHTNESS` constant in `main.rs`:

```rust
// In main.rs
const BRIGHTNESS: f64 = 1.0;  // Default brightness
const BRIGHTNESS: f64 = 0.5;  // Dimmer (50% brightness)  
const BRIGHTNESS: f64 = 1.5;  // Brighter (150% brightness)
```

You can also create emissive (light-emitting) objects for additional lighting:

```rust
use crate::shapes::material::Emissive;

// Create a bright light source
let light_material = Rc::new(Emissive::new(
    Color::new(1.0, 1.0, 1.0),  // White light
    3.0                         // Light intensity
));
let light_sphere = Sphere::new(Point3::new(0.0, 4.0, 2.0), 0.5, light_material);
```

## Camera Position and Angle

### Using Predefined Camera Views
The easiest way to control camera position is using the predefined views in `main.rs`:

```rust
// In main.rs, change the camera view:
let cam = get_camera_view("front", ASPECT_RATIO);   // Front view
let cam = get_camera_view("back", ASPECT_RATIO);    // Back view  
let cam = get_camera_view("left", ASPECT_RATIO);    // Left side view
let cam = get_camera_view("right", ASPECT_RATIO);   // Right side view
let cam = get_camera_view("top", ASPECT_RATIO);     // Top-down view
let cam = get_camera_view("bottom", ASPECT_RATIO);  // Bottom-up view

// Diagonal views
let cam = get_camera_view("front-left", ASPECT_RATIO);
let cam = get_camera_view("front-right", ASPECT_RATIO);  
let cam = get_camera_view("back-left", ASPECT_RATIO);
let cam = get_camera_view("back-right", ASPECT_RATIO);
```

### Custom Camera Configuration
For full control, create a custom camera:

```rust
use crate::rendering::camera::Camera;

// Custom camera setup
let lookfrom = Point3::new(3.0, 3.0, 3.0);  // Camera position
let lookat = Point3::new(0.0, 1.0, 0.0);    // Point camera looks at
let vup = Vec3::new(0.0, 1.0, 0.0);         // Camera up direction
let vfov = 45.0;                            // Vertical field of view (degrees)
let aperture = 0.1;                         // Depth of field blur
let focus_dist = 10.0;                      // Focus distance

let cam = Camera::new(
    lookfrom, lookat, vup, 
    vfov, ASPECT_RATIO, 
    aperture, focus_dist
);
```

### Camera Parameters Explained
- **lookfrom**: Camera position in 3D space
- **lookat**: Target point the camera focuses on  
- **vup**: Camera orientation (roll) - typically `(0,1,0)` for upright
- **vfov**: Field of view angle (smaller = more zoomed in)
- **aperture**: Larger values create more depth-of-field blur
- **focus_dist**: Distance to perfectly focused plane

## Scene Configuration

Modify scenes by editing the scene functions in `scenes.rs`. The main rendering uses:

```rust
// In main.rs, choose your scene:
let world = scene1();    // Single sphere
let world = scene2();    // Plane and cube  
let world = scene3();    // All objects together
let world = scene4();    // Same as scene3, different camera angle
```

## Adding Objects to a Scene

```rust
// In scenes.rs, add objects to a scene function:
pub fn custom_scene() -> HittableList {
    let mut world = HittableList::new();
    
    // Add your objects
    world.add(Box::new(your_sphere));
    world.add(Box::new(your_cube));
    world.add(Box::new(your_plane)); 
    world.add(Box::new(your_cylinder));
    
    world
}
```

## Render Settings

Adjust image quality and performance in `main.rs`:

```rust
// Image resolution  
const IMAGE_WIDTH: i32 = 800;    // Final quality: 800x600
const IMAGE_HEIGHT: i32 = 600;   
// Test quality (faster): 400x300

// Anti-aliasing quality
const SAMPLES_PER_PIXEL: i32 = 100;  // Higher = smoother, slower

// Reflection/refraction depth  
const MAX_DEPTH: i32 = 50;           // Higher = more realistic, slower
```

## Material Types

### Lambertian (Matte)
```rust  
let matte = Rc::new(Lambertian::new(Color::new(r, g, b)));
```

### Metal (Reflective)
```rust
let metal = Rc::new(Metal::new(
    Color::new(r, g, b),  // Surface color
    fuzziness             // 0.0 = perfect mirror, 1.0 = very rough
));
```

### Dielectric (Glass/Transparent)
```rust
let glass = Rc::new(Dielectric::new(refractive_index)); // 1.5 for glass
```

### Emissive (Light Source)
```rust  
let light = Rc::new(Emissive::new(
    Color::new(r, g, b),  // Light color
    intensity             // Brightness multiplier
));
```

## Performance Tips

1. **Start Small**: Use 400x300 resolution and 10 samples for testing
2. **Optimize Later**: Increase to 800x600 and 100+ samples for final renders  
3. **Reduce Depth**: Lower MAX_DEPTH for faster renders with less reflection
4. **Scene Complexity**: Fewer objects = faster rendering
5. **Light Sources**: Emissive objects significantly slow rendering

## Troubleshooting

- **Black Image**: Check camera position and scene lighting
- **Slow Rendering**: Reduce SAMPLES_PER_PIXEL and MAX_DEPTH
- **Blurry Image**: Reduce camera aperture value  
- **Objects Missing**: Verify object positions relative to camera