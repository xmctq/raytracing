use crate::rendering::color::Color;
use crate::core::{common, hittable::HitRecord, ray::Ray, vec3::{self}};

pub trait Material {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color, // tells how much the ray's color should be dimmed
        scattered: &mut Ray,
    ) -> bool;

    fn emitted(&self) -> Color {
        Color::new(0.0, 0.0, 0.0) // Default: no light emission
    }
}

// ------------------------------------------Lambertian------------------------------------------

// Material like a matte wall or a white piece of paper (it looks the same no matter which angle you look from)
pub struct Lambertian {
    albedo: Color, //  the measure of how reflective a surface is
}

impl Lambertian {
    pub fn new(a: Color) -> Lambertian {
        Lambertian { albedo: a }
    }
}

impl Material for Lambertian {
    fn scatter(
        &self,
        _r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        // Generate a random scatter direction based on the normal at the hit point
        let mut scatter_direction = rec.normal + vec3::random_unit_vector();

        // Catch degenerate scatter direction - If the random unit vector we generate is exactly opposite the normal vector, the two will sum to zero, which will result in a zero scatter direction vector
        if scatter_direction.near_zero() {
            scatter_direction = rec.normal;
        }

        *attenuation = self.albedo; // albedo = surface reflectance color (what fraction of light is reflected)
        *scattered = Ray::new(rec.p, scatter_direction);
        true
    }
}

// --------------------------------------------Metal--------------------------------------------

pub struct Metal {
    albedo: Color,
    fuzz: f64,
}

impl Metal {
    pub fn new(a: Color, f: f64) -> Metal {
        Metal {
            albedo: a,
            fuzz: if f < 1.0 { f } else { 1.0 },
        }
    }
}

impl Material for Metal {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        // Reflect the incoming ray direction around the normal at the hit point
        let reflected = vec3::reflect(vec3::unit_vector(r_in.direction()), rec.normal);

        *attenuation = self.albedo;
        *scattered = Ray::new(rec.p, reflected + self.fuzz * vec3::random_in_unit_sphere());

        // Make sure material only reflect outward the object and it is valid
        vec3::dot(scattered.direction(), rec.normal) > 0.0
    }
}

// ------------------------------------------Dielectric------------------------------------------
// Material like glass or water (transparent, but bends light)

pub struct Dielectric {
    ir: f64, // Index of refraction
}

impl Dielectric {
    pub fn new(index_of_refraction: f64) -> Dielectric {
        Dielectric {
            ir: index_of_refraction,
        }
    }

    // This solves Snell's law for the angle of refraction - real glass has reflectivity that varies with angle (look at a window at a steep angle and it becomes a mirror)
    fn reflectance(cosine: f64, ref_idx: f64) -> f64 {
        // Use Schlick's approximation for reflectance
        let mut r0 = (1.0 - ref_idx) / (1.0 + ref_idx);
        r0 = r0 * r0;
        r0 + (1.0 - r0) * f64::powf(1.0 - cosine, 5.0)
    }
}

impl Material for Dielectric {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color,
        scattered: &mut Ray,
    ) -> bool {
        let refraction_ratio = if rec.front_face {
            1.0 / self.ir
        } else {
            self.ir
        };

        let unit_direction = vec3::unit_vector(r_in.direction());
        let cos_theta = f64::min(vec3::dot(-unit_direction, rec.normal), 1.0);
        let sin_theta = f64::sqrt(1.0 - cos_theta * cos_theta);

        let cannot_refract = refraction_ratio * sin_theta > 1.0;
        let direction = if cannot_refract
            || Self::reflectance(cos_theta, refraction_ratio) > common::random_double()
        {
            vec3::reflect(unit_direction, rec.normal)
        } else {
            vec3::refract(unit_direction, rec.normal, refraction_ratio)
        };

        *attenuation = Color::new(1.0, 1.0, 1.0);
        *scattered = Ray::new(rec.p, direction);
        true
    }
}

// ------------------------------------------Emissive------------------------------------------
// Material that emits light (like a lamp or glowing object)

pub struct Emissive {
    emit_color: Color,
    intensity: f64,
}

impl Emissive {
    pub fn new(color: Color, intensity: f64) -> Emissive {
        Emissive {
            emit_color: color,
            intensity,
        }
    }
}

impl Material for Emissive {
    fn scatter(
        &self,
        _r_in: &Ray,
        _rec: &HitRecord,
        _attenuation: &mut Color,
        _scattered: &mut Ray,
    ) -> bool {
        false // Emissive materials don't scatter light, they emit it
    }

    fn emitted(&self) -> Color {
        self.emit_color * self.intensity
    }
}
