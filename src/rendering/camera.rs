use crate::core::{vec3::{Point3, Vec3, self as vec3}, ray::Ray, common};

pub struct Camera {
    origin: Point3,
    lower_left_corner: Point3,
    horizontal: Vec3,
    vertical: Vec3,
    u: Vec3,
    v: Vec3,
    lens_radius: f64,
}

impl Camera {
    pub fn new(
        lookfrom: Point3, // where camera is placed (eye position)
        lookat: Point3,   // point camera is looking at (target)
        vup: Vec3,        // tilt/roll =>  (0,1,0) → normal upright view (world up). (0,-1,0) → upside-down. (1,0,0) → sideways tilt.
        vfov: f64, // vertical field-of-view in degrees (how wide/tall the lens is) => smaller = zoomed in
        aspect_ratio: f64,
        aperture: f64,
        focus_dist: f64,
    ) -> Camera {
        let theta = common::degrees_to_radians(vfov);
        let h = f64::tan(theta / 2.0);
        let viewport_height = 2.0 * h;
        let viewport_width = aspect_ratio * viewport_height;

        // Camera x, y, z 
        let w = vec3::unit_vector(lookfrom - lookat); // from target to camera => lookfrom - lookat => backward
        let u = vec3::unit_vector(vec3::cross(vup, w)); // camera's right direction => right
        let v = vec3::cross(w, u); // true up direction of the camera => up

        let origin = lookfrom;
        
        // Placing the viewport 
        let horizontal = focus_dist * viewport_width * u;
        let vertical = focus_dist * viewport_height * v;
        let lower_left_corner = origin - horizontal / 2.0 - vertical / 2.0 - focus_dist * w;
 
        let lens_radius = aperture / 2.0;

        Camera {
            origin,
            lower_left_corner,
            horizontal,
            vertical,
            u,
            v,
            lens_radius,
        }
    }

    pub fn get_ray(&self, s: f64, t: f64) -> Ray {
        let rd = self.lens_radius * vec3::random_in_unit_disk();
        let offset: Vec3 = self.u * rd.x() + self.v * rd.y();
 
        Ray::new(
            self.origin + offset,
            self.lower_left_corner + s * self.horizontal + t * self.vertical - self.origin - offset,
        )
    }
}

pub fn get_camera_view(view_type: &str, aspect_ratio: f64, zoom: f64) -> Camera {
    let dist_to_focus = 10.0;
    let aperture = 0.1;
    let base_vfov = 45.0; // Base field of view (normal zoom)
    let vfov = base_vfov / zoom; // zoom > 1.0 = zoom out, zoom < 1.0 = zoom in

    match view_type {
        "top" => {
            let lookfrom = Point3::new(0.0, 8.0, 0.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 0.0, 1.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "bottom" => {
            let lookfrom = Point3::new(0.0, -8.0, 0.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 0.0, -1.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "left" => {
            let lookfrom = Point3::new(-8.0, 0.5, 0.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "right" => {
            let lookfrom = Point3::new(8.0, 0.5, 0.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "front" => {
            let lookfrom = Point3::new(0.0, 0.5, 8.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "back" => {
            let lookfrom = Point3::new(0.0, 0.5, -8.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "front-left" => {
            let lookfrom = Point3::new(-5.66, 0.5, 5.66); // 45 degrees between front and left
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "front-right" => {
            let lookfrom = Point3::new(5.66, 0.5, 5.66); // 45 degrees between front and right
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "back-left" => {
            let lookfrom = Point3::new(-5.66, 0.5, -5.66); // 45 degrees between back and left
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        "back-right" => {
            let lookfrom = Point3::new(5.66, 0.5, -5.66); // 45 degrees between back and right
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 1.0, 0.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        },
        _ => {
            let lookfrom = Point3::new(0.0, 8.0, 0.0);
            let lookat = Point3::new(0.0, 0.0, 0.0);
            let vup = Point3::new(0.0, 0.0, 1.0);
            Camera::new(lookfrom, lookat, vup, vfov, aspect_ratio, aperture, dist_to_focus)
        }
    }
}
