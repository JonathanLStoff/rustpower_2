use rekkit_core::side::Direction;
use serde::{Deserialize, Serialize};

pub const BLOCK_MACHINE_PANEL_HARDNESS: f32 = 2.0;

pub const BLOCK_MACHINE_PANEL_RESISTANCE: f32 = 10.0;

pub const BLOCK_MACHINE_PANEL_TOOL: &str = "minecraft:mineable/pickaxe";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MachinePanelKind {

    SolarPanel = 0,

    Pump = 1,

    Accelerator = 2,

    Grate = 3,

    Transformer = 4,
}

impl MachinePanelKind {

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
        match id {
            "rustpower_2:solar_panel" | "solar_panel" => Some(Self::SolarPanel),
            "rustpower_2:pump" | "pump" => Some(Self::Pump),
            "rustpower_2:accelerator" | "accelerator" => Some(Self::Accelerator),
            "rustpower_2:grate" | "grate" => Some(Self::Grate),
            "rustpower_2:transformer" | "transformer" => Some(Self::Transformer),
            _ => None,
        }
    }

    pub const fn unlocalized_name(self) -> &'static str {
        match self {
            Self::SolarPanel => "tile.rppanel.solar",
            Self::Pump => "tile.rppanel.pump",
            Self::Accelerator => "tile.rppanel.accel",
            Self::Grate => "tile.rppanel.grate",
            Self::Transformer => "tile.rppanel.transformer",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::SolarPanel => "Solar Panel",
            Self::Pump => "Pump",
            Self::Accelerator => "Accelerator",
            Self::Grate => "Grate",
            Self::Transformer => "Transformer",
        }
    }

    pub const fn is_quarter_slab(self) -> bool {
        matches!(self, Self::SolarPanel)
    }

    pub const fn bounding_box(self) -> [f64; 6] {
        match self {
            Self::SolarPanel => [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
            Self::Pump | Self::Accelerator | Self::Grate | Self::Transformer => {
                [0.0, 0.0, 0.0, 1.0, 1.0, 1.0]
            }
        }
    }

    pub fn can_place_at(self, solid_below: bool) -> bool {
        if self == Self::SolarPanel {
            solid_below
        } else {
            true
        }
    }

    pub fn calculate_placement_rotation(
        self,
        yaw: f32,
        pitch: f32,
        player_offset: (f64, f64, f64),
        side_clicked: u8,
    ) -> u8 {
        match self {
            Self::SolarPanel => {
                let yawrx = ((yaw * 4.0 / 360.0 + 0.5).floor() as i32) & 3;
                yawrx as u8
            }
            Self::Pump => {
                let rot = ((yaw * 4.0 / 360.0 + 2.5).floor() as i32) & 3;
                rot as u8
            }
            Self::Accelerator | Self::Grate => get_facing(yaw, pitch, player_offset),
            Self::Transformer => {
                let down = (side_clicked ^ 1) as i32;
                let yaw_quad = ((yaw / 90.0 + 0.5).floor() as i32) & 3;
                let pitch_quad = (pitch / 90.0 + 0.5).floor() as i32;
                let rot = match down {
                    0 => yaw_quad,
                    1 => yaw_quad ^ ((yaw_quad & 1) << 1),
                    2 => {
                        if (yaw_quad & 1) > 0 {
                            if pitch_quad > 0 {
                                2
                            } else {
                                0
                            }
                        } else {
                            (1 - yaw_quad) & 3
                        }
                    }
                    3 => {
                        if (yaw_quad & 1) > 0 {
                            if pitch_quad > 0 {
                                2
                            } else {
                                0
                            }
                        } else {
                            (yaw_quad - 1) & 3
                        }
                    }
                    4 => {
                        if (yaw_quad & 1) == 0 {
                            if pitch_quad > 0 {
                                2
                            } else {
                                0
                            }
                        } else {
                            (yaw_quad - 2) & 3
                        }
                    }
                    5 => {
                        if (yaw_quad & 1) == 0 {
                            if pitch_quad > 0 {
                                2
                            } else {
                                0
                            }
                        } else {
                            (2 - yaw_quad) & 3
                        }
                    }
                    _ => 0,
                };
                ((down << 2) | (rot & 3)) as u8
            }
        }
    }
}

pub fn get_facing(yaw: f32, _pitch: f32, player_offset: (f64, f64, f64)) -> u8 {
    let (dx, dy, dz) = player_offset;
    if dx.abs() < 2.0 && dz.abs() < 2.0 {
        if dy > 2.0 {
            return 0;
        }
        if dy < 0.0 {
            return 1;
        }
    }

    let yawrx = ((yaw * 4.0 / 360.0 + 0.5).floor() as i32) & 3;
    match yawrx {
        0 => 3,
        1 => 4,
        2 => 2,
        _ => 5,
    }
}

pub fn orientation_to_direction(side: u8) -> Direction {
    match side {
        0 => Direction::Down,
        1 => Direction::Up,
        2 => Direction::North,
        3 => Direction::South,
        4 => Direction::West,
        5 => Direction::East,
        _ => Direction::North,
    }
}

pub fn direction_to_orientation(dir: Direction) -> u8 {
    match dir {
        Direction::Down => 0,
        Direction::Up => 1,
        Direction::North => 2,
        Direction::South => 3,
        Direction::West => 4,
        Direction::East => 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_machine_panel_kinds_and_meta() {
        for meta in 0..=4 {
            let kind = MachinePanelKind::from_meta(meta).expect("valid meta");
            assert_eq!(kind.to_meta(), meta);
            assert_eq!(MachinePanelKind::from_block_id(kind.block_id()), Some(kind));
        }
        assert!(MachinePanelKind::from_meta(5).is_none());
    }

    #[test]
    fn test_solar_panel_shape_and_placement() {
        let solar = MachinePanelKind::SolarPanel;
        assert!(solar.is_quarter_slab());
        assert_eq!(solar.bounding_box(), [0.0, 0.0, 0.0, 1.0, 0.25, 1.0]);

        assert!(!solar.can_place_at(false));
        assert!(solar.can_place_at(true));

        assert!(MachinePanelKind::Pump.can_place_at(false));
        assert!(MachinePanelKind::Accelerator.can_place_at(false));
        assert!(MachinePanelKind::Grate.can_place_at(false));
        assert!(MachinePanelKind::Transformer.can_place_at(false));
    }

    #[test]
    fn test_full_block_shapes() {
        for kind in [
            MachinePanelKind::Pump,
            MachinePanelKind::Accelerator,
            MachinePanelKind::Grate,
            MachinePanelKind::Transformer,
        ] {
            assert!(!kind.is_quarter_slab());
            assert_eq!(kind.bounding_box(), [0.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
        }
    }

    #[test]
    fn test_get_facing_vertical_and_horizontal() {

        let facing_down = get_facing(0.0, 90.0, (0.0, 2.5, 0.0));
        assert_eq!(facing_down, 0);

        let facing_up = get_facing(0.0, -90.0, (0.0, -0.5, 0.0));
        assert_eq!(facing_up, 1);

        assert_eq!(get_facing(0.0, 0.0, (5.0, 1.0, 5.0)), 3);

        assert_eq!(get_facing(90.0, 0.0, (5.0, 1.0, 5.0)), 4);

        assert_eq!(get_facing(180.0, 0.0, (5.0, 1.0, 5.0)), 2);

        assert_eq!(get_facing(270.0, 0.0, (5.0, 1.0, 5.0)), 5);
    }

    #[test]
    fn test_placement_rotation_for_each_machine_panel() {

        let rot_solar = MachinePanelKind::SolarPanel.calculate_placement_rotation(
            90.0,
            0.0,
            (0.0, 0.0, 0.0),
            1,
        );
        assert_eq!(rot_solar, 1);

        let rot_pump =
            MachinePanelKind::Pump.calculate_placement_rotation(0.0, 0.0, (0.0, 0.0, 0.0), 1);
        assert_eq!(rot_pump, 2);

        let rot_accel = MachinePanelKind::Accelerator.calculate_placement_rotation(
            0.0,
            0.0,
            (5.0, 1.0, 5.0),
            1,
        );
        assert_eq!(rot_accel, 3);

        let rot_trans = MachinePanelKind::Transformer.calculate_placement_rotation(
            0.0,
            0.0,
            (0.0, 0.0, 0.0),
            1,
        );

        assert_eq!(rot_trans, 0);
    }
}
