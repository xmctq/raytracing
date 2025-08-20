//! Geometric shapes for ray tracing
//! 
//! This module contains implementations of various 3D shapes that can be rendered:
//! - Sphere: Perfect round objects
//! - Cube: Axis-aligned rectangular boxes  
//! - Plane: Infinite flat surfaces
//! - Cylinder: Cylindrical objects with caps
//! - Quad: Four-sided polygons (parallelograms)
//! - Material: Surface properties for lighting and reflection

pub mod cube;
pub mod cylinder;
pub mod material;
pub mod plane;
pub mod quad;
pub mod sphere;
