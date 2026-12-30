use rekkit_core::inventory::ItemStack;
use serde::{Deserialize, Serialize};

pub const ATHAME_ITEM_ID: &str = "rustpower_2:athame";

pub const ATHAME_DURABILITY: u32 = 100;

pub const ATHAME_BASE_DAMAGE: i32 = 1;

pub const ATHAME_ENDER_DAMAGE: i32 = 25;

pub const ATHAME_ENCHANTABILITY: u32 = 30;

pub const ATHAME_EFFICIENCY: f32 = 1.0;

pub const ATHAME_HARVEST_LEVEL: u32 = 0;

pub const ATHAME_TOOL_CLASS: &str = "sword";

pub const ATHAME_REPAIR_MATERIAL: &str = "rustpower_2:silver_ingot";

pub const DISJUNCTION_ENCHANTMENT_ID: &str = "rustpower_2:disjunction";

pub const DISJUNCTION_NAME: &str = "enchantment.damage.disjunction";

pub const DISJUNCTION_WEIGHT: u32 = 10;

pub const DISJUNCTION_MIN_LEVEL: u32 = 1;

pub const DISJUNCTION_MAX_LEVEL: u32 = 5;

pub const DISJUNCTION_PER_LEVEL_DAMAGE: i32 = 6;

pub const DISJUNCTION_ENCHANTABILITY_BASE: u32 = 5;

pub const DISJUNCTION_ENCHANTABILITY_PER_LEVEL: u32 = 8;

pub const DISJUNCTION_ENCHANTABILITY_SPAN: u32 = 20;

pub fn is_ender_mob(entity_kind: &str) -> bool {
    let lower = entity_kind.to_ascii_lowercase();
    lower.contains("enderman") || lower.contains("ender_dragon") || lower.contains("enderdragon")
}

pub fn athame_attack_damage(is_ender: bool, disjunction_level: u32) -> i32 {
    let base = if is_ender {
        ATHAME_ENDER_DAMAGE
    } else {
        ATHAME_BASE_DAMAGE
    };
    if is_ender {
        base + (disjunction_level as i32) * DISJUNCTION_PER_LEVEL_DAMAGE
    } else {
        base
    }
}

pub const fn disjunction_min_enchantability(level: u32) -> u32 {
    DISJUNCTION_ENCHANTABILITY_BASE + DISJUNCTION_ENCHANTABILITY_PER_LEVEL * level
}

pub const fn disjunction_max_enchantability(level: u32) -> u32 {
    disjunction_min_enchantability(level) + DISJUNCTION_ENCHANTABILITY_SPAN
}

pub fn can_enchant_disjunction(item_id: &str) -> bool {
    item_id == ATHAME_ITEM_ID
}

pub fn disjunction_can_apply_together(other_enchantment: &str) -> bool {
    let lower = other_enchantment.to_ascii_lowercase();
    if lower == DISJUNCTION_ENCHANTMENT_ID
        || lower == "disjunction"
        || lower.contains("disjunction")
    {
        return false;
    }

    if lower.contains("sharpness")
        || lower.contains("smite")
        || lower.contains("bane_of_arthropods")
        || lower.contains("damage")
    {
        return false;
    }
    true
}

pub fn athame_is_repairable_with(material_item_id: &str) -> bool {
    material_item_id == ATHAME_REPAIR_MATERIAL || material_item_id == "silver_ingot"
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Athame {
    pub damage: u16,
    pub disjunction_level: u32,
}

impl Default for Athame {
    fn default() -> Self {
        Self::new()
    }
}

impl Athame {

    pub const fn new() -> Self {
        Self {
            damage: 0,
            disjunction_level: 0,
        }
    }

    pub const fn with_disjunction(level: u32) -> Self {
        Self {
            damage: 0,
            disjunction_level: if level > DISJUNCTION_MAX_LEVEL {
                DISJUNCTION_MAX_LEVEL
            } else {
                level
            },
        }
    }

    pub const fn max_durability() -> u32 {
        ATHAME_DURABILITY
    }

    pub const fn enchantability() -> u32 {
        ATHAME_ENCHANTABILITY
    }

    pub const fn is_broken(&self) -> bool {
        self.damage as u32 >= ATHAME_DURABILITY
    }

    pub const fn remaining_uses(&self) -> u32 {
        ATHAME_DURABILITY.saturating_sub(self.damage as u32)
    }

    pub fn attack(&mut self, entity_kind: &str) -> (i32, bool) {
        if self.is_broken() {
            return (0, true);
        }
        let is_ender = is_ender_mob(entity_kind);
        let dmg = athame_attack_damage(is_ender, self.disjunction_level);
        self.damage = self.damage.saturating_add(1);
        (dmg, self.is_broken())
    }

    pub fn repair_with(&mut self, material_item_id: &str) -> bool {
        if !athame_is_repairable_with(material_item_id) {
            return false;
        }
        let repair_amount = (ATHAME_DURABILITY / 4) as u16;
        self.damage = self.damage.saturating_sub(repair_amount);
        true
    }

    pub fn to_item_stack(&self) -> ItemStack {
        let mut stack = ItemStack::new(ATHAME_ITEM_ID, 1).with_max_stack(1);
        stack.damage = self.damage;
        stack
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_athame_constants_and_properties() {
        assert_eq!(ATHAME_ITEM_ID, "rustpower_2:athame");
        assert_eq!(ATHAME_DURABILITY, 100);
        assert_eq!(ATHAME_BASE_DAMAGE, 1);
        assert_eq!(ATHAME_ENDER_DAMAGE, 25);
        assert_eq!(ATHAME_ENCHANTABILITY, 30);
        assert_eq!(ATHAME_EFFICIENCY, 1.0);
        assert_eq!(ATHAME_HARVEST_LEVEL, 0);
        assert_eq!(ATHAME_TOOL_CLASS, "sword");
        assert_eq!(ATHAME_REPAIR_MATERIAL, "rustpower_2:silver_ingot");
    }

    #[test]
    fn test_is_ender_mob_detection() {
        assert!(is_ender_mob("minecraft:enderman"));
        assert!(is_ender_mob("minecraft:ender_dragon"));
        assert!(is_ender_mob("enderman"));
        assert!(is_ender_mob("enderdragon"));
        assert!(is_ender_mob("Ender_Dragon"));
        assert!(is_ender_mob("ENDERMAN"));

        assert!(!is_ender_mob("minecraft:zombie"));
        assert!(!is_ender_mob("minecraft:skeleton"));
        assert!(!is_ender_mob("minecraft:creeper"));
        assert!(!is_ender_mob("minecraft:spider"));
        assert!(!is_ender_mob("minecraft:player"));
        assert!(!is_ender_mob("cow"));
    }

    #[test]
    fn test_athame_attack_damage_formulas() {

        assert_eq!(athame_attack_damage(false, 0), 1);
        assert_eq!(athame_attack_damage(false, 1), 1);
        assert_eq!(athame_attack_damage(false, 3), 1);
        assert_eq!(athame_attack_damage(false, 5), 1);

        assert_eq!(athame_attack_damage(true, 0), 25);
        assert_eq!(athame_attack_damage(true, 1), 31);
        assert_eq!(athame_attack_damage(true, 2), 37);
        assert_eq!(athame_attack_damage(true, 3), 43);
        assert_eq!(athame_attack_damage(true, 4), 49);
        assert_eq!(athame_attack_damage(true, 5), 55);
    }

    #[test]
    fn test_disjunction_enchantability_formula() {

        assert_eq!(disjunction_min_enchantability(1), 13);
        assert_eq!(disjunction_max_enchantability(1), 33);

        assert_eq!(disjunction_min_enchantability(2), 21);
        assert_eq!(disjunction_max_enchantability(2), 41);

        assert_eq!(disjunction_min_enchantability(3), 29);
        assert_eq!(disjunction_max_enchantability(3), 49);

        assert_eq!(disjunction_min_enchantability(4), 37);
        assert_eq!(disjunction_max_enchantability(4), 57);

        assert_eq!(disjunction_min_enchantability(5), 45);
        assert_eq!(disjunction_max_enchantability(5), 65);
    }

    #[test]
    fn test_disjunction_item_exclusivity() {
        assert!(can_enchant_disjunction("rustpower_2:athame"));
        assert!(!can_enchant_disjunction("minecraft:diamond_sword"));
        assert!(!can_enchant_disjunction("minecraft:iron_sword"));
        assert!(!can_enchant_disjunction("rustpower_2:ruby_sword"));
        assert!(!can_enchant_disjunction("rustpower_2:sickle"));
    }

    #[test]
    fn test_disjunction_compatibility() {

        assert!(!disjunction_can_apply_together("rustpower_2:disjunction"));
        assert!(!disjunction_can_apply_together("disjunction"));

        assert!(!disjunction_can_apply_together("minecraft:sharpness"));
        assert!(!disjunction_can_apply_together("minecraft:smite"));
        assert!(!disjunction_can_apply_together(
            "minecraft:bane_of_arthropods"
        ));

        assert!(disjunction_can_apply_together("minecraft:unbreaking"));
        assert!(disjunction_can_apply_together("minecraft:looting"));
        assert!(disjunction_can_apply_together("minecraft:fire_aspect"));
        assert!(disjunction_can_apply_together("minecraft:knockback"));
    }

    #[test]
    fn test_athame_struct_lifecycle_and_repair() {
        let mut athame = Athame::with_disjunction(3);
        assert_eq!(athame.remaining_uses(), 100);
        assert!(!athame.is_broken());

        let (dmg, broken) = athame.attack("minecraft:zombie");
        assert_eq!(dmg, 1);
        assert!(!broken);
        assert_eq!(athame.damage, 1);
        assert_eq!(athame.remaining_uses(), 99);

        let (dmg, broken) = athame.attack("minecraft:enderman");
        assert_eq!(dmg, 43);
        assert!(!broken);
        assert_eq!(athame.damage, 2);

        athame.damage = 99;
        let (_, broken) = athame.attack("minecraft:ender_dragon");
        assert!(broken);
        assert!(athame.is_broken());
        assert_eq!(athame.remaining_uses(), 0);

        let (dmg, broken) = athame.attack("minecraft:enderman");
        assert_eq!(dmg, 0);
        assert!(broken);

        assert!(!athame.repair_with("minecraft:iron_ingot"));
        assert!(athame.repair_with("rustpower_2:silver_ingot"));
        assert_eq!(athame.damage, 75);
        assert!(!athame.is_broken());
        assert_eq!(athame.remaining_uses(), 25);
    }
}
