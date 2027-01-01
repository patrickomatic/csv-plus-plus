//! # Rgb
//!
//! RGB-parsing and formatting functionality
use serde::{Deserialize, Serialize};

mod display;
mod from;
mod try_from;

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// Opacity from 0 (transparent) to 255 (opaque).
    pub a: u8,
}

impl Rgb {
    /// Construct an opaque color.
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    pub(crate) const WHITE: Self = Self::new(255, 255, 255);

    // Spreadsheet cell styles need an opaque color. Round to the nearest byte.
    pub(crate) fn over(&self, background: &Self) -> Self {
        let alpha = u32::from(self.a);
        let blend = |front: u8, back: u8| {
            let sum = u32::from(front) * alpha + u32::from(back) * (255 - alpha);
            // The weighted average is always in 0..=255.
            #[allow(clippy::cast_possible_truncation)]
            let channel = ((sum + 127) / 255) as u8;
            channel
        };
        Self::new(
            blend(self.r, background.r),
            blend(self.g, background.g),
            blend(self.b, background.b),
        )
    }

    pub(crate) fn to_argb(&self) -> String {
        format!("{:02X}{:02X}{:02X}{:02X}", self.a, self.r, self.g, self.b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_argb() {
        let rgb = Rgb {
            a: 255,
            r: 255,
            g: 0,
            b: 17,
        };

        assert_eq!(rgb.to_argb(), "FFFF0011");
    }
}
