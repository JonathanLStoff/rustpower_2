use crate::TubePayload;
use rekkit_core::grid::BlockPos;
use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const SUBID_TILE_MACHINE: u8 = 7;
pub const SUBID_TILE_MACHINE_PANEL: u8 = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MachineKind {
    Deployer = 0,
    BlockBreaker = 1,
    Transposer = 2,
    Filter = 3,
    ItemDetector = 4,
    SortingMachine = 5,
    BatteryBox = 6,
    FrameMotor = 7,
    Retriever = 8,
    WindTurbine = 9,
    Regulator = 10,
    Thermopile = 11,
    Igniter = 12,
    Assembler = 13,
    Ejector = 14,
    Relay = 15,
}

impl MachineKind {
    pub const ALL: [Self; 16] = [
        Self::Deployer,
        Self::BlockBreaker,
        Self::Transposer,
        Self::Filter,
        Self::ItemDetector,
        Self::SortingMachine,
        Self::BatteryBox,
        Self::FrameMotor,
        Self::Retriever,
        Self::WindTurbine,
        Self::Regulator,
        Self::Thermopile,
        Self::Igniter,
        Self::Assembler,
        Self::Ejector,
        Self::Relay,
    ];

    pub const fn from_meta(meta: u8) -> Option<Self> {
        match meta & 0x0F {
            0 => Some(Self::Deployer),
            1 => Some(Self::BlockBreaker),
            2 => Some(Self::Transposer),
            3 => Some(Self::Filter),
            4 => Some(Self::ItemDetector),
            5 => Some(Self::SortingMachine),
            6 => Some(Self::BatteryBox),
            7 => Some(Self::FrameMotor),
            8 => Some(Self::Retriever),
            9 => Some(Self::WindTurbine),
            10 => Some(Self::Regulator),
            11 => Some(Self::Thermopile),
            12 => Some(Self::Igniter),
            13 => Some(Self::Assembler),
            14 => Some(Self::Ejector),
            15 => Some(Self::Relay),
            _ => None,
        }
    }

    pub const fn to_meta(self) -> u8 {
        self as u8
    }

    pub const fn block_id(self) -> &'static str {
        match self {
            Self::Deployer => "rustpower_2:deployer",
            Self::BlockBreaker => "rustpower_2:block_breaker",
            Self::Transposer => "rustpower_2:transposer",
            Self::Filter => "rustpower_2:filter",
            Self::ItemDetector => "rustpower_2:item_detector",
            Self::SortingMachine => "rustpower_2:sorting_machine",
            Self::BatteryBox => "rustpower_2:battery_box",
            Self::FrameMotor => "rustpower_2:frame_motor",
            Self::Retriever => "rustpower_2:retriever",
            Self::WindTurbine => "rustpower_2:wind_turbine",
            Self::Regulator => "rustpower_2:regulator",
            Self::Thermopile => "rustpower_2:thermopile",
            Self::Igniter => "rustpower_2:igniter",
            Self::Assembler => "rustpower_2:assembler",
            Self::Ejector => "rustpower_2:ejector",
            Self::Relay => "rustpower_2:relay",
        }
    }

    pub fn from_block_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.block_id() == id)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Deployer => "Deployer",
            Self::BlockBreaker => "Block Breaker",
            Self::Transposer => "Transposer",
            Self::Filter => "Filter",
            Self::ItemDetector => "Item Detector",
            Self::SortingMachine => "Sorting Machine",
            Self::BatteryBox => "Battery Box",
            Self::FrameMotor => "Frame Motor",
            Self::Retriever => "Retriever",
            Self::WindTurbine => "Wind Turbine",
            Self::Regulator => "Regulator",
            Self::Thermopile => "Thermopile",
            Self::Igniter => "Igniter",
            Self::Assembler => "Assembler",
            Self::Ejector => "Ejector",
            Self::Relay => "Relay",
        }
    }

    pub const fn item_name(self) -> &'static str {
        match self {
            Self::Deployer => "rpdeploy",
            Self::BlockBreaker => "rpbreaker",
            Self::Transposer => "rptranspose",
            Self::Filter => "rpfilter",
            Self::ItemDetector => "rpitemdet",
            Self::SortingMachine => "rpsorter",
            Self::BatteryBox => "rpbatbox",
            Self::FrameMotor => "rpmotor",
            Self::Retriever => "rpretriever",
            Self::WindTurbine => "rpkgen",
            Self::Regulator => "rpregulate",
            Self::Thermopile => "rpthermo",
            Self::Igniter => "rpignite",
            Self::Assembler => "rpassemble",
            Self::Ejector => "rpeject",
            Self::Relay => "rprelay",
        }
    }

    pub const fn has_gui(self) -> bool {
        matches!(
            self,
            Self::Deployer
                | Self::Filter
                | Self::ItemDetector
                | Self::SortingMachine
                | Self::BatteryBox
                | Self::Retriever
                | Self::Regulator
                | Self::Assembler
                | Self::Ejector
                | Self::Relay
        )
    }

    pub const fn default_slot_count(self) -> usize {
        match self {
            Self::Deployer => 9,
            Self::Filter => 9,
            Self::ItemDetector => 9,
            Self::SortingMachine => 40,
            Self::BatteryBox => 2,
            Self::Retriever => 9,
            Self::Regulator => 27,
            Self::Assembler => 34,
            Self::Ejector => 9,
            Self::Relay => 9,
            _ => 0,
        }
    }

    pub const fn unrotated_texture_indices(
        self,
        active: bool,
        powered: bool,
        delay: bool,
        charged: bool,
    ) -> [u32; 6] {
        let act = if active { 1 } else { 0 };
        match self {
            Self::Deployer => [48, 53 + act, 56, 56, 55, 55],
            Self::ItemDetector => {
                let t1 = 96 + act;
                let t2 = t1 + 2 + if powered { 2 } else { 0 };
                [102, 103, t1, t1, t2, t2]
            }
            Self::SortingMachine => {
                let act_idx = if charged {
                    if active {
                        2
                    } else {
                        1
                    }
                } else {
                    0
                };
                let t1 = 116 + if charged { 1 } else { 0 } + if active { 2 } else { 0 };
                [113 + act_idx, 112, t1, t1, t1, t1]
            }
            Self::Retriever => {
                let tex = 120 + if charged { 1 } else { 0 } + if delay || active { 2 } else { 0 };
                [124, 125, tex, tex, tex, tex]
            }
            Self::Regulator => {
                let t1 = 104 + act;
                let t2 = t1 + 2 + if powered { 2 } else { 0 };
                [102, 103, t1, t1, t2, t2]
            }
            Self::Igniter => [48, 164 + act, 167, 167, 166, 166],
            Self::Assembler => [172 + act, 168 + act, 171, 171, 170, 170],
            Self::Ejector => [58, 89, 91 + act, 91 + act, 90, 90],
            Self::Relay => [58, 89, 93 + act, 93 + act, 90, 90],
            Self::Filter => {
                let tex = 59 + act + 2;
                [58, 57, tex, tex, tex, tex]
            }
            _ => {
                let tex = 59 + act;
                [58, 57, tex, tex, tex, tex]
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Machine2Kind {
    Sortron = 0,
    Manager = 1,
}

impl Machine2Kind {
    pub const ALL: [Self; 2] = [Self::Sortron, Self::Manager];

    pub const fn from_meta(meta: u8) -> Option<Self> {
        match meta & 0x01 {
            0 => Some(Self::Sortron),
            1 => Some(Self::Manager),
            _ => None,
        }
    }

    pub const fn to_meta(self) -> u8 {
        self as u8
    }

    pub const fn block_id(self) -> &'static str {
        match self {
            Self::Sortron => "rustpower_2:sortron",
            Self::Manager => "rustpower_2:manager",
        }
    }

    pub fn from_block_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.block_id() == id)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Sortron => "Sortron",
            Self::Manager => "Manager",
        }
    }

    pub const fn item_name(self) -> &'static str {
        match self {
            Self::Sortron => "rpsortron",
            Self::Manager => "rpmanager",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum MachinePanelKind {
    SolarPanel = 0,
    Pump = 1,
    Accelerator = 2,
    Grate = 3,
    Transformer = 4,
}

impl MachinePanelKind {
    pub const ALL: [Self; 5] = [
        Self::SolarPanel,
        Self::Pump,
        Self::Accelerator,
        Self::Grate,
        Self::Transformer,
    ];

    pub const fn from_meta(meta: u8) -> Option<Self> {
        match meta {
            0 => Some(Self::SolarPanel),
            1 => Some(Self::Pump),
            2 => Some(Self::Accelerator),
            3 => Some(Self::Grate),
            4 => Some(Self::Transformer),
            _ => None,
        }
    }

    pub const fn to_meta(self) -> u8 {
        self as u8
    }

    pub const fn block_id(self) -> &'static str {
        match self {
            Self::SolarPanel => "rustpower_2:solar_panel",
            Self::Pump => "rustpower_2:pump",
            Self::Accelerator => "rustpower_2:accelerator",
            Self::Grate => "rustpower_2:grate",
            Self::Transformer => "rustpower_2:transformer",
        }
    }

    pub fn from_block_id(id: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|k| k.block_id() == id)
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::SolarPanel => "Solar Panel",
            Self::Pump => "Pump",
            Self::Accelerator => "Accelerator",
            Self::Grate => "Grate",
            Self::Transformer => "Transformer",
        }
    }

    pub const fn item_name(self) -> &'static str {
        match self {
            Self::SolarPanel => "rpsolar",
            Self::Pump => "rppump",
            Self::Accelerator => "rpaccel",
            Self::Grate => "rpgrate",
            Self::Transformer => "rptransformer",
        }
    }

    pub const fn requires_solid_base(self) -> bool {
        matches!(self, Self::SolarPanel)
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct MachineFlags {
    pub active: bool,
    pub powered: bool,
    pub delay: bool,
    pub charged: bool,
}

impl MachineFlags {
    pub const NONE: Self = Self {
        active: false,
        powered: false,
        delay: false,
        charged: false,
    };

    pub const fn from_bits(bits: u8) -> Self {
        Self {
            active: (bits & 1) != 0,
            powered: (bits & 2) != 0,
            delay: (bits & 4) != 0,
            charged: (bits & 8) != 0,
        }
    }

    pub const fn to_bits(self) -> u8 {
        (if self.active { 1 } else { 0 })
            | (if self.powered { 2 } else { 0 })
            | (if self.delay { 4 } else { 0 })
            | (if self.charged { 8 } else { 0 })
    }
}

pub trait Rotatable {

    fn part_max_rotation(&self, part: u32, secondary: bool) -> u32;

    fn part_rotation(&self, part: u32, secondary: bool) -> u32;

    fn set_part_rotation(&mut self, part: u32, secondary: bool, rot: u32);

    fn rotate_with_screwdriver(&mut self, part: u32, secondary: bool) -> bool {
        let max_rot = self.part_max_rotation(part, secondary);
        if max_rot == 0 {
            return false;
        }
        let cur = self.part_rotation(part, secondary);
        let next = if cur + 1 > max_rot { 0 } else { cur + 1 };
        self.set_part_rotation(part, secondary, next);
        true
    }
}

pub trait FrameSupport {

    fn frame_packet(&self) -> Vec<u8>;

    fn handle_frame_packet(&mut self, data: &[u8]) -> Result<(), String>;

    fn on_frame_refresh(&mut self) {}
    fn on_frame_pickup(&mut self) {}
    fn on_frame_drop(&mut self) {}
}

pub trait RedstoneConnectable {
    fn is_powering_to(&self, _side: Direction) -> bool {
        false
    }
    fn can_connect_redstone(&self, _side: Direction) -> bool {
        true
    }
}

pub trait TubeConnectable {
    fn can_connect_tube(&self, _side: Direction) -> bool {
        false
    }
    fn handle_tube_item(&mut self, _payload: TubePayload) -> bool {
        false
    }
}

pub fn orient_textures(rotation: Direction, base_tex: [u32; 6]) -> [u32; 6] {
    let mut tex = base_tex;
    match rotation {
        Direction::Down => {

        }
        Direction::Up => {

            tex.swap(0, 1);
            tex.swap(4, 5);
        }
        Direction::North => {

            tex.swap(0, 2);
            tex.swap(1, 3);
            tex.swap(0, 4);
            tex.swap(1, 5);
        }
        Direction::South => {

            tex.swap(0, 3);
            tex.swap(1, 2);
            tex.swap(0, 4);
            tex.swap(1, 5);
        }
        Direction::West => {

            tex.swap(0, 4);
            tex.swap(1, 5);
            tex.swap(2, 3);
        }
        Direction::East => {

            tex.swap(0, 5);
            tex.swap(1, 4);
            tex.swap(0, 1);
        }
    }
    tex
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileMachine {
    pub rotation: Direction,
    pub flags: MachineFlags,
    pub metadata: u8,
}

impl TileMachine {
    pub fn new(metadata: u8) -> Self {
        Self {
            rotation: Direction::Down,
            flags: MachineFlags::NONE,
            metadata,
        }
    }

    pub fn with_rotation(mut self, rotation: Direction) -> Self {
        self.rotation = rotation;
        self
    }

    pub fn calculate_facing(
        player_pos: [f64; 3],
        player_yaw: f32,
        player_eye_offset: f64,
        block_pos: [i32; 3],
    ) -> Direction {
        let yawrx = ((player_yaw * 4.0 / 360.0 + 0.5).floor() as i32) & 3;
        let dx = (player_pos[0] - block_pos[0] as f64).abs();
        let dz = (player_pos[2] - block_pos[2] as f64).abs();
        if dx < 2.0 && dz < 2.0 {
            let p = player_pos[1] + 1.82 - player_eye_offset - block_pos[1] as f64;
            if p > 2.0 {
                return Direction::Down;
            }
            if p < 0.0 {
                return Direction::Up;
            }
        }
        match yawrx {
            0 => Direction::South,
            1 => Direction::West,
            2 => Direction::North,
            _ => Direction::East,
        }
    }

    pub fn on_block_placed(
        &mut self,
        player_pos: [f64; 3],
        player_yaw: f32,
        player_eye_offset: f64,
        block_pos: [i32; 3],
    ) {
        self.rotation =
            Self::calculate_facing(player_pos, player_yaw, player_eye_offset, block_pos);
    }

    pub fn write_to_packet(&self) -> [u8; 2] {
        [self.rotation as u8, self.flags.to_bits()]
    }

    pub fn read_from_packet(&mut self, pkt: [u8; 2]) {
        self.rotation = match pkt[0] {
            0 => Direction::Down,
            1 => Direction::Up,
            2 => Direction::North,
            3 => Direction::South,
            4 => Direction::West,
            5 => Direction::East,
            _ => Direction::Down,
        };
        self.flags = MachineFlags::from_bits(pkt[1]);
    }

    pub fn write_nbt(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("rot".into(), (self.rotation as u8).to_string());
        nbt.insert("ps".into(), self.flags.to_bits().to_string());
    }

    pub fn read_nbt(&mut self, nbt: &HashMap<String, String>) {
        if let Some(r) = nbt.get("rot").and_then(|v| v.parse::<u8>().ok()) {
            self.rotation = match r {
                0 => Direction::Down,
                1 => Direction::Up,
                2 => Direction::North,
                3 => Direction::South,
                4 => Direction::West,
                5 => Direction::East,
                _ => Direction::Down,
            };
        }
        if let Some(ps) = nbt.get("ps").and_then(|v| v.parse::<u8>().ok()) {
            self.flags = MachineFlags::from_bits(ps);
        }
    }

    pub fn orient_textures(&self, base_tex: [u32; 6]) -> [u32; 6] {
        orient_textures(self.rotation, base_tex)
    }
}

impl Rotatable for TileMachine {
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

impl FrameSupport for TileMachine {
    fn frame_packet(&self) -> Vec<u8> {
        let pkt = self.write_to_packet();
        vec![SUBID_TILE_MACHINE, pkt[0], pkt[1]]
    }

    fn handle_frame_packet(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 3 || data[0] != SUBID_TILE_MACHINE {
            return Err("invalid TileMachine frame packet header".into());
        }
        self.read_from_packet([data[1], data[2]]);
        Ok(())
    }
}

impl RedstoneConnectable for TileMachine {}
impl TubeConnectable for TileMachine {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileMachinePanel {
    pub rotation: u8,
    pub flags: MachineFlags,
    pub metadata: u8,
    pub light_value: u8,
}

impl TileMachinePanel {
    pub fn new(metadata: u8) -> Self {
        Self {
            rotation: 0,
            flags: MachineFlags::NONE,
            metadata,
            light_value: 0,
        }
    }

    pub fn with_rotation(mut self, rotation: u8) -> Self {
        self.rotation = rotation & 3;
        self
    }

    pub fn calculate_panel_facing(player_yaw: f32) -> u8 {
        ((player_yaw * 4.0 / 360.0 + 0.5).floor() as i32 & 3) as u8
    }

    pub fn on_block_placed(&mut self, player_yaw: f32) {
        self.rotation = Self::calculate_panel_facing(player_yaw);
    }

    pub fn write_to_packet(&self) -> [u8; 2] {
        [self.rotation & 3, self.flags.to_bits()]
    }

    pub fn read_from_packet(&mut self, pkt: [u8; 2]) {
        self.rotation = pkt[0] & 3;
        self.flags = MachineFlags::from_bits(pkt[1]);
    }

    pub fn write_nbt(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("rot".into(), self.rotation.to_string());
        nbt.insert("ps".into(), self.flags.to_bits().to_string());
    }

    pub fn read_nbt(&mut self, nbt: &HashMap<String, String>) {
        if let Some(r) = nbt.get("rot").and_then(|v| v.parse::<u8>().ok()) {
            self.rotation = r & 3;
        }
        if let Some(ps) = nbt.get("ps").and_then(|v| v.parse::<u8>().ok()) {
            self.flags = MachineFlags::from_bits(ps);
        }
    }

    pub fn light_value(&self) -> u8 {
        self.light_value
    }
}

impl Rotatable for TileMachinePanel {
    fn part_max_rotation(&self, _part: u32, secondary: bool) -> u32 {
        if secondary {
            0
        } else {
            3
        }
    }

    fn part_rotation(&self, _part: u32, secondary: bool) -> u32 {
        if secondary {
            0
        } else {
            (self.rotation & 3) as u32
        }
    }

    fn set_part_rotation(&mut self, _part: u32, secondary: bool, rot: u32) {
        if !secondary {
            self.rotation = (rot & 3) as u8;
        }
    }
}

impl FrameSupport for TileMachinePanel {
    fn frame_packet(&self) -> Vec<u8> {
        let pkt = self.write_to_packet();
        vec![SUBID_TILE_MACHINE_PANEL, pkt[0], pkt[1]]
    }

    fn handle_frame_packet(&mut self, data: &[u8]) -> Result<(), String> {
        if data.len() < 3 || data[0] != SUBID_TILE_MACHINE_PANEL {
            return Err("invalid TileMachinePanel frame packet header".into());
        }
        self.read_from_packet([data[1], data[2]]);
        Ok(())
    }
}

impl RedstoneConnectable for TileMachinePanel {}
impl TubeConnectable for TileMachinePanel {}

pub fn init_machine_nbt(
    block: &str,
    player_pos: [f64; 3],
    player_yaw: f32,
    player_eye_offset: f64,
    block_pos: [i32; 3],
    nbt: &mut HashMap<String, String>,
) -> bool {
    if MachinePanelKind::from_block_id(block).is_some() {
        let mut t = TileMachinePanel::new(0);
        t.on_block_placed(player_yaw);
        t.write_nbt(nbt);
        true
    } else if MachineKind::from_block_id(block).is_some()
        || Machine2Kind::from_block_id(block).is_some()
    {
        let mut t = TileMachine::new(0);
        t.on_block_placed(player_pos, player_yaw, player_eye_offset, block_pos);
        t.write_nbt(nbt);
        true
    } else {
        false
    }
}

pub fn screwdriver_rotate_nbt(block: &str, nbt: &mut HashMap<String, String>) -> Option<bool> {
    if MachinePanelKind::from_block_id(block).is_some() {
        let mut t = TileMachinePanel::new(0);
        t.read_nbt(nbt);
        let r = t.rotate_with_screwdriver(0, false);
        t.write_nbt(nbt);
        Some(r)
    } else if MachineKind::from_block_id(block).is_some()
        || Machine2Kind::from_block_id(block).is_some()
    {
        let mut t = TileMachine::new(0);
        t.read_nbt(nbt);
        let r = t.rotate_with_screwdriver(0, false);
        t.write_nbt(nbt);
        Some(r)
    } else {
        None
    }
}

pub fn can_place_machine(pos: BlockPos, _kind: MachineKind) -> bool {
    pos.1 >= 0 && pos.1 < 256
}

pub fn can_place_machine_panel(
    pos: BlockPos,
    kind: MachinePanelKind,
    is_solid_below: bool,
) -> bool {
    if pos.1 < 0 || pos.1 >= 256 {
        return false;
    }
    if kind.requires_solid_base() && !is_solid_below {
        return false;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine_flags_bit_packing() {
        for bits in 0..=15u8 {
            let flags = MachineFlags::from_bits(bits);
            assert_eq!(flags.to_bits(), bits);
            assert_eq!(flags.active, (bits & 1) != 0);
            assert_eq!(flags.powered, (bits & 2) != 0);
            assert_eq!(flags.delay, (bits & 4) != 0);
            assert_eq!(flags.charged, (bits & 8) != 0);
        }
    }

    #[test]
    fn test_machine_rotation_calculation_six_directions() {
        let block_pos = [10, 64, 10];

        let player_above = [10.5, 68.0, 10.5];
        let eye_offset = 1.62;
        let facing = TileMachine::calculate_facing(player_above, 0.0, eye_offset, block_pos);
        assert_eq!(facing, Direction::Down);

        let player_below = [10.5, 63.0, 10.5];
        let facing = TileMachine::calculate_facing(player_below, 0.0, eye_offset, block_pos);
        assert_eq!(facing, Direction::Up);

        let player_level = [10.5, 65.0, 10.5];
        assert_eq!(
            TileMachine::calculate_facing(player_level, 0.0, eye_offset, block_pos),
            Direction::South
        );

        assert_eq!(
            TileMachine::calculate_facing(player_level, 90.0, eye_offset, block_pos),
            Direction::West
        );

        assert_eq!(
            TileMachine::calculate_facing(player_level, 180.0, eye_offset, block_pos),
            Direction::North
        );

        assert_eq!(
            TileMachine::calculate_facing(player_level, 270.0, eye_offset, block_pos),
            Direction::East
        );

        let player_far = [20.0, 75.0, 10.5];
        assert_eq!(
            TileMachine::calculate_facing(player_far, 0.0, eye_offset, block_pos),
            Direction::South
        );
        assert_eq!(
            TileMachine::calculate_facing(player_far, 180.0, eye_offset, block_pos),
            Direction::North
        );
    }

    #[test]
    fn test_panel_rotation_calculation() {
        assert_eq!(TileMachinePanel::calculate_panel_facing(0.0), 0);
        assert_eq!(TileMachinePanel::calculate_panel_facing(90.0), 1);
        assert_eq!(TileMachinePanel::calculate_panel_facing(180.0), 2);
        assert_eq!(TileMachinePanel::calculate_panel_facing(270.0), 3);
        assert_eq!(TileMachinePanel::calculate_panel_facing(360.0), 0);
    }

    #[test]
    fn test_screwdriver_rotation_cycling() {
        let mut machine = TileMachine::new(0);
        assert_eq!(machine.rotation, Direction::Down);

        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::Up);
        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::North);
        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::South);
        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::West);
        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::East);
        assert!(machine.rotate_with_screwdriver(0, false));
        assert_eq!(machine.rotation, Direction::Down);

        assert!(!machine.rotate_with_screwdriver(0, true));
        assert_eq!(machine.rotation, Direction::Down);

        let mut panel = TileMachinePanel::new(0);
        assert_eq!(panel.rotation, 0);
        assert!(panel.rotate_with_screwdriver(0, false));
        assert_eq!(panel.rotation, 1);
        assert!(panel.rotate_with_screwdriver(0, false));
        assert_eq!(panel.rotation, 2);
        assert!(panel.rotate_with_screwdriver(0, false));
        assert_eq!(panel.rotation, 3);
        assert!(panel.rotate_with_screwdriver(0, false));
        assert_eq!(panel.rotation, 0);

        assert!(!panel.rotate_with_screwdriver(0, true));
    }

    #[test]
    fn test_packet_and_nbt_serialization_round_trip() {
        let mut machine = TileMachine::new(3).with_rotation(Direction::East);
        machine.flags.active = true;
        machine.flags.charged = true;

        let pkt = machine.write_to_packet();
        let mut restored = TileMachine::new(3);
        restored.read_from_packet(pkt);
        assert_eq!(restored.rotation, Direction::East);
        assert!(restored.flags.active);
        assert!(!restored.flags.powered);
        assert!(!restored.flags.delay);
        assert!(restored.flags.charged);

        let mut nbt = HashMap::new();
        machine.write_nbt(&mut nbt);
        let mut nbt_restored = TileMachine::new(3);
        nbt_restored.read_nbt(&nbt);
        assert_eq!(nbt_restored.rotation, Direction::East);
        assert_eq!(nbt_restored.flags, machine.flags);

        let frame_pkt = machine.frame_packet();
        assert_eq!(frame_pkt[0], SUBID_TILE_MACHINE);
        let mut frame_restored = TileMachine::new(3);
        frame_restored.handle_frame_packet(&frame_pkt).unwrap();
        assert_eq!(frame_restored.rotation, Direction::East);
        assert_eq!(frame_restored.flags, machine.flags);

        let mut panel = TileMachinePanel::new(0).with_rotation(2);
        panel.flags.powered = true;
        panel.flags.delay = true;

        let panel_pkt = panel.write_to_packet();
        let mut panel_restored = TileMachinePanel::new(0);
        panel_restored.read_from_packet(panel_pkt);
        assert_eq!(panel_restored.rotation, 2);
        assert_eq!(panel_restored.flags, panel.flags);

        let mut panel_nbt = HashMap::new();
        panel.write_nbt(&mut panel_nbt);
        let mut panel_nbt_restored = TileMachinePanel::new(0);
        panel_nbt_restored.read_nbt(&panel_nbt);
        assert_eq!(panel_nbt_restored.rotation, 2);
        assert_eq!(panel_nbt_restored.flags, panel.flags);

        let panel_frame_pkt = panel.frame_packet();
        assert_eq!(panel_frame_pkt[0], SUBID_TILE_MACHINE_PANEL);
        let mut panel_frame_restored = TileMachinePanel::new(0);
        panel_frame_restored
            .handle_frame_packet(&panel_frame_pkt)
            .unwrap();
        assert_eq!(panel_frame_restored.rotation, 2);
        assert_eq!(panel_frame_restored.flags, panel.flags);
    }

    #[test]
    fn test_texture_orientations_all_faces() {
        let base = [0, 1, 2, 3, 4, 5];

        assert_eq!(orient_textures(Direction::Down, base), [0, 1, 2, 3, 4, 5]);

        assert_eq!(orient_textures(Direction::Up, base), [1, 0, 2, 3, 5, 4]);

        assert_eq!(orient_textures(Direction::North, base), [4, 5, 0, 1, 2, 3]);

        assert_eq!(orient_textures(Direction::South, base), [4, 5, 1, 0, 3, 2]);

        assert_eq!(orient_textures(Direction::West, base), [4, 5, 3, 2, 0, 1]);

        assert_eq!(orient_textures(Direction::East, base), [4, 5, 2, 3, 1, 0]);
    }

    #[test]
    fn test_placement_validation_and_kinds() {
        let pos = BlockPos(5, 64, 5);

        assert!(can_place_machine(pos, MachineKind::Deployer));
        assert!(!can_place_machine(
            BlockPos(5, -1, 5),
            MachineKind::Deployer
        ));

        assert!(!can_place_machine_panel(
            pos,
            MachinePanelKind::SolarPanel,
            false
        ));
        assert!(can_place_machine_panel(
            pos,
            MachinePanelKind::SolarPanel,
            true
        ));

        assert!(can_place_machine_panel(pos, MachinePanelKind::Pump, false));
        assert!(can_place_machine_panel(
            pos,
            MachinePanelKind::Accelerator,
            false
        ));

        for meta in 0..16u8 {
            let kind = MachineKind::from_meta(meta).unwrap();
            assert_eq!(kind.to_meta(), meta);
            assert_eq!(MachineKind::from_block_id(kind.block_id()), Some(kind));
        }

        for meta in 0..5u8 {
            let panel = MachinePanelKind::from_meta(meta).unwrap();
            assert_eq!(panel.to_meta(), meta);
            assert_eq!(
                MachinePanelKind::from_block_id(panel.block_id()),
                Some(panel)
            );
        }
    }
}

#[cfg(test)]
mod registration_tests {
    use super::*;

    #[test]
    fn screwdriver_cycles_machine_and_panel_rot() {
        let mut nbt = HashMap::new();
        assert!(init_machine_nbt(
            "rustpower_2:deployer",
            [0.0; 3],
            0.0,
            0.0,
            [0, 0, 0],
            &mut nbt
        ));
        assert_eq!(nbt["rot"], "3");
        assert_eq!(
            screwdriver_rotate_nbt("rustpower_2:deployer", &mut nbt),
            Some(true)
        );
        assert_eq!(nbt["rot"], "4");
        let mut p = HashMap::new();
        p.insert("rot".to_string(), "3".to_string());
        screwdriver_rotate_nbt("rustpower_2:pump", &mut p);
        assert_eq!(p["rot"], "0");
        assert_eq!(screwdriver_rotate_nbt("rustpower_2:lamp", &mut p), None);
    }
}
