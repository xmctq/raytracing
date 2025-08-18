use crate::color::Color;
use crate::hittable::HitRecord;
use crate::ray::Ray;
use crate::vec3;

pub trait Material {
    fn scatter(
        &self,
        r_in: &Ray,
        rec: &HitRecord,
        attenuation: &mut Color, // tells how much the ray’s color should be dimmed
        scattered: &mut Ray,
    ) -> bool;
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
