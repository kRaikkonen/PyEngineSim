//! Elastic data of what engines and exhausts are made of.  Handbook values;
//! `eta` is the loss factor of the part AS ASSEMBLED (joints, gaskets, oil),
//! which is 10-100 times the bare metal's 1e-4..1e-3 (blocks 0.01-0.05).

#[derive(Clone, Copy, Debug)]
pub struct Material {
    /// Young's modulus (Pa)
    pub e: f64,
    /// density (kg/m^3)
    pub rho: f64,
    pub eta: f64,
    /// relative loss of modulus per kelvin above 20 C
    soften: f64,
}

pub const ALUMINIUM: Material = Material { e: 71e9, rho: 2700.0, eta: 0.024, soften: 6.0e-4 };
pub const GREY_IRON: Material = Material { e: 110e9, rho: 7150.0, eta: 0.036, soften: 3.0e-4 };
pub const CGI: Material = Material { e: 145e9, rho: 7100.0, eta: 0.032, soften: 3.0e-4 };
pub const MAGNESIUM: Material = Material { e: 44e9, rho: 1810.0, eta: 0.035, soften: 8.0e-4 };
pub const STEEL: Material = Material { e: 205e9, rho: 7850.0, eta: 0.040, soften: 4.0e-4 };
/// 300/400-series exhaust stainless.  As a bolted, gasketed header, welded
/// into a bundle whose tubes ring on different notes: 0.01-0.03, thin bright
/// alloys at the lower end.
pub const STAINLESS: Material = Material { e: 200e9, rho: 7850.0, eta: 0.028, soften: 4.4e-4 };
/// CP2 / Ti-1.2ASN: loses modulus fast with heat, and rings longer (less
/// scale, less internal friction)
pub const TITANIUM: Material = Material { e: 106e9, rho: 4500.0, eta: 0.020, soften: 5.6e-4 };
pub const INCONEL: Material = Material { e: 206e9, rho: 8300.0, eta: 0.024, soften: 3.2e-4 };
/// PA66-GF30 at 90 C and moisture balance: modulus 9.5 GPa dry -> about 5.5
pub const NYLON_GF: Material = Material { e: 5.5e9, rho: 1370.0, eta: 0.050, soften: 0.0 };

impl Material {
    pub fn hot(self, celsius: f64) -> Material {
        Material { e: self.e * (1.0 - self.soften * (celsius - 20.0)).clamp(0.3, 1.0), ..self }
    }
    /// speed of longitudinal waves in a plate (m/s), Poisson's ratio 0.3
    pub fn c_plate(&self) -> f64 {
        (self.e / (self.rho * (1.0 - 0.09))).sqrt()
    }
    /// ... and in a bar
    pub fn c_bar(&self) -> f64 {
        (self.e / self.rho).sqrt()
    }
    pub fn block(name: &str) -> Material {
        match name {
            "cast_iron" => GREY_IRON,
            "cgi" => CGI,
            "magnesium" => MAGNESIUM,
            _ => ALUMINIUM,
        }
    }
    /// An exhaust wall and the gauge it is usually made in (mm).
    pub fn exhaust(name: &str) -> (Material, f64) {
        match name {
            "titanium" => (TITANIUM, 1.0),
            "inconel" => (INCONEL, 0.9),
            "aluminium" => (ALUMINIUM, 2.0),
            "iron" | "cast_iron" => (GREY_IRON, 4.5),
            _ => (STAINLESS, 1.6),
        }
    }
}
