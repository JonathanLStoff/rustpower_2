use crate::athame::is_ender_mob;
use crate::ItemStack;

pub const DISJUNCTION_ID: &str = "rustpower_2:disjunction";

pub const VORPAL_ID: &str = "rustpower_2:vorpal";

pub const DISJUNCTION_BONUS_PER_LEVEL: i32 = 6;

pub const VORPAL_CRITICAL_BONUS: i32 = 100;

pub const VORPAL_DECAPITATION_THRESHOLD: i32 = -20;

pub fn disjunction_bonus_damage(level: u32, victim_id: &str) -> i32 {
    if is_ender_mob(victim_id) {
        (level as i32) * DISJUNCTION_BONUS_PER_LEVEL
    } else {
        0
    }
}

pub fn vorpal_critical_damage(level: u32, roll_100: u32) -> i32 {
    if level == 0 {
        return 0;
    }
    let threshold = 2 * level * level;
    if roll_100 < threshold {
        VORPAL_CRITICAL_BONUS
    } else {
        0
    }
}

pub fn vorpal_decapitates(level: u32, final_health: i32) -> bool {
    level > 0 && final_health <= VORPAL_DECAPITATION_THRESHOLD
}

pub fn vorpal_head_drop(victim_type: &str, is_wither_skeleton: bool) -> Option<ItemStack> {
    let lower = victim_type
        .strip_prefix("minecraft:")
        .unwrap_or(victim_type)
        .to_ascii_lowercase();

    match lower.as_str() {
        "skeleton" => {
            if is_wither_skeleton {
                None
            } else {
                Some(ItemStack::new("minecraft:skeleton_skull", 1))
            }
        }
        "zombie" => Some(ItemStack::new("minecraft:zombie_head", 1)),
        "player" => Some(ItemStack::new("minecraft:player_head", 1)),
        "creeper" => Some(ItemStack::new("minecraft:creeper_head", 1)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_disjunction_bonus() {
        assert_eq!(disjunction_bonus_damage(1, "minecraft:enderman"), 6);
        assert_eq!(disjunction_bonus_damage(5, "minecraft:enderman"), 30);
        assert_eq!(disjunction_bonus_damage(3, "minecraft:ender_dragon"), 18);
        assert_eq!(disjunction_bonus_damage(5, "minecraft:zombie"), 0);
    }

    #[test]
    fn test_vorpal_critical_chances() {

        assert_eq!(vorpal_critical_damage(1, 0), 100);
        assert_eq!(vorpal_critical_damage(1, 1), 100);
        assert_eq!(vorpal_critical_damage(1, 2), 0);

        assert_eq!(vorpal_critical_damage(2, 7), 100);
        assert_eq!(vorpal_critical_damage(2, 8), 0);

        assert_eq!(vorpal_critical_damage(3, 17), 100);
        assert_eq!(vorpal_critical_damage(3, 18), 0);

        assert_eq!(vorpal_critical_damage(0, 0), 0);
    }

    #[test]
    fn test_vorpal_decapitation_thresholds() {

        assert!(vorpal_decapitates(1, -20));
        assert!(vorpal_decapitates(1, -25));
        assert!(!vorpal_decapitates(1, -19));
        assert!(!vorpal_decapitates(1, 0));
        assert!(!vorpal_decapitates(0, -50));
    }

    #[test]
    fn test_vorpal_head_drops() {
        let skel = vorpal_head_drop("minecraft:skeleton", false).expect("skeleton drop");
        assert_eq!(skel.item_id, "minecraft:skeleton_skull");

        assert!(vorpal_head_drop("minecraft:skeleton", true).is_none());

        let zombie = vorpal_head_drop("minecraft:zombie", false).expect("zombie drop");
        assert_eq!(zombie.item_id, "minecraft:zombie_head");

        let creeper = vorpal_head_drop("minecraft:creeper", false).expect("creeper drop");
        assert_eq!(creeper.item_id, "minecraft:creeper_head");

        let player = vorpal_head_drop("minecraft:player", false).expect("player drop");
        assert_eq!(player.item_id, "minecraft:player_head");

        assert!(vorpal_head_drop("minecraft:cow", false).is_none());
    }
}
