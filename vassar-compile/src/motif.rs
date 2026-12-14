// Vassar
// Copyright (c) 2026- Joseph Hobbs
//! Motif enumeration.

#[derive(Clone, Copy, Debug)]
pub enum Motif {
    /// 64-bit floating point.
    Float64,
}

impl TryFrom<&str> for Motif {
    type Error = &'static str;

    fn try_from(string: &str) -> Result<Self, Self::Error> {
        use Motif::*;
        let result = match string {
            "f64" => Float64,
            _ => return Err("unrecognized motif"),
        };

        Ok(result)
    }
}
