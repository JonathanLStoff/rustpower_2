use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StoneKind {
    Marble = 0,
    Basalt = 1,
    MarbleBrick = 2,
    BasaltCobblestone = 3,
    BasaltBrick = 4,
    BasaltChiseled = 5,
    BasaltPaver = 6,
}

pub const STONE_KINDS: [StoneKind; 7] = [
    StoneKind::Marble,
    StoneKind::Basalt,
    StoneKind::MarbleBrick,
    StoneKind::BasaltCobblestone,
    StoneKind::BasaltBrick,
    StoneKind::BasaltChiseled,
    StoneKind::BasaltPaver,
];

impl StoneKind {
    pub fn from_meta(md: u8) -> Option<Self> {
        STONE_KINDS.get(md as usize).copied()
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Marble => "rustpower_2:marble",
            Self::Basalt => "rustpower_2:basalt",
            Self::MarbleBrick => "rustpower_2:marble_brick",
            Self::BasaltCobblestone => "rustpower_2:basalt_cobblestone",
            Self::BasaltBrick => "rustpower_2:basalt_brick",
            Self::BasaltChiseled => "rustpower_2:basalt_chiseled",
            Self::BasaltPaver => "rustpower_2:basalt_paver",
        }
    }

    pub fn hardness(self) -> f32 {
        match self {
            Self::Marble | Self::MarbleBrick => 1.0,
            _ => 2.5,
        }
    }

    pub fn blast_resistance(self) -> f32 {
        match self {
            Self::Marble | Self::MarbleBrick => 6.0,
            _ => 12.0,
        }
    }

    pub fn drop_kind(self) -> StoneKind {
        match self {
            Self::Basalt | Self::BasaltPaver => Self::BasaltCobblestone,
            k => k,
        }
    }
}

pub fn hardness_for_meta(md: u8) -> f32 {
    StoneKind::from_meta(md).map_or(3.0, StoneKind::hardness)
}

pub fn blast_resistance_for_meta(md: u8) -> f32 {
    StoneKind::from_meta(md).map_or(6.0, StoneKind::blast_resistance)
}

pub const MARBLE_POCKETS_PER_CHUNK: u32 = 4;
pub const MARBLE_MIN_Y: i32 = 32;
pub const MARBLE_MAX_Y: i32 = 63;

pub const MARBLE_SEARCH_CEILING: i32 = 96;

pub fn marble_fill(
    start: (i32, i32, i32),
    count: u32,
    block_at: impl Fn(i32, i32, i32) -> BlockClass,
) -> Option<Vec<(i32, i32, i32)>> {
    let (x, y, z) = start;
    if block_at(x, y, z) != BlockClass::Air {
        return None;
    }
    let mut l = y;
    while block_at(x, l, z) != BlockClass::Stone {
        l += 1;
        if l > MARBLE_SEARCH_CEILING {
            return None;
        }
    }
    let mut queue: VecDeque<(i32, i32, i32, i32)> = VecDeque::new();
    let mut seen: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut out = Vec::new();
    let mut remaining = count;
    seen.insert((x, l, z));
    queue.push_back((x, l, z, 6));
    while remaining > 0 {
        let Some((px, py, pz, p)) = queue.pop_front() else {
            break;
        };
        if block_at(px, py, pz) != BlockClass::Stone {
            continue;
        }
        out.push((px, py, pz));
        let neighbours = [
            (px - 1, py, pz),
            (px + 1, py, pz),
            (px, py - 1, pz),
            (px, py + 1, pz),
            (px, py, pz - 1),
            (px, py, pz + 1),
        ];
        if p > 0 {
            let touches_air = neighbours
                .iter()
                .any(|&(a, b, c)| block_at(a, b, c) == BlockClass::Air);
            let np = if touches_air { 6 } else { p - 1 };
            for n in neighbours {
                if seen.insert(n) {
                    queue.push_back((n.0, n.1, n.2, np));
                }
            }
        }
        remaining -= 1;
    }
    Some(out)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockClass {
    Air,
    Stone,
    Other,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stone_numbers() {
        assert_eq!(hardness_for_meta(0), 1.0);
        assert_eq!(hardness_for_meta(2), 1.0);
        assert_eq!(hardness_for_meta(6), 2.5);
        assert_eq!(hardness_for_meta(9), 3.0);
        assert_eq!(blast_resistance_for_meta(1), 12.0);
        assert_eq!(blast_resistance_for_meta(2), 6.0);
        assert_eq!(StoneKind::Basalt.drop_kind(), StoneKind::BasaltCobblestone);
        assert_eq!(
            StoneKind::BasaltPaver.drop_kind(),
            StoneKind::BasaltCobblestone
        );
        assert_eq!(StoneKind::BasaltBrick.drop_kind(), StoneKind::BasaltBrick);
    }

    #[test]
    fn marble_fills_stone_above_air() {
        let f = |_x: i32, y: i32, _z: i32| {
            if y < 10 {
                BlockClass::Air
            } else {
                BlockClass::Stone
            }
        };
        let r = marble_fill((0, 5, 0), 20, f).unwrap();
        assert_eq!(r.len(), 20);
        assert_eq!(r[0], (0, 10, 0));
        assert!(marble_fill((0, 12, 0), 5, f).is_none());
        assert!(marble_fill((0, 0, 0), 5, |_, _, _| BlockClass::Air).is_none());
    }
}
