pub const COBBLESTONE: &str = "minecraft:cobblestone";
pub const MOSSY_COBBLESTONE: &str = "minecraft:mossy_cobblestone";
pub const STONE_BRICKS: &str = "minecraft:stone_bricks";
pub const MOSSY_STONE_BRICKS: &str = "minecraft:mossy_stone_bricks";
pub const CRACKED_STONE_BRICKS: &str = "minecraft:cracked_stone_bricks";
pub const WATER: &str = "minecraft:water";
pub const FLOWING_WATER: &str = "minecraft:flowing_water";
pub const LAVA: &str = "minecraft:lava";
pub const FLOWING_LAVA: &str = "minecraft:flowing_lava";
pub const AIR: &str = "minecraft:air";

pub fn is_water(id: &str) -> bool {
    let stripped = id.strip_prefix("minecraft:").unwrap_or(id);
    stripped == "water" || stripped == "flowing_water"
}

pub fn is_lava(id: &str) -> bool {
    let stripped = id.strip_prefix("minecraft:").unwrap_or(id);
    stripped == "lava" || stripped == "flowing_lava"
}

pub fn is_air(id: &str) -> bool {
    let stripped = id.strip_prefix("minecraft:").unwrap_or(id);
    stripped == "air" || stripped == "cave_air" || stripped == "void_air"
}

pub fn try_crack_brick(
    get_block: impl Fn(i32, i32, i32) -> &'static str,
    pos: (i32, i32, i32),
    rng_coin_flip: bool,
) -> Option<&'static str> {
    let (x, y, z) = pos;
    let faces = [
        (x - 1, y, z),
        (x + 1, y, z),
        (x, y - 1, z),
        (x, y + 1, z),
        (x, y, z - 1),
        (x, y, z + 1),
    ];

    let mut has_water = false;
    let mut has_lava = false;

    for (fx, fy, fz) in faces {
        let b = get_block(fx, fy, fz);
        if is_water(b) {
            has_water = true;
        } else if is_lava(b) {
            has_lava = true;
        }
    }

    if has_water && has_lava && rng_coin_flip {
        Some(CRACKED_STONE_BRICKS)
    } else {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MossSpreadTarget {
    pub pos: (i32, i32, i32),
    pub new_block_id: &'static str,
}

pub fn try_spread_moss(
    get_block: impl Fn(i32, i32, i32) -> &'static str,
    sees_sky: impl Fn(i32, i32, i32) -> bool,
    is_solid_above_source: bool,
    pos: (i32, i32, i32),
    rng_coin_flip: impl Fn() -> bool,
) -> Vec<MossSpreadTarget> {
    let (x, y, z) = pos;

    if !is_solid_above_source || sees_sky(x, y + 1, z) {
        return Vec::new();
    }

    let horizontal_neighbors = [
        (x, y, z - 1),
        (x, y, z + 1),
        (x - 1, y, z),
        (x + 1, y, z),
    ];

    let mut results = Vec::new();

    for (nx, ny, nz) in horizontal_neighbors {
        let n_block = get_block(nx, ny, nz);
        let n_stripped = n_block.strip_prefix("minecraft:").unwrap_or(n_block);

        let target_block = match n_stripped {
            "cobblestone" => MOSSY_COBBLESTONE,
            "stone_bricks" => MOSSY_STONE_BRICKS,
            _ => continue,
        };

        let above_neighbor = get_block(nx, ny + 1, nz);
        if !is_air(above_neighbor) || sees_sky(nx, ny + 1, nz) {
            continue;
        }

        let neighbor_faces = [
            (nx, ny, nz - 1),
            (nx, ny, nz + 1),
            (nx - 1, ny, nz),
            (nx + 1, ny, nz),
        ];

        let has_water = neighbor_faces
            .iter()
            .any(|&(wx, wy, wz)| is_water(get_block(wx, wy, wz)));

        if has_water && rng_coin_flip() {
            results.push(MossSpreadTarget {
                pos: (nx, ny, nz),
                new_block_id: target_block,
            });
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crack_brick_with_water_and_lava() {
        let world = |x: i32, _y: i32, _z: i32| {
            if x == 1 {
                WATER
            } else if x == -1 {
                LAVA
            } else {
                AIR
            }
        };

        let res = try_crack_brick(world, (0, 10, 0), true);
        assert_eq!(res, Some(CRACKED_STONE_BRICKS));

        let res_fail = try_crack_brick(world, (0, 10, 0), false);
        assert_eq!(res_fail, None);

        let world_no_lava = |x: i32, _y: i32, _z: i32| {
            if x == 1 {
                WATER
            } else {
                AIR
            }
        };
        assert_eq!(try_crack_brick(world_no_lava, (0, 10, 0), true), None);
    }

    #[test]
    fn test_spread_moss_to_cobblestone_and_bricks() {
        let world = |x: i32, y: i32, z: i32| {
            if y == 11 {
                AIR
            } else if (x, y, z) == (0, 10, -1) {
                COBBLESTONE
            } else if (x, y, z) == (0, 10, 1) {
                STONE_BRICKS
            } else if (x, y, z) == (0, 10, -2) || (x, y, z) == (0, 10, 2) {
                WATER
            } else {
                AIR
            }
        };

        let sees_sky = |_x, _y, _z| false;

        let targets = try_spread_moss(world, sees_sky, true, (0, 10, 0), || true);
        assert_eq!(targets.len(), 2);

        assert!(targets
            .iter()
            .any(|t| t.pos == (0, 10, -1) && t.new_block_id == MOSSY_COBBLESTONE));
        assert!(targets
            .iter()
            .any(|t| t.pos == (0, 10, 1) && t.new_block_id == MOSSY_STONE_BRICKS));
    }

    #[test]
    fn test_spread_moss_fails_in_sunlight_or_uncovered() {
        let world = |x: i32, y: i32, z: i32| {
            if (x, y, z) == (0, 10, -1) {
                COBBLESTONE
            } else if (x, y, z) == (0, 10, -2) {
                WATER
            } else {
                AIR
            }
        };

        let targets1 = try_spread_moss(world, |_x, _y, _z| false, false, (0, 10, 0), || true);
        assert!(targets1.is_empty());

        let targets2 = try_spread_moss(world, |_x, _y, _z| true, true, (0, 10, 0), || true);
        assert!(targets2.is_empty());
    }
}
