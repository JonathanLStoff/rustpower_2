use crate::BluePowerConductor;
use crate::{BLUTRICITY_CONDUCTOR_RESISTANCE, BLUTRICITY_NOMINAL_VOLTAGE};
use std::collections::HashMap;

pub const THERMOPILE_BLOCK_ID: &str = "rustpower_2:thermopile";

pub const THERMOPILE_TE_NAME: &str = "RPThermopile";

pub const THERMOPILE_METADATA: u8 = 11;

pub const THERMOPILE_NOMINAL_VOLTAGE: f64 = BLUTRICITY_NOMINAL_VOLTAGE;

pub const THERMOPILE_GEN_RATE: f64 = 0.005;

pub const THERMOPILE_SCAN_INTERVAL: u32 = 20;

pub const WEATHER_CHANCE: u32 = 300;

pub const THERMOPILE_CAPACITANCE: f64 = 0.25;

#[derive(Debug, Clone, PartialEq)]
pub struct TileThermopile {

    pub cond: BluePowerConductor,

    pub ticks: u32,

    pub t_hot: i32,

    pub t_cold: i32,

    pub con_mask: i32,
}

impl Default for TileThermopile {
    fn default() -> Self {
        Self::new()
    }
}

impl TileThermopile {

    pub fn new() -> Self {
        Self {
            cond: BluePowerConductor::new(THERMOPILE_CAPACITANCE),
            ticks: 0,
            t_hot: 0,
            t_cold: 0,
            con_mask: -1,
        }
    }

    pub fn voltage(&self) -> f64 {
        self.cond.voltage
    }

    pub fn block_heat(block_id: &str, is_nether: bool) -> (i32, i32) {
        let id = block_id.strip_prefix("minecraft:").unwrap_or(block_id);
        match id {
            "air" | "cave_air" | "void_air" => {
                if is_nether {
                    (1, 0)
                } else {
                    (0, 1)
                }
            }
            "ice" | "snow_block" => (0, 100),
            "snow" => (0, 50),
            "water" | "flowing_water" => (0, 25),
            "lava" | "flowing_lava" => (100, 0),
            "torch" | "wall_torch" => (5, 0),
            "fire" | "soul_fire" => (25, 0),
            "jack_o_lantern" => (3, 0),
            _ => (0, 0),
        }
    }

    pub fn scan(neighbors: &[&str; 6], is_nether: bool) -> (i32, i32) {
        neighbors.iter().fold((0, 0), |(hot_acc, cold_acc), id| {
            let (h, c) = Self::block_heat(id, is_nether);
            (hot_acc + h, cold_acc + c)
        })
    }

    pub fn lava_cools(&self) -> bool {
        self.t_hot >= 100 && self.t_cold >= 200
    }

    pub fn melts_neighbors(&self) -> bool {
        self.t_hot >= 100
    }

    pub fn weathers(
        &self,
        around: &[(&str, bool); 6],
        nether: bool,
        mut one_in: impl FnMut(u32) -> bool,
    ) -> Vec<(usize, &'static str)> {
        let mut out = Vec::new();
        if self.lava_cools() {
            for (i, &(block, source)) in around.iter().enumerate() {
                if block == "minecraft:lava" && one_in(WEATHER_CHANCE) {
                    let stone = if source {
                        "minecraft:obsidian"
                    } else {
                        "rustpower_2:basalt"
                    };
                    out.push((i, stone));
                    break;
                }
            }
        }
        if self.melts_neighbors() {
            for (i, &(block, _)) in around.iter().enumerate() {
                if !one_in(WEATHER_CHANCE) {
                    continue;
                }
                let left = match block {
                    "minecraft:snow" => "minecraft:air",
                    "minecraft:ice" | "minecraft:snow_block" if nether => "minecraft:air",
                    "minecraft:ice" | "minecraft:snow_block" => "minecraft:water",
                    _ => continue,
                };
                out.push((i, left));
                break;
            }
        }
        out
    }

    pub fn will_rescan(&self) -> bool {
        self.cond.voltage <= THERMOPILE_NOMINAL_VOLTAGE && self.ticks + 1 > THERMOPILE_SCAN_INTERVAL
    }

    pub fn tick(&mut self, scan: impl FnOnce() -> (i32, i32)) -> (f64, bool) {
        if self.cond.voltage > THERMOPILE_NOMINAL_VOLTAGE {
            return (0.0, false);
        }

        self.ticks += 1;
        let mut rescanned = false;
        if self.ticks > THERMOPILE_SCAN_INTERVAL {
            self.ticks = 0;
            let (hot, cold) = scan();
            self.t_hot = hot;
            self.t_cold = cold;
            rescanned = true;
        }

        let min_temp = self.t_hot.min(self.t_cold).max(0);
        let gen = THERMOPILE_GEN_RATE * (min_temp as f64);
        self.cond.apply_direct(gen);
        (gen, rescanned)
    }

    pub fn conduct(&mut self, other: &mut BluePowerConductor) -> f64 {
        self.cond.step_iterate(other)
    }

    pub fn from_nbt(nbt: &HashMap<String, String>) -> Self {
        let mut thermo = Self::new();
        let get = |k: &str| nbt.get(k).and_then(|v| v.parse::<f64>().ok());
        thermo.cond.charge = get("charge").unwrap_or(0.0).max(0.0);
        thermo.cond.current = get("current").unwrap_or(0.0);
        thermo.cond.resistance = get("resistance").unwrap_or(BLUTRICITY_CONDUCTOR_RESISTANCE);
        thermo.cond.capacitance = get("capacitance")
            .unwrap_or(THERMOPILE_CAPACITANCE)
            .max(0.01);
        thermo.cond.voltage = thermo.cond.charge / thermo.cond.capacitance;
        if let Some(t) = nbt.get("ticks").and_then(|v| v.parse::<u32>().ok()) {
            thermo.ticks = t;
        }
        if let Some(th) = nbt.get("t_hot").and_then(|v| v.parse::<i32>().ok()) {
            thermo.t_hot = th;
        }
        if let Some(tc) = nbt.get("t_cold").and_then(|v| v.parse::<i32>().ok()) {
            thermo.t_cold = tc;
        }
        if let Some(mask) = nbt.get("con_mask").and_then(|v| v.parse::<i32>().ok()) {
            thermo.con_mask = mask;
        }
        thermo
    }

    pub fn to_nbt(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("charge".into(), self.cond.charge.to_string());
        nbt.insert("current".into(), self.cond.current.to_string());
        nbt.insert("resistance".into(), self.cond.resistance.to_string());
        nbt.insert("capacitance".into(), self.cond.capacitance.to_string());
        nbt.insert("ticks".into(), self.ticks.to_string());
        nbt.insert("t_hot".into(), self.t_hot.to_string());
        nbt.insert("t_cold".into(), self.t_cold.to_string());
        nbt.insert("con_mask".into(), self.con_mask.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thermopile_differential_generation() {
        let mut therm = TileThermopile::new();
        assert_eq!(therm.voltage(), 0.0);

        let neighbors = [
            "minecraft:lava",
            "minecraft:water",
            "minecraft:air",
            "minecraft:air",
            "minecraft:air",
            "minecraft:air",
        ];
        let (hot, cold) = TileThermopile::scan(&neighbors, false);
        assert_eq!(hot, 100);

        assert_eq!(cold, 29);

        for _ in 0..20 {
            therm.tick(|| (hot, cold));
        }
        let (gen, rescanned) = therm.tick(|| (hot, cold));
        assert!(rescanned);
        assert_eq!(therm.t_hot, 100);
        assert_eq!(therm.t_cold, 29);

        assert!((gen - 0.145).abs() < 1e-6);
        assert!(therm.voltage() > 0.0);
    }

    #[test]
    fn test_thermopile_ice_lava_gradient() {
        let mut therm = TileThermopile::new();
        let neighbors = [
            "minecraft:lava",
            "minecraft:ice",
            "minecraft:lava",
            "minecraft:ice",
            "minecraft:air",
            "minecraft:air",
        ];
        let (hot, cold) = TileThermopile::scan(&neighbors, false);

        assert_eq!(hot, 200);
        assert_eq!(cold, 202);

        therm.ticks = 20;
        let (gen, _) = therm.tick(|| (hot, cold));

        assert_eq!(gen, 1.0);
    }

    #[test]
    fn test_thermopile_overvoltage_cutoff() {
        let mut therm = TileThermopile::new();
        therm.t_hot = 100;
        therm.t_cold = 100;
        therm.cond.voltage = 100.1;

        let (gen, rescanned) = therm.tick(|| (100, 100));
        assert_eq!(gen, 0.0);
        assert!(!rescanned);
        assert_eq!(therm.ticks, 0);
    }

    #[test]
    fn test_thermal_hazard_checks() {
        let mut therm = TileThermopile::new();
        therm.t_hot = 99;
        therm.t_cold = 200;
        assert!(!therm.lava_cools());
        assert!(!therm.melts_neighbors());

        therm.t_hot = 100;
        therm.t_cold = 199;
        assert!(!therm.lava_cools());
        assert!(therm.melts_neighbors());

        therm.t_hot = 100;
        therm.t_cold = 200;
        assert!(therm.lava_cools());
        assert!(therm.melts_neighbors());
    }

    #[test]
    fn fire_is_hot_and_a_furnace_is_not() {
        let heat = |id| TileThermopile::block_heat(id, false);
        assert_eq!(heat("minecraft:fire"), (25, 0));
        assert_eq!(heat("minecraft:jack_o_lantern"), (3, 0));
        assert_eq!(heat("minecraft:torch"), (5, 0));
        assert_eq!(heat("minecraft:furnace"), (0, 0));
    }

    #[test]
    fn a_hot_thermopile_wears_what_is_around_it() {
        let mut t = TileThermopile::new();
        let around = [
            ("minecraft:lava", false),
            ("minecraft:lava", true),
            ("minecraft:ice", false),
            ("minecraft:snow", false),
            ("minecraft:stone", false),
            ("minecraft:air", false),
        ];
        assert!(t.weathers(&around, false, |_| true).is_empty(), "cool");
        (t.t_hot, t.t_cold) = (200, 150);
        let melted = [(2, "minecraft:water")];
        assert_eq!(t.weathers(&around, false, |_| true), melted);
        assert_eq!(
            t.weathers(&around, true, |_| true),
            [(2, "minecraft:air")],
            "the Nether"
        );
        t.t_cold = 200;
        let both = [(0, "rustpower_2:basalt"), (2, "minecraft:water")];
        assert_eq!(t.weathers(&around, false, |_| true), both);

        let mut rolls = [false, true, true, true, false, true].into_iter();
        let late = t.weathers(&around, false, |_| rolls.next().unwrap());
        assert_eq!(late, [(1, "minecraft:obsidian"), (3, "minecraft:air")]);
        assert!(t.weathers(&around, false, |_| false).is_empty());
    }

    #[test]
    fn test_thermopile_conduction() {
        let mut therm = TileThermopile::new();
        therm.cond.add_charge(40.0);

        let mut wire = BluePowerConductor::new(0.25);
        let flow = therm.conduct(&mut wire);
        assert!(flow > 0.0);
        assert!(wire.voltage > 0.0);
    }

    #[test]
    fn test_thermopile_chunk_reload_persistence() {
        let mut therm = TileThermopile::new();
        therm.ticks = 17;
        therm.t_hot = 100;
        therm.t_cold = 50;
        therm.cond.add_charge(8.0);
        therm.con_mask = 63;

        let mut nbt = HashMap::new();
        therm.to_nbt(&mut nbt);

        let restored = TileThermopile::from_nbt(&nbt);
        assert_eq!(restored.ticks, 17);
        assert_eq!(restored.t_hot, 100);
        assert_eq!(restored.t_cold, 50);
        assert_eq!(restored.con_mask, 63);
        assert!((restored.voltage() - therm.voltage()).abs() < 1e-6);
        assert!((restored.cond.charge - therm.cond.charge).abs() < 1e-6);
    }
}
