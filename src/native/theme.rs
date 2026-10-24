//! Accent tokens shared by native vector eyes and UI controls.
pub const DEFAULT: u32 = 0xff7debd5;
pub const PRESETS: [(&str, u32); 8] = [
    ("Mint", DEFAULT),
    ("Sky", 0xff75c9ff),
    ("Lilac", 0xffb6a0ff),
    ("Rose", 0xffff9dc4),
    ("Peach", 0xffffb58e),
    ("Amber", 0xffffd477),
    ("Lime", 0xffbce879),
    ("Ice", 0xffd8e9ef),
];
pub fn normalize(color: u32) -> u32 {
    0xff000000 | (color & 0xffffff)
}
pub fn hex(color: u32) -> String {
    format!("{:06X}", color & 0xffffff)
}
pub fn parse(text: &str) -> Option<u32> {
    let raw = text.trim().strip_prefix('#').unwrap_or(text.trim());
    if raw.len() != 6 || !raw.bytes().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(raw, 16).ok().map(normalize)
}
pub fn name(color: u32) -> &'static str {
    PRESETS
        .iter()
        .find(|(_, c)| *c == normalize(color))
        .map(|(n, _)| *n)
        .unwrap_or("Custom")
}
fn shade(color: u32, amount: u32) -> u32 {
    let channel = |shift: u32| (((color >> shift) & 255) * amount / 255) << shift;
    channel(16) | channel(8) | channel(0)
}
pub fn map(color: u32, accent: u32) -> u32 {
    let accent = normalize(accent);
    if accent == DEFAULT {
        return color;
    }
    let rgb = color & 0xffffff;
    let replacement = match rgb {
        0x7debd5 | 0xc7fff2 => accent & 0xffffff,
        0x245c4b | 0x315f57 | 0x254f48 => shade(accent, 87),
        0x183e34 | 0x234638 | 0x294a42 => shade(accent, 66),
        0x35b95e => shade(accent, 150),
        0x344737 => shade(accent, 70),
        0x17231f => shade(accent, 36),
        0x357e6b => shade(accent, 120),
        0x254d43 => shade(accent, 73),
        0x192923 => shade(accent, 43),
        _ => return color,
    };
    (color & 0xff000000) | replacement
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_requires_six_digits_and_roundtrips() {
        for (_, c) in PRESETS {
            assert_eq!(parse(&hex(c)), Some(c));
        }
        assert_eq!(parse(" #12abEF "), Some(0xff12abef));
        for raw in ["", "123", "#1234567", "GG0000", "１２３４５６"] {
            assert_eq!(parse(raw), None);
        }
    }
    #[test]
    fn remapping_preserves_alpha_semantics_and_default_palette() {
        for c in [0x407debd5, 0xffc7fff2, 0xff245c4b, 0xffff5265, 0xffffffff] {
            assert_eq!(map(c, DEFAULT), c);
        }
        assert_eq!(map(0x407debd5, 0xffb6a0ff), 0x40b6a0ff);
        assert_eq!(map(0xffff5265, 0xffb6a0ff), 0xffff5265);
        assert_eq!(map(0xffffffff, 0xffb6a0ff), 0xffffffff);
    }
}
