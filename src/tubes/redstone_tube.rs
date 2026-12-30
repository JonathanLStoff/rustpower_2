use crate::machine::magtube::TubeItem;
use crate::machine::tube::TubeAnswer;
use crate::machine::tube_flow::{FlowContext, Tube};
use crate::wiring::network::{WireKind, WireNode, CHANNELS};
use crate::ItemStack;
use serde::{Deserialize, Serialize};
use std::ops::{Deref, DerefMut};

pub const REDSTONE_TUBE_EXTENDED_ID: u8 = 9;

pub const REDSTONE_TUBE_WIRING_CLASS: i32 = 1;

pub const CENTER_WIRE_SHIFT: u32 = 24;

pub const CENTER_WIRE_MASK: u32 = 0x3F << CENTER_WIRE_SHIFT;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RedstoneTube {

    pub tube: Tube,

    pub power_state: u8,

    pub con_mask: i32,
}

impl Deref for RedstoneTube {
    type Target = Tube;

    fn deref(&self) -> &Self::Target {
        &self.tube
    }
}

impl DerefMut for RedstoneTube {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.tube
    }
}

impl RedstoneTube {

    pub fn new() -> Self {
        Self {
            tube: Tube::default(),
            power_state: 0,
            con_mask: -1,
        }
    }

    pub fn new_painted(paint_color: u8) -> Self {
        Self {
            tube: Tube {
                paint_color,
                ..Default::default()
            },
            power_state: 0,
            con_mask: -1,
        }
    }

    pub fn extended_id(&self) -> u8 {
        REDSTONE_TUBE_EXTENDED_ID
    }

    pub fn can_route_items(&self) -> bool {
        true
    }

    pub fn tube_weight(&self, _side: u8, _state: u8) -> i32 {
        0
    }

    pub fn connectable_sides(&self) -> u8 {
        self.tube.connectable_sides()
    }

    pub fn con_class(&self) -> i32 {
        self.tube.con_class()
    }

    pub fn tube_item_can_enter(&self, state: u8, ti: &TubeItem) -> bool {
        self.tube.tube_item_can_enter(state, ti)
    }

    pub fn tube_item_can_enter_side(&self, _side: u8, state: u8, ti: &TubeItem) -> bool {
        self.tube.tube_item_can_enter(state, ti)
    }

    pub fn tube_answer(&self, ti: &TubeItem, state: u8) -> TubeAnswer {
        TubeAnswer {
            can_enter_state: self.tube_item_can_enter(state, ti),
            can_enter_idle: self.tube_item_can_enter(0, ti),
            can_route: self.can_route_items(),
            weight: self.tube_weight(0, state),
        }
    }

    pub fn tube_item_enter(&mut self, side: u8, state: u8, ti: TubeItem) -> bool {
        self.tube.tube_item_enter(side, state, ti)
    }

    pub fn add_tube_item(&mut self, ti: TubeItem) {
        self.tube.add_tube_item(ti);
    }

    pub fn try_paint(&mut self, part: i32, side: u8, color: u8) -> bool {
        self.tube.try_paint(part, side, color)
    }

    pub fn update<C: FlowContext>(&mut self, cons: u8, ctx: &mut C) -> bool {
        self.tube.update(cons, ctx)
    }

    pub fn take_all_for_drop(&mut self) -> Vec<ItemStack> {
        self.tube.take_all_for_drop()
    }

    pub fn get_connectable_mask(&self) -> u32 {
        let mut tr = 63u32;
        for (i, c) in self.tube.covers.iter().enumerate() {
            if matches!(c, Some(id) if id >> 8 < 3) {
                tr &= !(1 << i);
            }
        }
        tr << CENTER_WIRE_SHIFT
    }

    pub fn get_connection_mask(&self) -> u32 {
        if self.con_mask >= 0 {
            self.con_mask as u32
        } else {
            self.get_connectable_mask()
        }
    }

    pub fn set_connection_mask(&mut self, mask: i32) {
        self.con_mask = mask;
    }

    pub fn invalidate_connection_mask(&mut self) {
        self.con_mask = -1;
    }

    pub fn get_ext_connection_mask(&self) -> u32 {
        0
    }

    pub fn get_corner_power_mode(&self) -> i32 {
        0
    }

    pub fn get_connect_class(&self, _side: u8) -> i32 {
        REDSTONE_TUBE_WIRING_CLASS
    }

    pub fn get_current_strength(&self, cons: u32, ch: usize) -> i32 {
        if ch == 0 && (cons & self.get_connectable_mask()) != 0 {
            self.power_state as i32
        } else {
            -1
        }
    }

    pub fn scan_powering_strength(&self, is_powered: bool, ch: usize) -> i32 {
        if ch != 0 {
            0
        } else if is_powered {
            255
        } else {
            0
        }
    }

    pub fn update_current_strength(&mut self, strength: i32) {
        self.power_state = strength.clamp(0, 255) as u8;
    }

    pub fn get_powering_mask(&self, ch: usize) -> u32 {
        if ch == 0 && self.power_state != 0 {
            self.get_connectable_mask()
        } else {
            0
        }
    }

    pub fn is_block_weak_powering_to(
        &self,
        side: u8,
        is_searching: bool,
        is_redstone_component: bool,
    ) -> bool {
        if is_searching {
            return false;
        }
        let opp_side = side ^ 1;
        let con_bit = 1u32 << (CENTER_WIRE_SHIFT + opp_side as u32);
        if (self.get_connection_mask() & con_bit) == 0 {
            return false;
        }
        if is_redstone_component {
            self.power_state > 15
        } else {
            self.power_state > 0
        }
    }

    pub fn vanilla_power(&self, side: u8, is_redstone_component: bool) -> i32 {
        if self.is_block_weak_powering_to(side, false, is_redstone_component) {
            ((self.power_state as i32 + 16) / 17).clamp(1, 15)
        } else {
            0
        }
    }

    pub fn as_wire_node(&self) -> WireNode {
        let mask = self.get_connectable_mask();
        let mut state = [0i32; CHANNELS];
        state[0] = self.power_state as i32;
        let mut node = WireNode::placed(WireKind::Red, mask);
        node.connection_mask = self.get_connection_mask();
        node.state = state;
        node
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machine::tube::{find_route_full, OutRules, Pos};
    use std::collections::HashMap;

    fn dummy_item(count: u32, color: u8) -> TubeItem {
        let mut ti = TubeItem::new(
            0,
            ItemStack {
                item_id: "minecraft:redstone".into(),
                count,
                damage: 0,
                max_stack_size: 64,
                extra: None,
            },
        );
        ti.color = color;
        ti
    }

    #[test]
    fn test_redstone_tube_constants_and_id() {
        let rt = RedstoneTube::new();
        assert_eq!(rt.extended_id(), 9);
        assert_eq!(rt.tube_weight(0, 0), 0);
        assert!(rt.can_route_items());
        assert_eq!(rt.get_connect_class(0), 1);
        assert_eq!(rt.get_ext_connection_mask(), 0);
        assert_eq!(rt.get_corner_power_mode(), 0);
    }

    #[test]
    fn test_connectable_mask_and_covers() {
        let mut rt = RedstoneTube::new();

        assert_eq!(rt.get_connectable_mask(), 63 << 24);

        rt.tube.covers[0] = Some(0);
        assert_eq!(rt.get_connectable_mask(), 62 << 24);

        rt.tube.covers[1] = Some(0x0300);
        assert_eq!(rt.get_connectable_mask(), 62 << 24);
    }

    #[test]
    fn test_power_strength_and_channels() {
        let mut rt = RedstoneTube::new();
        rt.update_current_strength(170);
        assert_eq!(rt.power_state, 170);

        let cons = rt.get_connectable_mask();

        assert_eq!(rt.get_current_strength(cons, 0), 170);

        assert_eq!(rt.get_current_strength(cons, 1), -1);
        assert_eq!(rt.get_current_strength(cons, 16), -1);

        assert_eq!(rt.get_current_strength(0, 0), -1);

        assert_eq!(rt.get_powering_mask(0), cons);
        assert_eq!(rt.get_powering_mask(1), 0);

        rt.update_current_strength(0);
        assert_eq!(rt.get_powering_mask(0), 0);
    }

    #[test]
    fn test_is_block_weak_powering_to() {
        let mut rt = RedstoneTube::new();
        rt.update_current_strength(100);

        assert!(!rt.is_block_weak_powering_to(0, true, false));

        assert!(rt.is_block_weak_powering_to(0, false, false));
        assert!(rt.vanilla_power(0, false) > 0);

        assert!(rt.is_block_weak_powering_to(0, false, true));

        rt.update_current_strength(15);

        assert!(rt.is_block_weak_powering_to(0, false, false));

        assert!(!rt.is_block_weak_powering_to(0, false, true));

        rt.update_current_strength(0);
        assert!(!rt.is_block_weak_powering_to(0, false, false));
        assert_eq!(rt.vanilla_power(0, false), 0);
    }

    #[test]
    fn test_paint_coloring_rules() {
        let mut rt = RedstoneTube::new();
        assert_eq!(rt.paint_color, 0);

        let uncolored = dummy_item(1, 0);
        let yellow = dummy_item(1, 12);

        assert!(rt.tube_item_can_enter(0, &uncolored));
        assert!(rt.tube_item_can_enter(0, &yellow));
        assert!(rt.tube_item_can_enter_side(2, 0, &yellow));

        assert!(rt.try_paint(29, 0, 12));
        assert_eq!(rt.paint_color, 12);
        assert_eq!(rt.con_class(), 12);

        let red = dummy_item(1, 14);
        assert!(rt.tube_item_can_enter(0, &uncolored));
        assert!(rt.tube_item_can_enter(0, &yellow));
        assert!(!rt.tube_item_can_enter(0, &red));

        let ans = rt.tube_answer(&yellow, 0);
        assert!(ans.can_enter_state);
        assert!(ans.can_route);
        assert_eq!(ans.weight, 0);
    }

    #[test]
    fn test_wire_node_conversion() {
        let mut rt = RedstoneTube::new();
        rt.update_current_strength(255);
        let node = rt.as_wire_node();
        assert_eq!(node.kind, WireKind::Red);
        assert_eq!(node.state[0], 255);
        assert_eq!(node.connect_class(), 1);
        assert_eq!(node.connectable_mask, 63 << 24);
    }

    #[test]
    fn test_redstone_tube_flow_simulation() {
        let mut rt = RedstoneTube::new();
        let item = dummy_item(4, 0);
        assert!(rt.tube_item_enter(0, 0, item));
        assert_eq!(rt.contents.len(), 1);

        struct MockContext;
        impl FlowContext for MockContext {
            fn find_route(&mut self, _ti: &TubeItem, _sides: u8, _mode: u8, _last_dir: u8) -> i32 {
                1
            }
            fn pass_to_tube(&mut self, _ti: &mut TubeItem) -> bool {
                true
            }
            fn add_to_inventory(&mut self, _ti: &mut TubeItem) -> bool {
                false
            }
            fn eject(&mut self, _item: ItemStack) {}
        }

        let mut ctx = MockContext;

        for _ in 0..16 {
            rt.update(0b000011, &mut ctx);
        }

        let mut rt2 = RedstoneTube::new();
        rt2.add_tube_item(dummy_item(10, 0));
        let drops = rt2.take_all_for_drop();
        assert_eq!(drops.len(), 1);
        assert_eq!(drops[0].count, 10);
    }

    struct MockNet {
        tubes: HashMap<Pos, RedstoneTube>,
        chest: Pos,
        test_item: TubeItem,
    }

    impl OutRules for MockNet {
        fn inventory_accepts(&self, pos: Pos, _s: i32) -> bool {
            pos == self.chest
        }
        fn tube_at(&self, pos: Pos, _s: i32) -> Option<TubeAnswer> {
            self.tubes
                .get(&pos)
                .map(|t| t.tube_answer(&self.test_item, crate::machine::tube_flow::MODE_NORMAL))
        }
        fn connections(&self, pos: Pos) -> u8 {
            let mut cons = 0;
            for s in 0..6 {
                let p = crate::machine::tube::step(pos, s);
                if self.tubes.contains_key(&p) || p == self.chest {
                    cons |= 1 << s;
                }
            }
            cons
        }
    }

    #[test]
    fn test_redstone_tube_dijkstra_routing() {
        let mut tubes = HashMap::new();
        tubes.insert((1, 0, 0), RedstoneTube::new());
        tubes.insert((2, 0, 0), RedstoneTube::new());
        let net = MockNet {
            tubes,
            chest: (3, 0, 0),
            test_item: dummy_item(1, 0),
        };
        let (dir, route) = find_route_full(&net, (0, 0, 0), 1 << 5, 5).unwrap();
        assert_eq!(dir, 5);
        assert_eq!(route.pos, (3, 0, 0));
        assert_eq!(route.weight, 4);
    }
}
