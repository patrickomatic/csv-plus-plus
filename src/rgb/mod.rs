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
    // TODO: allow for an alpha channel
}

impl Rgb {
    pub(crate) fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    pub(crate) fn to_argb(&self) -> String {
        format!("FF{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn to_argb() {
        let rgb = Rgb {
            r: 255,
            g: 0,
            b: 17,
        };

        assert_eq!(rgb.to_argb(), "FFFF0011");
    }
}
