//! The colour value: sRGB channels on a 0–255 scale and an alpha in 0–1, with source-over
//! compositing (CSS Compositing 1 §5.1, simple alpha compositing) and the hex form used in
//! `fgColor`/`bgColor`/`shadowColor` data.

use alloc::format;
use alloc::string::String;

/// An sRGB colour. Channels are 0–255 and may hold fractions (colours converted from other
/// spaces, or composited exactly); alpha is 0–1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

/// `Math.round` as JavaScript defines it: halves round towards +∞.
pub fn js_round(x: f64) -> f64 {
    libm::floor(x + 0.5)
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    if x.is_nan() { lo } else { x.clamp(lo, hi) }
}

impl Rgba {
    pub const TRANSPARENT: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 0.0,
    };
    pub const WHITE: Rgba = Rgba {
        r: 255.0,
        g: 255.0,
        b: 255.0,
        a: 1.0,
    };
    pub const BLACK: Rgba = Rgba {
        r: 0.0,
        g: 0.0,
        b: 0.0,
        a: 1.0,
    };

    /// A colour with channels clamped to 0–255 and alpha to 0–1 (NaN becomes 0).
    pub fn new(r: f64, g: f64, b: f64, a: f64) -> Rgba {
        Rgba {
            r: clamp(r, 0.0, 255.0),
            g: clamp(g, 0.0, 255.0),
            b: clamp(b, 0.0, 255.0),
            a: clamp(a, 0.0, 1.0),
        }
    }

    pub fn is_opaque(self) -> bool {
        self.a >= 1.0
    }

    pub fn is_transparent(self) -> bool {
        self.a <= 0.0
    }

    /// The colour with its alpha multiplied by `opacity` (an element's or ancestor's
    /// `opacity`, docs/spec/rules-visual-color-contrast-1.md, foreground step 2).
    pub fn with_opacity(self, opacity: f64) -> Rgba {
        Rgba::new(self.r, self.g, self.b, self.a * opacity)
    }

    /// Source-over: `self` painted on `backdrop`, each channel rounded with [`js_round`]. The
    /// rounding is observed: `rgba(255,255,255,.5)` over `rgba(0,0,0,.5)` over white is
    /// `#c0c0c0` with ratio 2.17 against `#808080`, which only holds when the inner result is
    /// rounded to 128 first. Use this for foregrounds and backgrounds.
    pub fn over(self, backdrop: Rgba) -> Rgba {
        let c = self.over_exact(backdrop);
        Rgba::new(js_round(c.r), js_round(c.g), js_round(c.b), c.a)
    }

    /// Source-over without rounding. The outline text-shadow colour is compared unrounded
    /// (`0 0 0.5px #000` gives `#929292` but ratio 3.12, which needs 145.6, not 146).
    pub fn over_exact(self, backdrop: Rgba) -> Rgba {
        let a = self.a + backdrop.a * (1.0 - self.a);
        if a <= 0.0 {
            return Rgba::TRANSPARENT;
        }
        let mix = |s: f64, d: f64| (s * self.a + d * backdrop.a * (1.0 - self.a)) / a;
        Rgba::new(
            mix(self.r, backdrop.r),
            mix(self.g, backdrop.g),
            mix(self.b, backdrop.b),
            a,
        )
    }

    /// Lower-case `#rrggbb`, each channel rounded with [`js_round`]; alpha is not shown
    /// (data colours are already flattened, rules-visual-color-contrast-1.md).
    pub fn to_hex(self) -> String {
        let byte = |x: f64| js_round(clamp(x, 0.0, 255.0)) as u8;
        format!(
            "#{:02x}{:02x}{:02x}",
            byte(self.r),
            byte(self.g),
            byte(self.b)
        )
    }

    /// The colour as Chrome serialises a computed sRGB colour: `rgb(r, g, b)` when opaque,
    /// else `rgba(r, g, b, a)`. Numbers use the shortest form that reads back exactly.
    pub fn to_css(self) -> String {
        if self.is_opaque() {
            format!("rgb({}, {}, {})", self.r, self.g, self.b)
        } else {
            format!("rgba({}, {}, {}, {})", self.r, self.g, self.b, self.a)
        }
    }
}
