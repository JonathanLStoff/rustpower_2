use super::base::{orient_textures, MachineFlags, MachineKind, TileMachine};
use crate::ItemStack;
use rekkit_core::grid::BlockPos;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const BLOCK_MACHINE_HARDNESS: f32 = 2.0;

pub const BLOCK_MACHINE_RESISTANCE: f32 = 10.0;

pub const BLOCK_MACHINE_TOOL: &str = "minecraft:mineable/pickaxe";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MachineBlockDef {
    pub kind: MachineKind,
    pub metadata: u8,
    pub block_id: &'static str,
    pub unlocalized_name: &'static str,
    pub tile_entity_id: &'static str,
    pub has_gui: bool,
    pub slot_count: usize,
    pub hardness: f32,
    pub explosion_resistance: f32,
}

impl MachineBlockDef {
    pub const fn of(kind: MachineKind) -> Self {
        let meta = kind.to_meta();
        let tile_entity_id = match kind {
            MachineKind::Deployer => "RPDeploy",
            MachineKind::BlockBreaker => "RPBreaker",
            MachineKind::Transposer => "RPTranspose",
            MachineKind::Filter => "RPFilter",
            MachineKind::ItemDetector => "RPItemDet",
            MachineKind::SortingMachine => "RPSorter",
            MachineKind::BatteryBox => "RPBatBox",
            MachineKind::FrameMotor => "RPMotor",
            MachineKind::Retriever => "RPRetrieve",
            MachineKind::WindTurbine => "RPWind",
            MachineKind::Regulator => "RPRegulate",
            MachineKind::Thermopile => "RPThermo",
            MachineKind::Igniter => "RPIgnite",
            MachineKind::Assembler => "RPAssemble",
            MachineKind::Ejector => "RPEject",
            MachineKind::Relay => "RPRelay",
        };

        Self {
            kind,
            metadata: meta,
            block_id: kind.block_id(),
            unlocalized_name: kind.item_name(),
            tile_entity_id,
            has_gui: kind.has_gui(),
            slot_count: kind.default_slot_count(),
            hardness: BLOCK_MACHINE_HARDNESS,
            explosion_resistance: BLOCK_MACHINE_RESISTANCE,
        }
    }
}

pub struct BlockMachineRegistry;

impl BlockMachineRegistry {

    pub fn get_by_metadata(metadata: u8) -> Option<MachineBlockDef> {
        MachineKind::from_meta(metadata).map(MachineBlockDef::of)
    }

    pub fn get_by_block_id(block_id: &str) -> Option<MachineBlockDef> {
        MachineKind::from_block_id(block_id).map(MachineBlockDef::of)
    }

    pub fn get_block_dropped(metadata: u8, _fortune: u32) -> Option<ItemStack> {
        let kind = MachineKind::from_meta(metadata)?;
        Some(ItemStack::new(kind.block_id(), 1))
    }

    pub fn is_fire_source(
        metadata: u8,
        rotation: Direction,
        active: bool,
        face: Direction,
    ) -> bool {
        if metadata != 12 {
            return false;
        }

        rotation == Direction::Down && active && face == Direction::Up
    }
}

pub fn get_block_texture_from_side_and_metadata(
    side: Direction,
    metadata: u8,
    rotation: Direction,
    flags: MachineFlags,
) -> Option<u32> {
    let kind = MachineKind::from_meta(metadata)?;
    let unrotated =
        kind.unrotated_texture_indices(flags.active, flags.powered, flags.delay, flags.charged);
    let oriented = orient_textures(rotation, unrotated);
    let side_idx = match side {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    };
    Some(oriented[side_idx])
}

pub struct ItemRenderMachine;

impl ItemRenderMachine {

    pub fn battery_box_texture_index(charge_level: u32) -> u32 {
        let clamped = charge_level.min(6000);
        129 + (clamped * 8 / 6000)
    }

    pub fn inventory_texture_indices(
        metadata: u8,
        battery_charge: Option<u32>,
    ) -> Option<[u32; 6]> {
        match metadata {
            0 => Some([48, 53, 56, 56, 55, 55]),
            1 => Some([58, 57, 61, 61, 61, 61]),
            2 => Some([58, 57, 59, 59, 59, 59]),
            4 => Some([102, 103, 98, 98, 96, 96]),
            5 => Some([113, 112, 117, 117, 117, 117]),
            6 => {
                let tx = Self::battery_box_texture_index(battery_charge.unwrap_or(0));
                Some([84, 128, tx, tx, tx, tx])
            }
            8 => Some([124, 125, 120, 120, 120, 120]),
            10 => Some([102, 103, 106, 106, 104, 104]),
            12 => Some([48, 164, 167, 167, 166, 166]),
            13 => Some([172, 168, 171, 171, 170, 170]),
            14 => Some([58, 89, 91, 91, 90, 90]),
            15 => Some([58, 89, 93, 93, 90, 90]),
            _ => {
                let kind = MachineKind::from_meta(metadata)?;
                Some(kind.unrotated_texture_indices(false, false, false, false))
            }
        }
    }
}

pub const FAKE_PLAYER_DUMMY_ITEM: &str = "minecraft:stick";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EntityPlayerFake {
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub held_item: Option<ItemStack>,
    pub inventory: Vec<Option<ItemStack>>,
}

impl Default for EntityPlayerFake {
    fn default() -> Self {
        Self::new()
    }
}

impl EntityPlayerFake {

    pub fn new() -> Self {
        let mut inv: Vec<Option<ItemStack>> = vec![None; 36];
        for item in inv.iter_mut().skip(9).take(27) {
            *item = Some(ItemStack::new(FAKE_PLAYER_DUMMY_ITEM, 1));
        }
        Self {
            pos: [0.0, 0.0, 0.0],
            yaw: 0.0,
            pitch: 0.0,
            held_item: None,
            inventory: inv,
        }
    }

    pub fn can_harvest_block(hardness: f32) -> bool {
        hardness >= 0.0
    }

    pub fn init_for_machine(&mut self, block_pos: BlockPos, rotation: Direction) {
        let mut x = block_pos.0 as f64 + 0.5;
        let mut y = block_pos.1 as f64 - 1.1;
        let mut z = block_pos.2 as f64 + 0.5;
        let pitch: f32;
        let yaw: f32;

        match rotation {
            Direction::Down => {
                pitch = -90.0;
                yaw = 0.0;
                y += 0.51;
            }
            Direction::Up => {
                pitch = 90.0;
                yaw = 0.0;
                y -= 0.51;
            }
            Direction::North => {
                pitch = 0.0;
                yaw = 0.0;
                z += 0.51;
            }
            Direction::South => {
                pitch = 0.0;
                yaw = 180.0;
                z -= 0.51;
            }
            Direction::West => {
                pitch = 0.0;
                yaw = 270.0;
                x += 0.51;
            }
            Direction::East => {
                pitch = 0.0;
                yaw = 90.0;
                x -= 0.51;
            }
        }

        self.pos = [x, y, z];
        self.yaw = yaw;
        self.pitch = pitch;
    }

    pub fn simulate_break_block(
        &self,
        hardness: f32,
        drops: impl IntoIterator<Item = ItemStack>,
    ) -> Option<Vec<ItemStack>> {
        if !Self::can_harvest_block(hardness) {
            return None;
        }
        Some(drops.into_iter().collect())
    }

    pub fn simulate_use_held_item<F>(&mut self, mut use_action: F) -> bool
    where
        F: FnMut(&mut ItemStack) -> bool,
    {
        if let Some(stack) = self.held_item.as_mut() {
            if stack.count == 0 {
                return false;
            }
            if use_action(stack) {
                if stack.count == 0 {
                    self.held_item = None;
                }
                return true;
            }
        }
        false
    }
}

pub fn on_block_placed_by(
    player_pos: [f64; 3],
    player_yaw: f32,
    player_eye_offset: f64,
    block_pos: [i32; 3],
) -> Direction {
    TileMachine::calculate_facing(player_pos, player_yaw, player_eye_offset, block_pos)
}

pub fn machine_front_direction(rotation: Direction) -> Direction {
    rotation.opposite()
}

pub fn machine_rear_direction(rotation: Direction) -> Direction {
    rotation
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_16_machine_definitions() {
        for meta in 0..16u8 {
            let def = BlockMachineRegistry::get_by_metadata(meta).expect("metadata must exist");
            assert_eq!(def.metadata, meta);
            assert_eq!(def.hardness, BLOCK_MACHINE_HARDNESS);
            assert_eq!(def.explosion_resistance, BLOCK_MACHINE_RESISTANCE);
            assert_eq!(
                BlockMachineRegistry::get_by_block_id(def.block_id),
                Some(def.clone())
            );

            let drop = BlockMachineRegistry::get_block_dropped(meta, 0).unwrap();
            assert_eq!(drop.item_id, def.block_id);
            assert_eq!(drop.count, 1);
        }
    }

    #[test]
    fn test_targeted_five_machines() {

        let dep = BlockMachineRegistry::get_by_metadata(0).unwrap();
        assert_eq!(dep.block_id, "rustpower_2:deployer");
        assert_eq!(dep.slot_count, 9);
        assert!(dep.has_gui);

        let bb = BlockMachineRegistry::get_by_metadata(1).unwrap();
        assert_eq!(bb.block_id, "rustpower_2:block_breaker");
        assert_eq!(bb.slot_count, 0);
        assert!(!bb.has_gui);

        let tr = BlockMachineRegistry::get_by_metadata(2).unwrap();
        assert_eq!(tr.block_id, "rustpower_2:transposer");
        assert_eq!(tr.slot_count, 0);
        assert!(!tr.has_gui);

        let ig = BlockMachineRegistry::get_by_metadata(12).unwrap();
        assert_eq!(ig.block_id, "rustpower_2:igniter");
        assert_eq!(ig.slot_count, 0);
        assert!(!ig.has_gui);

        let rel = BlockMachineRegistry::get_by_metadata(15).unwrap();
        assert_eq!(rel.block_id, "rustpower_2:relay");
        assert_eq!(rel.slot_count, 9);
        assert!(rel.has_gui);
    }

    #[test]
    fn test_facing_orientations_and_front_rear() {
        for dir in [
            Direction::Down,
            Direction::Up,
            Direction::North,
            Direction::South,
            Direction::West,
            Direction::East,
        ] {
            assert_eq!(machine_rear_direction(dir), dir);
            assert_eq!(machine_front_direction(dir), dir.opposite());
        }

        let block_pos = [0, 64, 0];
        let p_above = [0.5, 68.0, 0.5];
        assert_eq!(
            on_block_placed_by(p_above, 0.0, 1.62, block_pos),
            Direction::Down
        );

        let p_below = [0.5, 62.0, 0.5];
        assert_eq!(
            on_block_placed_by(p_below, 0.0, 1.62, block_pos),
            Direction::Up
        );

        let p_level = [0.5, 64.5, 0.5];
        assert_eq!(
            on_block_placed_by(p_level, 0.0, 1.62, block_pos),
            Direction::South
        );
        assert_eq!(
            on_block_placed_by(p_level, 90.0, 1.62, block_pos),
            Direction::West
        );
        assert_eq!(
            on_block_placed_by(p_level, 180.0, 1.62, block_pos),
            Direction::North
        );
        assert_eq!(
            on_block_placed_by(p_level, 270.0, 1.62, block_pos),
            Direction::East
        );
    }

    #[test]
    fn test_fire_source_igniter_only() {

        for meta in 0..16u8 {
            if meta != 12 {
                assert!(!BlockMachineRegistry::is_fire_source(
                    meta,
                    Direction::Down,
                    true,
                    Direction::Up
                ));
            }
        }

        assert!(BlockMachineRegistry::is_fire_source(
            12,
            Direction::Down,
            true,
            Direction::Up
        ));
        assert!(!BlockMachineRegistry::is_fire_source(
            12,
            Direction::Down,
            false,
            Direction::Up
        ));
        assert!(!BlockMachineRegistry::is_fire_source(
            12,
            Direction::North,
            true,
            Direction::Up
        ));
        assert!(!BlockMachineRegistry::is_fire_source(
            12,
            Direction::Down,
            true,
            Direction::North
        ));
    }

    #[test]
    fn test_texture_dispatch_deployer_and_breaker() {
        let flags = MachineFlags::NONE;

        let tex_bottom =
            get_block_texture_from_side_and_metadata(Direction::Down, 0, Direction::Down, flags);
        assert_eq!(tex_bottom, Some(48));

        let tex_top =
            get_block_texture_from_side_and_metadata(Direction::Up, 0, Direction::Down, flags);
        assert_eq!(tex_top, Some(53));

        let mut active_flags = MachineFlags::NONE;
        active_flags.active = true;
        let tex_top_active = get_block_texture_from_side_and_metadata(
            Direction::Up,
            0,
            Direction::Down,
            active_flags,
        );
        assert_eq!(tex_top_active, Some(54));
    }

    #[test]
    fn test_item_render_machine_and_battery_box() {

        assert_eq!(ItemRenderMachine::battery_box_texture_index(0), 129);
        assert_eq!(ItemRenderMachine::battery_box_texture_index(3000), 133);
        assert_eq!(ItemRenderMachine::battery_box_texture_index(6000), 137);

        assert_eq!(
            ItemRenderMachine::inventory_texture_indices(0, None),
            Some([48, 53, 56, 56, 55, 55])
        );
        assert_eq!(
            ItemRenderMachine::inventory_texture_indices(1, None),
            Some([58, 57, 61, 61, 61, 61])
        );
        assert_eq!(
            ItemRenderMachine::inventory_texture_indices(2, None),
            Some([58, 57, 59, 59, 59, 59])
        );
        assert_eq!(
            ItemRenderMachine::inventory_texture_indices(12, None),
            Some([48, 164, 167, 167, 166, 166])
        );
        assert_eq!(
            ItemRenderMachine::inventory_texture_indices(15, None),
            Some([58, 89, 93, 93, 90, 90])
        );
    }

    #[test]
    fn test_fake_player_simulation_helper() {
        let mut fake = EntityPlayerFake::new();

        for item in fake.inventory.iter().take(9) {
            assert!(item.is_none());
        }
        for item in fake.inventory.iter().skip(9).take(27) {
            assert_eq!(
                item.as_ref().map(|s| s.item_id.as_str()),
                Some(FAKE_PLAYER_DUMMY_ITEM)
            );
        }

        assert!(!EntityPlayerFake::can_harvest_block(-1.0));
        assert!(EntityPlayerFake::can_harvest_block(0.0));
        assert!(EntityPlayerFake::can_harvest_block(2.0));
        assert!(fake
            .simulate_break_block(-1.0, vec![ItemStack::new("minecraft:bedrock", 1)])
            .is_none());

        let stone_drops =
            fake.simulate_break_block(1.5, vec![ItemStack::new("minecraft:cobblestone", 1)]);
        assert_eq!(stone_drops.unwrap()[0].item_id, "minecraft:cobblestone");

        fake.init_for_machine(BlockPos(10, 64, 10), Direction::North);
        assert_eq!(fake.pitch, 0.0);
        assert_eq!(fake.yaw, 0.0);
        assert_eq!(fake.pos, [10.5, 62.9, 11.01]);

        fake.init_for_machine(BlockPos(10, 64, 10), Direction::Down);
        assert_eq!(fake.pitch, -90.0);
        assert_eq!(fake.yaw, 0.0);

        fake.held_item = Some(ItemStack::new("minecraft:wheat_seeds", 3));
        let used = fake.simulate_use_held_item(|item| {
            item.count -= 1;
            true
        });
        assert!(used);
        assert_eq!(fake.held_item.as_ref().unwrap().count, 2);
    }
}
