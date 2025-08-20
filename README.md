# Ray Tracer Documentation

A Rust-based ray tracer capable of rendering various 3D geometric objects with realistic lighting and camera controls. The purpose of this project is to renders 3D scenes with realistic lighting, reflections, and materials by tracing light rays pixel by pixel.

## Table of Contents

- [Resources](#resources)
- [Features](#features)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Building and Running](#building-and-running)
- [Quick Start Tutorial](#quick-start-tutorial)
- [Project Structure](#project-structure)
- [Understanding the Coordinate System](#understanding-the-coordinate-system)
- [Creating Objects](#creating-objects)
  - [Sphere](#sphere)
  - [Cube](#cube)
  - [Flat Plane](#flat-plane)
  - [Cylinder](#cylinder)
- [Background and Lighting System](#background-and-lighting-system)
  - [Preset Backgrounds](#preset-backgrounds-ready-made)
  - [Custom Backgrounds](#custom-gradient-background)
  - [Light Management](#light-management)
- [Camera System](#camera-system)
  - [Scene-Based Camera Configuration](#scene-based-camera-configuration)
  - [Predefined Camera Views](#predefined-camera-views-scenes-1--2)
  - [Custom Camera Configuration](#custom-camera-configuration-scenes-3--4)
  - [Camera Parameters Explained](#camera-parameters-explained)
- [Scene Configuration](#scene-configuration)
- [Adding Objects to a Scene](#adding-objects-to-a-scene)
- [Render Settings](#render-settings)
- [Material Types](#material-types)
  - [Lambertian (Matte)](#lambertian-matte)
  - [Metal (Reflective)](#metal-reflective)
  - [Dielectric (Glass/Transparent)](#dielectric-glasstransparent)
  - [Emissive (Light Source)](#emissive-light-source)
- [Performance Tips](#performance-tips)
- [Troubleshooting](#troubleshooting)

---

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

## Quick Start Tutorial

### Your First Render (5 minutes)

1. **Clone and build the project:**
   ```bash
   git clone [your-repo-url]
   cd rt
   cargo build --release
   ```

2. **Render Scene 1 (simple sphere):**
   ```bash
   # Fast test render (30 seconds)
   cargo run > test.ppm
   
   # Check that scene1 is selected in main.rs:
   # let (world, background, cam, brightness) = scene1(ASPECT_RATIO);
   ```

3. **View your first image:**
   - Open `test.ppm` in an image viewer
   - You should see a red reflective sphere on a gray ground

4. **Try different scenes:**
   ```rust
   // In main.rs, line 35, change to:
   let (world, background, cam, brightness) = scene2(ASPECT_RATIO);  // Red cube
   let (world, background, cam, brightness) = scene3(ASPECT_RATIO);  // All objects
   let (world, background, cam, brightness) = scene4(ASPECT_RATIO);  // Dramatic angle
   ```

5. **Adjust quality vs speed:**
   ```rust
   // In main.rs, uncomment the TESTING SETTINGS for faster renders:
   const ASPECT_RATIO: f64 = 16.0 / 9.0;
   const IMAGE_WIDTH: i32 = 400;  // Smaller = faster
   const SAMPLES_PER_PIXEL: i32 = 50;  // Lower = faster, more noise
   const MAX_DEPTH: i32 = 10;  // Lower = faster, less reflection
   ```

6. **Make your first camera change:**
   ```rust
   // In scenes/scene1.rs, change line 16:
   let camera_view = "top".to_string();  // Bird's eye view
   // Then: cargo run > top_view.ppm
   ```

**Congratulations!** You've successfully rendered your first ray-traced images. Now explore the sections below for detailed customization.

---

## Coordinate System

Uses right-handed 3D coordinates: **Origin (0,0,0)** at center, **Y=0** is ground level, **1 unit ≈ 1 meter**.

```rust
// Typical positions
Sphere::new(Point3::new(0.0, 1.0, 0.0), 1.0, material);  // On ground
Point3::new(3.0, 2.0, 3.0);  // Camera position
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

## Background and Lighting System

Backgrounds affect both the visual appearance when rays don't hit objects and the overall lighting of the scene. The ray tracer supports two types of backgrounds:

### Preset Backgrounds (Ready-Made)
Use these convenient preset backgrounds for quick setup:

```rust
use crate::rendering::background::Background;

// Bright natural sky (light blue to white gradient)
let background = Background::default_bright();
// Equivalent to: Background::new(Color::new(0.5, 0.7, 1.0), Color::new(1.0, 1.0, 1.0), 1.0)

// Dark dramatic atmosphere (dark blue/gray gradient) 
let background = Background::default_dark();
// Equivalent to: Background::new(Color::new(0.1, 0.1, 0.2), Color::new(0.2, 0.2, 0.2), 0.3)
```

### Custom Gradient Background
Creates a natural sky-like gradient that transitions from one color at the horizon to another at the zenith:

```rust
use crate::rendering::background::Background;
use crate::rendering::color::Color;

// Natural sky gradient (used in Scene 3)
let background = Background::new(
    Color::new(0.3, 0.5, 0.8),  // Sky color (top)
    Color::new(0.8, 0.9, 1.0),  // Horizon color (bottom) 
    1.0                         // Intensity multiplier
);

// Dramatic sunset
let sunset = Background::new(
    Color::new(0.2, 0.1, 0.4),  // Dark purple sky
    Color::new(1.0, 0.6, 0.2),  // Orange horizon
    1.2                         // Higher intensity = brighter scene
);
```

### Solid Background
Creates a uniform background color across the entire sky:

```rust
// Dark moody background (used in Scene 4)
let background = Background::solid_color(
    Color::new(0.15, 0.15, 0.25),  // Dark purple-gray
    0.3                            // Low intensity = darker scene
);

// Bright studio lighting
let bright = Background::solid_color(
    Color::new(1.0, 1.0, 1.0),     // Pure white
    1.5                            // High intensity = very bright scene
);
```

### Light Management

The lighting system provides flexible control over scene illumination through multiple parameters:

**Background Intensity**: The background **intensity** parameter acts as ambient lighting that affects the entire scene:

- **Low intensity (0.3-0.7)**: Creates dramatic, moody lighting with strong shadows
- **Normal intensity (1.0)**: Balanced, natural lighting  
- **High intensity (1.2-2.0)**: Bright, well-lit scenes with softer shadows

**Direct Brightness Control**: You can also adjust brightness directly through the scene's brightness parameter, independent of background changes. This allows fine-tuning of overall scene illumination without modifying the background appearance. 

### Background in Scene Configuration

Each scene defines its own background. To change it:

```rust
// In scenes/scene3.rs, modify the background:
let background = Background::new(
    Color::new(0.5, 0.7, 1.0),  // Change these colors
    Color::new(1.0, 1.0, 1.0),  // for different moods
    0.8                         // Lower for darker scene
);
```

### Background Tips
- **Gradient backgrounds** look more natural and provide directional lighting
- **Solid backgrounds** create studio-like, controlled lighting
- **Darker backgrounds** make reflective materials more prominent
- **Brighter backgrounds** act as soft, even lighting sources
- The background is what you see when rays don't hit any objects

## Camera System

The ray tracer supports both predefined camera views and fully custom camera configurations. All scenes now return a Camera object, allowing for flexible camera setups.

### Scene-Based Camera Configuration
Each scene can define its own camera setup. Scenes 1 & 2 use predefined views, while Scenes 3 & 4 use custom cameras:

```rust
// In main.rs, switch between scenes:
let (world, background, cam, brightness) = scene1(ASPECT_RATIO);  // Preset camera
let (world, background, cam, brightness) = scene2(ASPECT_RATIO);  // Preset camera  
let (world, background, cam, brightness) = scene3(ASPECT_RATIO);  // Custom camera
let (world, background, cam, brightness) = scene4(ASPECT_RATIO);  // Custom camera
```

### Predefined Camera Views (Scenes 1 & 2)
For scenes using preset views, modify the scene file to change camera position:

```rust
// In scenes/scene1.rs or scene2.rs:
let camera_view = "front-right".to_string();  // Change this line
let camera_zoom = 3.0;                        // Adjust zoom level

// Available preset views:
"front", "back", "left", "right", "top", "bottom"
"front-left", "front-right", "back-left", "back-right"
```

### Custom Camera Configuration (Scenes 3 & 4)
For complete control, scenes can define custom cameras directly. Each parameter significantly affects how the scene appears:

```rust
// In scenes/scene3.rs or scene4.rs:
let lookfrom = Point3::new(-1.0, 2.5, 6.0); // Camera position
let lookat = Point3::new(0.0, 0.8, 0.2);    // Point camera looks at
let vup = Vec3::new(0.0, 1.0, 0.0);         // Camera up direction
let vfov = 35.0;                             // Vertical field of view (degrees)
let aperture = 0.0;                          // Depth of field blur (0.0 = sharp)
let focus_dist = (lookfrom - lookat).length(); // Auto-calculate focus distance

let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);
```

#### Camera Parameters
- **`lookfrom`**: Camera position (`Point3::new(3.0, 2.0, 3.0)`)
- **`lookat`**: Target point (`Point3::new(0.0, 0.0, 0.0)`)  
- **`vup`**: Up direction (`Vec3::new(0.0, 1.0, 0.0)`)
- **`vfov`**: Field of view in degrees (`45.0` = normal, `25.0` = zoomed, `80.0` = wide)
- **`aperture`**: Depth of field (`0.0` = sharp, `0.3` = blurred background)
- **`focus_dist`**: Focus distance (`(lookfrom - lookat).length()` = auto)

### Creating Your Own Scene with Custom Camera
To create a new scene with a custom camera:

```rust
// In scenes/your_scene.rs:
use crate::core::{hittable::HittableList, vec3::{Point3, Vec3}};
use crate::rendering::{camera::Camera, background::Background, color::Color};

pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let mut world = HittableList::new();
    
    // Add your objects to the world...
    
    // Configure background
    let background = Background::new(
        Color::new(0.5, 0.7, 1.0),  // Sky color
        Color::new(1.0, 1.0, 1.0),  // Horizon color
        1.0                         // Intensity
    );
    
    // Custom camera setup
    let lookfrom = Point3::new(3.0, 3.0, 3.0);
    let lookat = Point3::new(0.0, 0.0, 0.0);
    let vup = Vec3::new(0.0, 1.0, 0.0);
    let vfov = 45.0;
    let aperture = 0.1;
    let focus_dist = 10.0;
    
    let camera = Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, focus_dist);
    let brightness = 1.0;
    
    (world, background, camera, brightness)
}
```

### Camera Parameters Explained
- **lookfrom**: Camera position in 3D space
- **lookat**: Target point the camera focuses on  
- **vup**: Camera orientation (roll) - typically `(0,1,0)` for upright
- **vfov**: Field of view angle (smaller = more zoomed in)
- **aperture**: Larger values create more depth-of-field blur
- **focus_dist**: Distance to perfectly focused plane

## Scene Configuration

Each scene is defined in its own file in the `scenes/` directory and returns a complete scene configuration including world objects, background, camera, and brightness settings.

```rust
// In main.rs, choose your scene:
let (world, background, cam, brightness) = scene1(ASPECT_RATIO);  // Single sphere with preset camera
let (world, background, cam, brightness) = scene2(ASPECT_RATIO);  // Plane and cube with preset camera  
let (world, background, cam, brightness) = scene3(ASPECT_RATIO);  // All objects with custom camera
let (world, background, cam, brightness) = scene4(ASPECT_RATIO);  // Same objects, different custom camera
```

### Scene Descriptions
- **Scene 1**: Single reflective sphere with ground plane (front-right preset view)
- **Scene 2**: Red cube on ground plane (front-right preset view)
- **Scene 3**: All objects (cube, cylinder, sphere, plane) with custom elevated camera
- **Scene 4**: Same objects as Scene 3 with dramatic low-angle custom camera

## Adding Objects to a Scene

```rust
// Create a new scene file in scenes/your_scene.rs:
use crate::core::{hittable::HittableList, vec3::{Point3, Vec3}};
use crate::rendering::{camera::{Camera, get_camera_view}, background::Background, color::Color};
use crate::shapes::sphere::Sphere;
use crate::shapes::material::Lambertian;
use std::rc::Rc;

pub fn create(aspect_ratio: f64) -> (HittableList, Background, Camera, f64) {
    let mut world = HittableList::new();
    
    // Add your objects
    let material = Rc::new(Lambertian::new(Color::new(0.7, 0.3, 0.3)));
    world.add(Box::new(Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0, material)));
    
    // Configure scene
    let background = Background::new(Color::new(0.5, 0.7, 1.0), Color::new(1.0, 1.0, 1.0), 1.0);
    
    // Option 1: Use preset camera
    let camera = get_camera_view("front", aspect_ratio, 1.0);
    
    // Option 2: Use custom camera (uncomment to use)
    // let camera = Camera::new(
    //     Point3::new(3.0, 3.0, 3.0),  // lookfrom
    //     Point3::new(0.0, 0.0, 0.0),  // lookat
    //     Vec3::new(0.0, 1.0, 0.0),    // vup
    //     45.0,                        // vfov
    //     aspect_ratio,                // aspect_ratio
    //     0.0,                         // aperture
    //     10.0                         // focus_dist
    // );
    
    let brightness = 1.0;
    (world, background, camera, brightness)
}
```

Then add your scene to `scenes/mod.rs` and call it from `main.rs`.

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

- **Black Image**: Check camera position, scene lighting, and shape size (it might be blocking the camera)
- **Slow Rendering**: Reduce SAMPLES_PER_PIXEL and MAX_DEPTH
- **Blurry Image**: Reduce camera aperture value  
- **Objects Missing**: Verify object positions relative to camera