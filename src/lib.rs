//! Colour vision simulator for `raster.filter@1.0`.
//!
//! Protanopia, deuteranopia and tritanopia use the full-severity matrices of Machado, Oliveira and
//! Fernandes, "A Physiologically-based Model for Simulation of Color Vision Deficiency" (IEEE TVCG
//! 15(6), 2009), applied to linear-light RGB. Milder severities blend the matrix with the identity,
//! which approximates the paper's per-severity matrices. Achromatopsia keeps only relative
//! luminance (Rec. 709 weights).
//!
//! Each pixel depends only on itself, so tiles always agree with the whole frame.

#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unimplemented,
    clippy::todo,
    clippy::unreachable
)]

type Matrix = [[f64; 3]; 3];

const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

const PROTANOPIA: Matrix = [
    [0.152_286, 1.052_583, -0.204_868],
    [0.114_503, 0.786_281, 0.099_216],
    [-0.003_882, -0.048_116, 1.051_998],
];

const DEUTERANOPIA: Matrix = [
    [0.367_322, 0.860_646, -0.227_968],
    [0.280_085, 0.672_501, 0.047_413],
    [-0.011_820, 0.042_940, 0.968_881],
];

const TRITANOPIA: Matrix = [
    [1.255_528, -0.076_749, -0.178_779],
    [-0.078_411, 0.930_809, 0.147_602],
    [0.004_733, 0.691_367, 0.303_900],
];

const LUMA: [f64; 3] = [0.2126, 0.7152, 0.0722];

const ACHROMATOPSIA: Matrix = [LUMA, LUMA, LUMA];

/// The deficiency to simulate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Protanopia,
    Deuteranopia,
    Tritanopia,
    Achromatopsia,
}

impl Kind {
    pub fn from_id(id: &str) -> Result<Self, String> {
        match id {
            "protanopia" => Ok(Self::Protanopia),
            "deuteranopia" => Ok(Self::Deuteranopia),
            "tritanopia" => Ok(Self::Tritanopia),
            "achromatopsia" => Ok(Self::Achromatopsia),
            other => Err(format!("unknown kind {other:?}")),
        }
    }

    fn matrix(self) -> Matrix {
        match self {
            Self::Protanopia => PROTANOPIA,
            Self::Deuteranopia => DEUTERANOPIA,
            Self::Tritanopia => TRITANOPIA,
            Self::Achromatopsia => ACHROMATOPSIA,
        }
    }
}

/// The matrix for a severity in [0, 1]: identity at 0, the full deficiency at 1.
pub fn matrix(kind: Kind, severity: f64) -> Matrix {
    let t = if severity.is_finite() {
        severity.clamp(0.0, 1.0)
    } else {
        1.0
    };
    let full = kind.matrix();
    let mut m = IDENTITY;
    for (r, row) in m.iter_mut().enumerate() {
        for (c, v) in row.iter_mut().enumerate() {
            *v += (full[r][c] - *v) * t;
        }
    }
    m
}

/// sRGB transfer, extended to values outside [0, 1] by mirroring (sign kept).
pub fn decode(v: f64) -> f64 {
    let a = v.abs();
    let l = if a <= 0.040_45 {
        a / 12.92
    } else {
        ((a + 0.055) / 1.055).powf(2.4)
    };
    l.copysign(v)
}

pub fn encode(v: f64) -> f64 {
    let a = v.abs();
    let e = if a <= 0.003_130_8 {
        a * 12.92
    } else {
        1.055 * a.powf(1.0 / 2.4) - 0.055
    };
    e.copysign(v)
}

fn finite(v: f32) -> f64 {
    if v.is_finite() { f64::from(v) } else { 0.0 }
}

/// Simulates one premultiplied RGBA pixel. `linear` says the values are linear light.
pub fn pixel(m: &Matrix, p: [f32; 4], linear: bool) -> [f32; 4] {
    let a = finite(p[3]).clamp(0.0, 1.0);
    if a == 0.0 {
        return [0.0; 4];
    }
    // Straight linear-light colour.
    let rgb = [0, 1, 2].map(|i| {
        let straight = finite(p[i]) / a;
        if linear { straight } else { decode(straight) }
    });
    let out = m.map(|row| (row[0] * rgb[0] + row[1] * rgb[1] + row[2] * rgb[2]).max(0.0));
    let back = out.map(|v| if linear { v } else { encode(v) });
    let f = |v: f64| {
        let v = (v * a) as f32;
        if v.is_finite() { v } else { 0.0 }
    };
    [f(back[0]), f(back[1]), f(back[2]), a as f32]
}

/// Simulates every pixel of a premultiplied RGBA buffer in place.
pub fn simulate(pixels: &mut [f32], kind: Kind, severity: f64, linear: bool) -> Result<(), String> {
    if !pixels.len().is_multiple_of(4) {
        return Err("the pixel buffer is not RGBA".into());
    }
    let m = matrix(kind, severity);
    for px in pixels.chunks_exact_mut(4) {
        let out = pixel(&m, [px[0], px[1], px[2], px[3]], linear);
        px.copy_from_slice(&out);
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn apply(ctx: &craft_guest::FilterCtx, img: &mut craft_guest::Image<'_>) -> Result<(), String> {
    let kind = Kind::from_id(ctx.choice("kind")?)?;
    let severity = ctx.f("severity")? / 100.0;
    let expected = (img.width as usize)
        .checked_mul(img.height as usize)
        .and_then(|n| n.checked_mul(4));
    if expected != Some(img.pixels.len()) {
        return Err("the pixel buffer does not match its size".into());
    }
    simulate(img.pixels, kind, severity, ctx.color == "linear-srgb")
}

#[cfg(target_arch = "wasm32")]
craft_guest::filter!(apply);

#[cfg(test)]
mod tests;
