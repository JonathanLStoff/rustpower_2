use crate::core::foundation::{Packet211TileDesc, PacketError};
use crate::core::machine_lib::{collect_one_stack, FilterMap, ItemCatalog, SlotRange, Slots};
use crate::machine::base::{
    FrameSupport, MachineFlags, Rotatable, TubeConnectable, SUBID_TILE_MACHINE,
};
use crate::machine::breaker::{BufferedItem, TubeBuffer, TUBE_STATE_BOUNCE};
use crate::machine::logistics_gui::{
    retriever_layout, BTN_COLOR_NEXT, BTN_COLOR_PREV, BTN_MODE_NEXT, BTN_MODE_PREV,
};
use crate::{DyeColor, ItemStack};
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const RETRIEVER_BLOCK_ID: &str = "rustpower_2:retriever";

pub const RETRIEVER_TE_NAME: &str = "RPRetrieve";

pub const RETRIEVER_METADATA: u8 = 8;

pub const RETRIEVER_EXTENDED_ID: u8 = 8;

pub const RETRIEVER_SLOTS: usize = 9;

pub const RETRIEVER_MIN_VOLTAGE: f64 = 60.0;

pub const RETRIEVER_POWER_PER_ITEM: u32 = 25;

pub const RETRIEVER_ACTIVE_DELAY: u32 = 5;

pub const GUI_SIZE: [u32; 2] = [176, 166];

pub const GUI_TITLE: &str = "Retriever";

pub const TUBE_STATE_RETRIEVE: i32 = 3;

pub fn color_to_tag(c: u8) -> Option<DyeColor> {
    if c > 0 && c <= 16 {
        Some(DyeColor::from_u8(c - 1))
    } else {
        None
    }
}

pub fn slot_positions() -> Vec<[f32; 2]> {
    retriever_layout().slots
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TileRetriever {
    pub rotation: Direction,
    pub flags: MachineFlags,
    pub contents: [Option<ItemStack>; RETRIEVER_SLOTS],
    pub color: u8,
    pub mode: u8,
    pub select: u8,
    pub buffer: TubeBuffer,
    pub voltage: f64,
    pub power_drawn: f64,
    pub scheduled_tick: Option<u32>,
}

impl Default for TileRetriever {
    fn default() -> Self {
        Self::new(Direction::North)
    }
}

impl TileRetriever {

    pub fn new(rotation: Direction) -> Self {
        Self {
            rotation,
            flags: MachineFlags::NONE,
            contents: [const { None }; RETRIEVER_SLOTS],
            color: 0,
            mode: 0,
            select: 0,
            buffer: TubeBuffer::default(),
            voltage: 100.0,
            power_drawn: 0.0,
            scheduled_tick: None,
        }
    }

    pub fn input_side(&self) -> Direction {
        self.rotation.opposite()
    }

    pub fn output_side(&self) -> Direction {
        self.rotation
    }

    pub fn can_connect_tube(&self, side: Direction) -> bool {
        side == self.rotation || side == self.input_side()
    }

    pub fn draw_power(&mut self, amount: u32) -> bool {
        if self.voltage < RETRIEVER_MIN_VOLTAGE {
            return false;
        }
        self.power_drawn += amount as f64;
        true
    }

    pub fn step_select(&mut self) {
        for _ in 0..RETRIEVER_SLOTS {
            self.select = (self.select + 1) % (RETRIEVER_SLOTS as u8);
            if self.contents[self.select as usize].is_some() {
                return;
            }
        }
        self.select = 0;
    }

    pub fn get_match(&self, ist: &ItemStack, cat: &dyn ItemCatalog) -> i32 {
        let fmap = FilterMap::new(&self.contents, cat);
        fmap.first_match(ist)
    }

    pub fn tube_item_enter(
        &mut self,
        side: Direction,
        state: i32,
        item: ItemStack,
        tag: Option<DyeColor>,
        cat: &dyn ItemCatalog,
    ) -> bool {

        if side == self.rotation && state == TUBE_STATE_BOUNCE {
            self.buffer.add_bounce(BufferedItem { item, color: tag });
            return true;
        }

        if side != self.input_side() || state != TUBE_STATE_RETRIEVE || !self.buffer.is_empty() {
            return false;
        }

        let m = self.get_match(&item, cat);
        let fmap = FilterMap::new(&self.contents, cat);
        if fmap.size() > 0 && m < 0 {
            return false;
        }

        let color = color_to_tag(self.color);
        self.buffer.add_new_color(item, color);
        true
    }

    pub fn retrieve(
        &mut self,
        inv: &mut Slots,
        range: SlotRange,
        cat: &dyn ItemCatalog,
    ) -> Option<ItemStack> {
        let kept = std::mem::take(&mut self.buffer);
        self.handle_extract(inv, range, cat);
        let got = std::mem::replace(&mut self.buffer, kept);
        got.last().map(|b| b.item.clone())
    }

    pub fn handle_extract(
        &mut self,
        inv: &mut Slots,
        range: SlotRange,
        cat: &dyn ItemCatalog,
    ) -> bool {
        if self.voltage < RETRIEVER_MIN_VOLTAGE {
            return false;
        }

        let fmap = FilterMap::new(&self.contents, cat);

        if fmap.size() == 0 {
            let coll = collect_one_stack(inv, range, None, cat);
            let Some(item) = coll else { return false };
            let count = item.count;
            let color = color_to_tag(self.color);
            self.buffer.add_new_color(item, color);
            self.draw_power(RETRIEVER_POWER_PER_ITEM * count);
            return true;
        }

        if self.mode == 0 {

            let idx = self.select as usize;
            let target = self.contents[idx].as_ref();
            let coll = collect_one_stack(inv, range, target, cat);
            let Some(item) = coll else { return false };

            let count = item.count;
            let color = color_to_tag(self.color);
            self.buffer.add_new_color(item, color);
            self.draw_power(RETRIEVER_POWER_PER_ITEM * count);
            self.step_select();
            true
        } else {

            let sm = fmap.match_any_stack(inv, range);
            if sm < 0 {
                return false;
            }

            let target = self.contents[sm as usize].as_ref();
            let coll = collect_one_stack(inv, range, target, cat);
            let Some(item) = coll else { return false };

            let count = item.count;
            let color = color_to_tag(self.color);
            self.buffer.add_new_color(item, color);
            self.draw_power(RETRIEVER_POWER_PER_ITEM * count);
            true
        }
    }

    pub fn on_pulse(&mut self, powered: bool) {
        if powered && !self.flags.powered {
            self.flags.powered = true;
            self.flags.active = true;
            self.scheduled_tick = Some(RETRIEVER_ACTIVE_DELAY);
        } else if !powered {
            self.flags.powered = false;
        }
    }

    pub fn handle_gui_event(&mut self, event_id: i32) {
        match event_id {
            BTN_MODE_NEXT => self.mode = (self.mode + 1).rem_euclid(2),
            BTN_MODE_PREV => self.mode = (self.mode + 1).rem_euclid(2),
            BTN_COLOR_NEXT => self.color = (self.color + 1).rem_euclid(17),
            BTN_COLOR_PREV => self.color = (self.color + 16).rem_euclid(17),
            _ => {}
        }
    }

    pub fn to_nbt(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        map.insert("rotation".into(), (self.rotation as u8).to_string());
        map.insert("color".into(), self.color.to_string());
        map.insert("mode".into(), self.mode.to_string());
        map.insert("select".into(), self.select.to_string());
        map.insert("voltage".into(), self.voltage.to_string());

        for (i, item) in self.contents.iter().enumerate() {
            if let Some(it) = item {
                if let Ok(json) = serde_json::to_string(it) {
                    map.insert(format!("slot_{i}"), json);
                }
            }
        }

        map
    }

    pub fn from_nbt(map: &HashMap<String, String>) -> Self {
        let mut r = Self::new(Direction::North);
        if let Some(rot) = map.get("rotation").and_then(|v| v.parse::<u8>().ok()) {
            r.rotation = match rot {
                0 => Direction::Down,
                1 => Direction::Up,
                2 => Direction::North,
                3 => Direction::South,
                4 => Direction::West,
                _ => Direction::East,
            };
        }
        if let Some(c) = map.get("color").and_then(|v| v.parse::<u8>().ok()) {
            r.color = c;
        }
        if let Some(m) = map.get("mode").and_then(|v| v.parse::<u8>().ok()) {
            r.mode = m;
        }
        if let Some(s) = map.get("select").and_then(|v| v.parse::<u8>().ok()) {
            r.select = s;
        }
        if let Some(v) = map.get("voltage").and_then(|v| v.parse::<f64>().ok()) {
            r.voltage = v;
        }

        for (i, slot) in r.contents.iter_mut().enumerate().take(RETRIEVER_SLOTS) {
            if let Some(json) = map.get(&format!("slot_{i}")) {
                if let Ok(item) = serde_json::from_str::<ItemStack>(json) {
                    *slot = Some(item);
                }
            }
        }

        r
    }

    pub fn write_to_packet(&self) -> [u8; 2] {
        [self.rotation as u8, self.flags.to_bits()]
    }

    pub fn read_from_packet(&mut self, data: &[u8]) -> Result<(), PacketError> {
        if data.len() < 2 {
            return Err(PacketError::BadVlc);
        }
        self.rotation = match data[0] {
            0 => Direction::Down,
            1 => Direction::Up,
            2 => Direction::North,
            3 => Direction::South,
            4 => Direction::West,
            5 => Direction::East,
            _ => Direction::Down,
        };
        self.flags = MachineFlags::from_bits(data[1]);
        Ok(())
    }

    pub fn write_tile_packet(&self, x: i32, y: i32, z: i32) -> Packet211TileDesc {
        let payload = self.write_to_packet();
        Packet211TileDesc {
            sub_id: SUBID_TILE_MACHINE,
            x,
            y,
            z,
            body: payload.to_vec(),
        }
    }

    pub fn handle_tile_packet(&mut self, pkt: &Packet211TileDesc) -> Result<(), PacketError> {
        if pkt.sub_id != SUBID_TILE_MACHINE {
            return Err(PacketError::BadVlc);
        }
        self.read_from_packet(&pkt.body)
    }

    pub fn write_nbt(&self, nbt: &mut HashMap<String, String>) {
        nbt.extend(self.to_nbt());
    }

    pub fn read_nbt(&mut self, nbt: &HashMap<String, String>) {
        *self = Self::from_nbt(nbt);
    }
}

impl Rotatable for TileRetriever {
    fn part_max_rotation(&self, _part: u32, secondary: bool) -> u32 {
        if secondary {
            0
        } else {
            5
        }
    }

    fn part_rotation(&self, _part: u32, secondary: bool) -> u32 {
        if secondary {
            0
        } else {
            self.rotation as u32
        }
    }

    fn set_part_rotation(&mut self, _part: u32, secondary: bool, rot: u32) {
        if !secondary {
            self.rotation = match rot {
                0 => Direction::Down,
                1 => Direction::Up,
                2 => Direction::North,
                3 => Direction::South,
                4 => Direction::West,
                5 => Direction::East,
                _ => Direction::Down,
            };
        }
    }
}

impl FrameSupport for TileRetriever {
    fn frame_packet(&self) -> Vec<u8> {
        let pkt = self.write_to_packet();
        vec![SUBID_TILE_MACHINE, pkt[0], pkt[1]]
    }

    fn handle_frame_packet(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 3 || data[0] != SUBID_TILE_MACHINE {
            return Err("invalid TileRetriever frame packet header".into());
        }
        self.read_from_packet(&data[1..3])
            .map_err(|e| format!("packet decode error: {e:?}"))
    }
}

impl TubeConnectable for TileRetriever {
    fn can_connect_tube(&self, side: Direction) -> bool {
        self.can_connect_tube(side)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::machine_lib::PlainCatalog;

    #[test]
    fn test_retriever_initialization_and_gui() {
        let ret = TileRetriever::new(Direction::East);
        assert_eq!(ret.rotation, Direction::East);
        assert_eq!(ret.input_side(), Direction::West);
        assert_eq!(ret.output_side(), Direction::East);
        assert!(ret.can_connect_tube(Direction::East));
        assert!(ret.can_connect_tube(Direction::West));
        assert!(!ret.can_connect_tube(Direction::North));

        let slots = slot_positions();
        assert_eq!(slots.len(), 9);
        assert_eq!(slots[0], [62.0, 17.0]);
        assert_eq!(slots[8], [98.0, 53.0]);
    }

    #[test]
    fn test_retriever_pull_and_power() {
        let mut ret = TileRetriever::new(Direction::North);
        ret.color = 4;
        ret.contents[0] = Some(ItemStack::new("minecraft:iron_ingot", 2));
        let cat = PlainCatalog;

        let mut inv = vec![Some(ItemStack::new("minecraft:iron_ingot", 10))];
        let range = SlotRange::all(1);

        assert!(ret.handle_extract(&mut inv, range, &cat));
        assert_eq!(inv[0].as_ref().unwrap().count, 8);
        assert_eq!(ret.power_drawn, (25 * 2) as f64);
        assert_eq!(ret.buffer.size(), 1);
    }

    #[test]
    fn what_it_asked_for_arrives_at_its_front() {
        let mut t = TileRetriever::new(Direction::East);
        t.voltage = 100.0;
        t.contents[0] = Some(ItemStack::new("minecraft:iron_ingot", 1));
        let mut inv = [Some(ItemStack::new("minecraft:iron_ingot", 5))];
        let range = SlotRange::all(1);
        let got = t
            .retrieve(&mut inv, range, &PlainCatalog)
            .expect("it is there");
        assert!(t.buffer.is_empty() && t.power_drawn > 0.0);
        let paid = t.power_drawn;
        let front = t.input_side();
        let mut enter = |state| t.tube_item_enter(front, state, got.clone(), None, &PlainCatalog);
        assert!(!enter(1), "only what it asked for");
        assert!(enter(TUBE_STATE_RETRIEVE));
        assert!(!enter(TUBE_STATE_RETRIEVE), "one at a time");
        assert_eq!(t.power_drawn, paid);
    }

    #[test]
    fn test_retriever_voltage_gating() {
        let mut ret = TileRetriever::new(Direction::North);
        ret.voltage = 59.0;
        let cat = PlainCatalog;

        let mut inv = vec![Some(ItemStack::new("minecraft:iron_ingot", 10))];
        let range = SlotRange::all(1);

        assert!(!ret.handle_extract(&mut inv, range, &cat));
        assert_eq!(inv[0].as_ref().unwrap().count, 10);
    }

    #[test]
    fn test_retriever_chunk_persistence() {
        let mut original = TileRetriever::new(Direction::South);
        original.color = 11;
        original.mode = 1;
        original.select = 4;
        original.voltage = 95.0;
        original.contents[2] = Some(ItemStack::new("minecraft:diamond", 3));

        let nbt = original.to_nbt();
        let restored = TileRetriever::from_nbt(&nbt);

        assert_eq!(restored.rotation, Direction::South);
        assert_eq!(restored.color, 11);
        assert_eq!(restored.mode, 1);
        assert_eq!(restored.select, 4);
        assert_eq!(restored.voltage, 95.0);
        assert_eq!(
            restored.contents[2],
            Some(ItemStack::new("minecraft:diamond", 3))
        );
    }

    #[test]
    fn test_retriever_packet_and_frame_support() {
        let mut ret = TileRetriever::new(Direction::East);
        ret.flags.active = true;
        ret.flags.charged = true;

        let pkt = ret.write_tile_packet(5, 60, -10);
        assert_eq!(pkt.sub_id, SUBID_TILE_MACHINE);
        assert_eq!(pkt.x, 5);
        assert_eq!(pkt.y, 60);
        assert_eq!(pkt.z, -10);

        let mut restored = TileRetriever::new(Direction::Down);
        restored.handle_tile_packet(&pkt).unwrap();
        assert_eq!(restored.rotation, Direction::East);
        assert!(restored.flags.active);
        assert!(restored.flags.charged);

        let frame_pkt = ret.frame_packet();
        let mut frame_restored = TileRetriever::new(Direction::Down);
        frame_restored.handle_frame_packet(&frame_pkt).unwrap();
        assert_eq!(frame_restored.rotation, Direction::East);
        assert!(frame_restored.flags.active);
    }
}
