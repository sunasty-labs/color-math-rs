//! # Sunasty Color Math
//!
//! Zero-dependency Rust library for sRGB, OKLCH, relative luminance, and WCAG 2.1 contrast calculation.
//!
//! Developed for the [Sunasty Color Picker](https://sunasty.com/color-picker/) client-side tool
//! and the [Sunasty Developer Utilities](https://sunasty.com/dev/).

use std::f64::consts::PI;

/// Represents an 8-bit sRGB color.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// Represents a cylindrical OKLCH perceptual color (`L`, `C`, `H`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    pub l: f64,
    pub c: f64,
    pub h: f64,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Parse a 3 or 6-digit hex string with or without leading '#'.
    pub fn from_hex(hex: &str) -> Result<Self, &'static str> {
        let clean = hex.trim().trim_start_matches('#');
        let expanded = match clean.len() {
            3 => {
                let mut s = String::with_capacity(6);
                for c in clean.chars() {
                    s.push(c);
                    s.push(c);
                }
                s
            }
            6 => clean.to_string(),
            _ => return Err("Invalid hex length"),
        };

        let val = u32::from_str_radix(&expanded, 16).map_err(|_| "Invalid hex characters")?;
        Ok(Self {
            r: ((val >> 16) & 0xFF) as u8,
            g: ((val >> 8) & 0xFF) as u8,
            b: (val & 0xFF) as u8,
        })
    }

    /// Format as `#rrggbb`.
    pub fn to_hex(&self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
    }

    /// Convert 8-bit sRGB channel to linear light.
    pub fn linearize(val: u8) -> f64 {
        let v = (val as f64) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    }

    /// Convert a linear light intensity [0.0, 1.0] back to an 8-bit sRGB channel.
    pub fn delinearize(lin: f64) -> u8 {
        let v = lin.clamp(0.0, 1.0);
        let srgb = if v <= 0.0031308 {
            12.92 * v
        } else {
            1.055 * v.powf(1.0 / 2.4) - 0.055
        };
        (srgb * 255.0).round().clamp(0.0, 255.0) as u8
    }

    /// Compute WCAG 2.1 relative luminance (0.0 to 1.0).
    pub fn relative_luminance(&self) -> f64 {
        0.2126 * Self::linearize(self.r)
            + 0.7152 * Self::linearize(self.g)
            + 0.0722 * Self::linearize(self.b)
    }

    /// Calculate floored 2-decimal WCAG 2.1 contrast ratio between two colors (1.0 to 21.0).
    pub fn contrast_ratio(&self, other: &Self) -> f64 {
        let l1 = self.relative_luminance();
        let l2 = other.relative_luminance();
        let lighter = l1.max(l2);
        let darker = l1.min(l2);
        let ratio = (lighter + 0.05) / (darker + 0.05);
        (ratio * 100.0).floor() / 100.0
    }

    /// Convert this sRGB color into cylindrical OKLCH perceptual coordinates.
    pub fn to_oklch(&self) -> Oklch {
        let lr = Self::linearize(self.r);
        let lg = Self::linearize(self.g);
        let lb = Self::linearize(self.b);

        let l = (0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb).cbrt();
        let m = (0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb).cbrt();
        let s = (0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb).cbrt();

        let ok_l = 0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s;
        let ok_a = 1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s;
        let ok_b = 0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s;

        let c = ok_a.hypot(ok_b);
        let mut h = (ok_b.atan2(ok_a) * 180.0 / PI).rem_euclid(360.0);
        if h >= 360.0 {
            h = 0.0;
        }

        Oklch {
            l: (ok_l * 10000.0).round() / 10000.0,
            c: (c * 10000.0).round() / 10000.0,
            h: (h * 100.0).round() / 100.0,
        }
    }
}

impl Oklch {
    /// Creates an [`Oklch`] color coordinate.
    pub const fn new(l: f64, c: f64, h: f64) -> Self {
        Self { l, c, h }
    }

    /// Converts cylindrical OKLCH coordinates back into an 8-bit [`Rgb`] color.
    pub fn to_rgb(&self) -> Rgb {
        let h_rad = self.h * PI / 180.0;
        let ok_a = self.c * h_rad.cos();
        let ok_b = self.c * h_rad.sin();

        let l = self.l + 0.3963377774 * ok_a + 0.2158037573 * ok_b;
        let m = self.l - 0.1055613458 * ok_a - 0.0638541728 * ok_b;
        let s = self.l - 0.0894841775 * ok_a - 1.2914855480 * ok_b;

        let l3 = l * l * l;
        let m3 = m * m * m;
        let s3 = s * s * s;

        let lr = 4.0767416621 * l3 - 3.3077115913 * m3 + 0.2309699292 * s3;
        let lg = -1.2684380046 * l3 + 2.6097574011 * m3 - 0.3413193965 * s3;
        let lb = -0.0041960863 * l3 - 0.7034186147 * m3 + 1.7076147010 * s3;

        Rgb {
            r: Rgb::delinearize(lr),
            g: Rgb::delinearize(lg),
            b: Rgb::delinearize(lb),
        }
    }
}

/// Evaluation of WCAG 2.1 conformance levels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WcagConformance {
    pub ratio: f64,
    pub aa_normal: bool,
    pub aa_large: bool,
    pub aaa_normal: bool,
    pub aaa_large: bool,
}

impl WcagConformance {
    pub fn evaluate(ratio: f64) -> Self {
        Self {
            ratio,
            aa_normal: ratio >= 4.5,
            aa_large: ratio >= 3.0,
            aaa_normal: ratio >= 7.0,
            aaa_large: ratio >= 4.5,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hex_parsing() {
        assert_eq!(Rgb::from_hex("#ffffff"), Ok(Rgb::new(255, 255, 255)));
        assert_eq!(Rgb::from_hex(" #0f766e "), Ok(Rgb::new(15, 118, 110)));
        assert_eq!(Rgb::from_hex("000000"), Ok(Rgb::new(0, 0, 0)));
        assert_eq!(Rgb::from_hex("#fff"), Ok(Rgb::new(255, 255, 255)));
        assert!(Rgb::from_hex("#12").is_err());
    }

    #[test]
    fn test_contrast() {
        let white = Rgb::new(255, 255, 255);
        let black = Rgb::new(0, 0, 0);
        let ratio = white.contrast_ratio(&black);
        assert_eq!(ratio, 21.0);

        let conf = WcagConformance::evaluate(ratio);
        assert!(conf.aa_normal);
        assert!(conf.aaa_normal);

        let low = WcagConformance::evaluate(4.49);
        assert!(!low.aa_normal);
        assert!(low.aa_large);
    }

    #[test]
    fn test_oklch_roundtrip() {
        let teal = Rgb::new(15, 118, 110);
        let oklch = teal.to_oklch();
        assert!((oklch.l - 0.51).abs() < 0.02);
        assert!((oklch.c - 0.09).abs() < 0.02);
        assert_eq!(oklch.to_rgb(), teal);
    }
}
