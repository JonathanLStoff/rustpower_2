use serde::{Deserialize, Serialize};

pub const LAMP_BLOCK_ID: &str = "rustpower_2:lamp";
pub const LAMP_LIT_BLOCK_ID: &str = "rustpower_2:lamp_lit";
pub const LAMP_INVERTED_BLOCK_ID: &str = "rustpower_2:lamp_inverted";
pub const LAMP_INVERTED_LIT_BLOCK_ID: &str = "rustpower_2:lamp_inverted_lit";
pub const CAGE_LAMP_BLOCK_ID: &str = "rustpower_2:cage_lamp";
pub const CAGE_LAMP_INVERTED_BLOCK_ID: &str = "rustpower_2:cage_lamp_inverted";

pub const LAMP_COLORS: usize = 16;

pub const LAMP_HARDNESS: f32 = 0.3;

pub const LAMP_RESISTANCE: f32 = 1.5;

pub const LIT_LIGHT_LEVEL: u8 = 15;

pub const UNLIT_LIGHT_LEVEL: u8 = 0;

pub const LIGHT_COLORS: [u32; 16] = [
    16777215,
    12608256,
    11868853,
    7308529,
    12566272,
    7074048,
    15812213,
    5460819,
    9671571,
    34695,
    6160576,
    1250240,
    5187328,
    558848,
    10620678,
    2039583,
];

pub const COLOR_NAMES: [&str; 16] = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LampKind {
    Standard,
    StandardLit,
    Inverted,
    InvertedLit,
}

impl LampKind {
    pub fn is_lit(self) -> bool {
        matches!(self, Self::StandardLit | Self::InvertedLit)
    }

    pub fn is_inverted(self) -> bool {
        matches!(self, Self::Inverted | Self::InvertedLit)
    }

    pub fn block_id(self) -> &'static str {
        match self {
            Self::Standard => LAMP_BLOCK_ID,
            Self::StandardLit => LAMP_LIT_BLOCK_ID,
            Self::Inverted => LAMP_INVERTED_BLOCK_ID,
            Self::InvertedLit => LAMP_INVERTED_LIT_BLOCK_ID,
        }
    }

    pub fn from_block_id(id: &str) -> Option<Self> {
        match id {
            LAMP_BLOCK_ID => Some(Self::Standard),
            LAMP_LIT_BLOCK_ID => Some(Self::StandardLit),
            LAMP_INVERTED_BLOCK_ID => Some(Self::Inverted),
            LAMP_INVERTED_LIT_BLOCK_ID => Some(Self::InvertedLit),
            _ => None,
        }
    }
}

pub fn swapped(id: &str, powered: bool) -> Option<&'static str> {
    let (dark, lit, inverted) = match id.strip_prefix("rustpower_2:")? {
        "lamp_lit" => (LAMP_BLOCK_ID, "rustpower_2:lamp_lit", false),
        "lamp_inverted" | "lamp_inverted_lit" => {
            (LAMP_INVERTED_BLOCK_ID, LAMP_INVERTED_LIT_BLOCK_ID, true)
        }
        "lumar_fixture" | "lumar_fixture_lit" => (
            "rustpower_2:lumar_fixture",
            "rustpower_2:lumar_fixture_lit",
            false,
        ),
        "lumar_fixture_inverted" | "lumar_fixture_inverted_lit" => (
            "rustpower_2:lumar_fixture_inverted",
            "rustpower_2:lumar_fixture_inverted_lit",
            true,
        ),
        "cage_lamp" | "cage_lamp_lit" => (CAGE_LAMP_BLOCK_ID, "rustpower_2:cage_lamp_lit", false),
        "cage_lamp_inverted" | "cage_lamp_inverted_lit" => (
            CAGE_LAMP_INVERTED_BLOCK_ID,
            "rustpower_2:cage_lamp_inverted_lit",
            true,
        ),
        _ => return None,
    };
    let wanted = if powered != inverted { lit } else { dark };
    (wanted != id).then_some(wanted)
}

pub fn is_lamp_block(id: &str) -> bool {
    LampKind::from_block_id(id).is_some()
}

pub fn is_lit(id: &str) -> bool {
    LampKind::from_block_id(id).is_some_and(|k| k.is_lit())
}

pub fn is_inverted(id: &str) -> bool {
    LampKind::from_block_id(id).is_some_and(|k| k.is_inverted())
}

pub fn light_emission(id: &str) -> u8 {
    if is_lit(id) {
        LIT_LIGHT_LEVEL
    } else {
        UNLIT_LIGHT_LEVEL
    }
}

pub fn check_power_state(
    current_id: &str,
    color: u8,
    is_powered: bool,
) -> Option<(&'static str, u8)> {
    let kind = LampKind::from_block_id(current_id)?;
    let color_meta = color & 0x0F;

    match kind {
        LampKind::Standard => {
            if is_powered {
                Some((LAMP_LIT_BLOCK_ID, color_meta))
            } else {
                None
            }
        }
        LampKind::StandardLit => {
            if !is_powered {
                Some((LAMP_BLOCK_ID, color_meta))
            } else {
                None
            }
        }
        LampKind::Inverted => {
            if !is_powered {
                Some((LAMP_INVERTED_LIT_BLOCK_ID, color_meta))
            } else {
                None
            }
        }
        LampKind::InvertedLit => {
            if is_powered {
                Some((LAMP_INVERTED_BLOCK_ID, color_meta))
            } else {
                None
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pass0RenderInfo {
    pub bounds: [f64; 6],
    pub sprite_index: u32,
    pub emissive: bool,
    pub local_lights: [f32; 6],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pass1BloomInfo {
    pub bounds: [f64; 6],
    pub rgb_tint: [f32; 3],
    pub alpha: f32,
    pub blend_src: u32,
    pub blend_dst: u32,
}

pub fn pass0_render(block_id: &str, color: u8) -> Option<Pass0RenderInfo> {
    let kind = LampKind::from_block_id(block_id)?;
    let md = (color & 0x0F) as u32;

    if kind.is_lit() {
        Some(Pass0RenderInfo {
            bounds: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            sprite_index: 32 + md,
            emissive: true,
            local_lights: [1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        })
    } else {
        Some(Pass0RenderInfo {
            bounds: [0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            sprite_index: 16 + md,
            emissive: false,
            local_lights: [0.5, 1.0, 0.8, 0.8, 0.6, 0.6],
        })
    }
}

pub fn pass1_bloom(block_id: &str, color: u8) -> Option<Pass1BloomInfo> {
    let kind = LampKind::from_block_id(block_id)?;
    if !kind.is_lit() {
        return None;
    }

    let md = (color & 0x0F) as usize;
    let tc = LIGHT_COLORS[md];
    let r = ((tc >> 16) & 0xFF) as f32 / 255.0;
    let g = ((tc >> 8) & 0xFF) as f32 / 255.0;
    let b = (tc & 0xFF) as f32 / 255.0;

    Some(Pass1BloomInfo {
        bounds: [-0.05, -0.05, -0.05, 1.05, 1.05, 1.05],
        rgb_tint: [r, g, b],
        alpha: 0.5,
        blend_src: 770,
        blend_dst: 1,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lamps_swap_for_their_lit_block() {
        assert_eq!(
            swapped("rustpower_2:lumar_fixture", true),
            Some("rustpower_2:lumar_fixture_lit")
        );
        assert_eq!(swapped("rustpower_2:lumar_fixture", false), None);
        assert_eq!(
            swapped("rustpower_2:lamp_inverted", false),
            Some(LAMP_INVERTED_LIT_BLOCK_ID)
        );
        assert_eq!(
            swapped("rustpower_2:lamp_inverted_lit", true),
            Some(LAMP_INVERTED_BLOCK_ID)
        );
        assert_eq!(swapped("rustpower_2:cage_lamp_inverted_lit", false), None);
        assert_eq!(swapped("rustpower_2:lamp_lit", false), Some(LAMP_BLOCK_ID));
        assert_eq!(swapped(LAMP_BLOCK_ID, true), None);
    }

    #[test]
    fn test_lamp_constants_and_colors() {
        assert_eq!(LAMP_COLORS, 16);
        assert_eq!(LIGHT_COLORS.len(), 16);
        assert_eq!(COLOR_NAMES.len(), 16);
        assert_eq!(LIGHT_COLORS[0], 0xFFFFFF);
        assert_eq!(LIGHT_COLORS[15], 2039583);
        assert_eq!(LAMP_HARDNESS, 0.3);
        assert_eq!(LAMP_RESISTANCE, 1.5);
    }

    #[test]
    fn test_lamp_emission_levels() {
        assert_eq!(light_emission(LAMP_BLOCK_ID), 0);
        assert_eq!(light_emission(LAMP_LIT_BLOCK_ID), 15);
        assert_eq!(light_emission(LAMP_INVERTED_BLOCK_ID), 0);
        assert_eq!(light_emission(LAMP_INVERTED_LIT_BLOCK_ID), 15);
    }

    #[test]
    fn test_lamp_power_toggle_standard() {
        for c in 0..16 {

            assert_eq!(check_power_state(LAMP_BLOCK_ID, c, false), None);

            assert_eq!(
                check_power_state(LAMP_BLOCK_ID, c, true),
                Some((LAMP_LIT_BLOCK_ID, c))
            );

            assert_eq!(check_power_state(LAMP_LIT_BLOCK_ID, c, true), None);

            assert_eq!(
                check_power_state(LAMP_LIT_BLOCK_ID, c, false),
                Some((LAMP_BLOCK_ID, c))
            );
        }
    }

    #[test]
    fn test_lamp_power_toggle_inverted() {
        for c in 0..16 {

            assert_eq!(
                check_power_state(LAMP_INVERTED_LIT_BLOCK_ID, c, false),
                None
            );

            assert_eq!(
                check_power_state(LAMP_INVERTED_LIT_BLOCK_ID, c, true),
                Some((LAMP_INVERTED_BLOCK_ID, c))
            );

            assert_eq!(check_power_state(LAMP_INVERTED_BLOCK_ID, c, true), None);

            assert_eq!(
                check_power_state(LAMP_INVERTED_BLOCK_ID, c, false),
                Some((LAMP_INVERTED_LIT_BLOCK_ID, c))
            );
        }
    }

    #[test]
    fn test_pass0_and_pass1_rendering() {
        for c in 0..16 {

            let p0_off = pass0_render(LAMP_BLOCK_ID, c).unwrap();
            assert_eq!(p0_off.sprite_index, 16 + c as u32);
            assert!(!p0_off.emissive);
            assert_eq!(pass1_bloom(LAMP_BLOCK_ID, c), None);

            let p0_on = pass0_render(LAMP_LIT_BLOCK_ID, c).unwrap();
            assert_eq!(p0_on.sprite_index, 32 + c as u32);
            assert!(p0_on.emissive);

            let p1 = pass1_bloom(LAMP_LIT_BLOCK_ID, c).unwrap();
            assert_eq!(p1.bounds, [-0.05, -0.05, -0.05, 1.05, 1.05, 1.05]);
            assert_eq!(p1.alpha, 0.5);
            assert_eq!(p1.blend_src, 770);
            assert_eq!(p1.blend_dst, 1);
        }
    }
}
