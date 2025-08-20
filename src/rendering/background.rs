use crate::rendering::color::Color;
use crate::core::vec3::{Vec3, self as vec3};

pub struct Background {
    top_color: Color,
    bottom_color: Color,
    intensity: f64,
}

impl Background {
    pub fn new(top_color: Color, bottom_color: Color, intensity: f64) -> Background {
        Background {
            top_color,
            bottom_color,
            intensity,
        }
    }
    
    pub fn default_bright() -> Background {
        Background {
            top_color: Color::new(0.5, 0.7, 1.0),
            bottom_color: Color::new(1.0, 1.0, 1.0),
            intensity: 1.0,
        }
    }
    
    pub fn default_dark() -> Background {
        Background {
            top_color: Color::new(0.1, 0.1, 0.2),
            bottom_color: Color::new(0.2, 0.2, 0.2),
            intensity: 0.3,
        }
    }
    
    pub fn solid_color(color: Color, intensity: f64) -> Background {
        Background {
            top_color: color,
            bottom_color: color,
            intensity,
        }
    }
    
    pub fn get_color(&self, direction: Vec3) -> Color {
        let unit_direction = vec3::unit_vector(direction);
        let t = 0.5 * (unit_direction.y() + 1.0);
        let base_color = (1.0 - t) * self.bottom_color + t * self.top_color;
        base_color * self.intensity
    }
}