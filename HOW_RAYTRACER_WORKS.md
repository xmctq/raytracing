# How Your Raytracer Works: Complete Step-by-Step Guide

## 🎯 Overview

This raytracer creates photorealistic images by simulating how light behaves in a 3D world. It shoots millions of rays through each pixel, bounces them around objects, and calculates the final colors you see.

## 1. Starting the Program (`cargo run`)

When you run `cargo run`, Rust compiles and executes `main.rs`:

```rust
fn main() {
    // Set up image parameters
    const IMAGE_WIDTH: i32 = 800;
    const IMAGE_HEIGHT: i32 = 600;
    const SAMPLES_PER_PIXEL: i32 = 500;  // Anti-aliasing
    const MAX_DEPTH: i32 = 50;           // Ray bounce limit
```

**What this does:**
- Sets final image size (800×600 = 480,000 pixels)
- Defines quality: 500 rays per pixel for smooth edges
- Limits ray bounces to prevent infinite loops

## 2. Scene Setup

```rust
// Create the 3D world with objects, camera, and lighting
let (world, background, cam, brightness) = test_cylinder_shadow(ASPECT_RATIO);
```

This creates:
- **World**: List of all 3D objects (spheres, cubes, cylinders, planes)
- **Background**: Sky color gradient
- **Camera**: Viewpoint and lens properties  
- **Brightness**: Overall light intensity

## 3. Image Generation Loop

The raytracer outputs a **PPM image format**:
```rust
print!("P3\n{} {}\n255\n", IMAGE_WIDTH, IMAGE_HEIGHT); // PPM header
```

Then it loops through **every pixel** in the image:

```rust
for j in (0..IMAGE_HEIGHT).rev() {  // Top to bottom (reversed)
    for i in 0..IMAGE_WIDTH {       // Left to right
```

**Why reversed?** PPM format expects pixels from top-left to bottom-right.

## 4. Anti-Aliasing (Sampling)

For **each pixel**, it shoots **multiple rays** for smooth edges:

```rust
for _ in 0..SAMPLES_PER_PIXEL {  // 500 rays per pixel!
    // Add slight random offset for anti-aliasing
    let u = (i as f64 + random()) / (IMAGE_WIDTH - 1) as f64;
    let v = (j as f64 + random()) / (IMAGE_HEIGHT - 1) as f64;
    
    // Create ray from camera through this pixel
    let r = cam.get_ray(u, v);
```

**Why 500 samples?** Random sampling eliminates jagged edges and creates smooth, realistic images.

## 5. Ray Tracing (`ray_color` function)

This is where the **magic happens**! For each ray:

```rust
pixel_color += ray_color(&r, &world, MAX_DEPTH, &background);
```

### Step A: Test for Object Hits
```rust
if world.hit(&r, 0.001, f64::INFINITY, &mut rec) {
    // Ray hit something!
}
```

Goes through **every object** in the world and calls their `hit()` method:

#### Sphere Hit Detection
```rust
// Solves quadratic equation: (ray - center)² = radius²
let oc = ray.origin() - sphere.center;
let a = ray.direction().length_squared();
let half_b = dot(oc, ray.direction());
let c = oc.length_squared() - radius * radius;
let discriminant = half_b * half_b - a * c;

if discriminant >= 0 {
    // Ray hits sphere at two points, take the closest
}
```

#### Cube Hit Detection (Slab Method)
```rust
// Test intersection with each pair of parallel faces
for axis in 0..3 {  // x, y, z axes
    let t0 = (min[axis] - ray.origin()[axis]) / ray.direction()[axis];
    let t1 = (max[axis] - ray.origin()[axis]) / ray.direction()[axis];
    // Update intersection interval
}
// Ray hits cube if all intervals overlap
```

#### Cylinder Hit Detection
```rust
// Test three parts:
// 1. Curved surface (infinite cylinder equation)
// 2. Top circular cap
// 3. Bottom circular cap
// Return closest intersection
```

#### Plane Hit Detection
```rust
// Ray-plane intersection: t = (plane_point - ray_origin) · normal / (ray_direction · normal)
let t = dot(plane.point - ray.origin(), plane.normal) / dot(ray.direction(), plane.normal);
```

#### Quad Hit Detection
```rust
// 1. Find ray-plane intersection
// 2. Check if intersection point is inside quad boundaries using parametric coordinates
```

### Step B: Material Interaction

If ray hits an object, the **material** determines what happens:

#### 🟫 Lambertian (Matte/Diffuse)
```rust
// Scatter randomly in hemisphere around surface normal
scattered_ray = hit_point + random_hemisphere_direction();
attenuation = surface_color;  // How much light is absorbed
```
**Examples:** Paper, clay, unpolished wood

#### 🪩 Metal (Reflective)
```rust
// Perfect reflection with optional fuzziness
reflected = reflect(incoming_ray, surface_normal);
scattered_ray = reflected + fuzziness * random_in_unit_sphere();
attenuation = metal_color;
```
**Examples:** Mirrors, polished metal, chrome

#### 🔍 Dielectric (Glass/Transparent)
```rust
// Refract through material or reflect (Fresnel effect)
if (should_refract && random() > reflectance) {
    scattered_ray = refract(ray, normal, refractive_index);
} else {
    scattered_ray = reflect(ray, normal);
}
attenuation = Color(1, 1, 1);  // Glass doesn't absorb light
```
**Examples:** Glass, water, diamond, plastic

#### 💡 Emissive (Light Source)
```rust
// Emit light, don't scatter
return emit_color * intensity;  // No further ray bouncing
```
**Examples:** Light bulbs, fire, glowing objects

### Step C: Recursive Ray Bouncing
```rust
// Cast new ray from hit point (recursive call)
return attenuation * ray_color(scattered_ray, world, depth-1, background);
```

This creates **realistic lighting** by bouncing rays around the scene up to `MAX_DEPTH` times!

**Example ray bounce sequence:**
1. Ray hits red wall → absorbs some red light → bounces with red tint
2. Bounced ray hits white ceiling → scatters in all directions  
3. Some scattered rays hit other objects → create indirect lighting
4. Process repeats up to 50 times per ray

## 6. Color Accumulation & Output

After all samples for a pixel:
```rust
// Average all the samples and apply gamma correction
color::write_color(&mut io::stdout(), pixel_color, SAMPLES_PER_PIXEL, brightness);
```

**What this does:**
- Averages 500 color samples
- Applies gamma correction (makes image look correct on monitors)
- Converts floating-point colors to 0-255 RGB values
- Outputs RGB triplet for this pixel

## 7. Final Result

The program outputs a **PPM file** that contains:
- Header: `P3 800 600 255`
- 800×600 = 480,000 pixels
- Each pixel = 3 RGB values  
- Total: ~1.4 million color values!

## 🔄 The Complete Flow

```
Start Program
    ↓
Set Image Size (800×600) & Quality (500 samples)
    ↓
Create Scene (objects + camera + lighting)
    ↓
For each pixel (480,000 pixels):
    ↓
    Shoot 500 rays through pixel
        ↓
        For each ray:
            ↓ 
            Test intersection with all objects
                ↓
                If hit: Determine material interaction
                    ↓
                    Cast new scattered ray (up to 50 bounces)
                        ↓
                        Accumulate color contribution
    ↓
    Average 500 samples → Final pixel color
    ↓
    Output RGB values to file
    ↓
Complete! → 800×600 PPM image file
```

## ⚡ Key Concepts

### Ray
A **line in 3D space** defined by:
- **Origin**: Starting point (camera position)
- **Direction**: Vector pointing where the ray goes
- **Formula**: `point = origin + t * direction`

### Hit Testing
**Mathematics to find ray-object intersections:**
- Each shape has its own equation (sphere, plane, etc.)
- Solve for parameter `t` where ray intersects shape
- Closest positive `t` value is the intersection point

### Materials
**How light bounces off surfaces:**
- **Diffuse**: Scatters light randomly (matte surfaces)
- **Specular**: Reflects light like a mirror
- **Refractive**: Bends light when passing through (glass)
- **Emissive**: Produces light (light sources)

### Anti-aliasing
**Multiple samples per pixel for smooth edges:**
- Without: Jagged, pixelated edges
- With: Smooth, realistic edges
- Trade-off: Quality vs. render time

### Monte Carlo Integration
**Random sampling creates realistic lighting:**
- Each ray takes a slightly different random path
- Average of many random samples converges to correct answer
- Mimics how real photons bounce randomly

## 📊 Performance Numbers

For a 800×600 image with 500 samples and 50 max depth:

- **Total rays cast**: 800 × 600 × 500 = **240 million rays**
- **Potential bounces**: 240M × 50 = **12 billion calculations**
- **Object tests**: Billions of ray-object intersection tests
- **Render time**: Minutes to hours depending on scene complexity

## 🎨 Why This Creates Realistic Images

Your raytracer **simulates actual physics:**

1. **Light sources** emit photons (rays)
2. **Photons bounce** off surfaces according to material properties
3. **Some photons reach** your eye (camera)
4. **Your brain interprets** the accumulated photons as an image

The raytracer does this **backwards** (from camera to light) but the math is equivalent!

## 🔧 Code Architecture

```
src/
├── main.rs              # Main rendering loop
├── core/
│   ├── ray.rs          # Ray definition and ray_color function
│   ├── vec3.rs         # 3D vector math
│   └── hittable.rs     # Hit testing interface
├── shapes/             # All 3D objects
│   ├── sphere.rs       # Sphere intersection
│   ├── cube.rs         # Cube intersection  
│   ├── cylinder.rs     # Cylinder intersection
│   ├── plane.rs        # Plane intersection
│   ├── quad.rs         # Quadrilateral intersection
│   └── material.rs     # Material types
├── rendering/
│   ├── camera.rs       # Camera and ray generation
│   ├── color.rs        # Color handling
│   └── background.rs   # Sky/background
└── scenes/             # Pre-defined scenes
    ├── scene1.rs       # Simple scenes
    ├── scene3.rs       # Complex scenes
    └── dev_scenes.rs   # Test scenes
```

## 🚀 Next Steps

Want to extend your raytracer? Try adding:

- **More shapes**: Torus, cone, triangle meshes
- **Advanced materials**: Subsurface scattering, volumetrics  
- **Optimizations**: BVH acceleration, parallel processing
- **Effects**: Motion blur, depth of field, caustics
- **Formats**: Output PNG/JPEG instead of PPM

Your raytracer is a solid foundation for exploring computer graphics! 🎨✨