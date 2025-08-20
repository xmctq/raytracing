// Required scenes for project evaluation
pub mod scene1;
pub mod scene2;
pub mod scene3;
pub mod scene4;

// Development and testing scenes
pub mod dev_scenes;

// Re-export scene creation functions for easy access
pub use scene1::create as scene1;
pub use scene2::create as scene2;
pub use scene3::create as scene3;
pub use scene4::create as scene4;

// Re-export dev scene test functions
pub use dev_scenes::{
    test_all_shapes_lambertian,
    test_all_shapes_metal,
    test_all_shapes_dielectric,
    test_all_shapes_emissive,
    test_all_shapes_mixed_materials,
    test_shadows_lambertian,
    test_cylinder_shadow,
};