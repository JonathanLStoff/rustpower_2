use crate::BluePowerConductor;
use crate::{BLUTRICITY_CONDUCTOR_RESISTANCE, BLUTRICITY_NOMINAL_VOLTAGE};
use std::collections::HashMap;

pub const SOLAR_BLOCK_ID: &str = "rustpower_2:solar_panel";

pub const SOLAR_TE_NAME: &str = "RPSolar";

pub const SOLAR_METADATA: u8 = 0;

pub const SOLAR_NOMINAL_VOLTAGE: f64 = BLUTRICITY_NOMINAL_VOLTAGE;

pub const SOLAR_CURRENT_GEN: f64 = 2.0;

pub const SOLAR_CAPACITANCE: f64 = 0.25;

pub const SOLAR_PART_BOUNDS: [f32; 6] = [0.0, 0.0, 0.0, 1.0, 0.25, 1.0];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolarEnvironment {

    pub sky_light: u8,

    pub day_time: i64,

    pub rain: f32,

    pub thunder: f32,
}

impl SolarEnvironment {

    pub fn sees_sky(&self) -> bool {
        self.sky_light >= 15
    }

    pub fn is_day(&self) -> bool {
        crate::logic::is_daytime(self.day_time, self.rain, self.thunder)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TileSolarPanel {

    pub cond: BluePowerConductor,

    pub con_mask: i32,
}

impl Default for TileSolarPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl TileSolarPanel {

    pub fn new() -> Self {
        Self {
            cond: BluePowerConductor::new(SOLAR_CAPACITANCE),
            con_mask: -1,
        }
    }

    pub fn voltage(&self) -> f64 {
        self.cond.voltage
    }

    pub fn tick(&mut self, sees_sky: bool, is_day: bool) -> f64 {
        if sees_sky && is_day && self.cond.voltage <= SOLAR_NOMINAL_VOLTAGE {
            self.cond.apply_direct(SOLAR_CURRENT_GEN);
            SOLAR_CURRENT_GEN
        } else {
            0.0
        }
    }

    pub fn tick_env(&mut self, env: &SolarEnvironment) -> f64 {
        self.tick(env.sees_sky(), env.is_day())
    }

    pub fn conduct(&mut self, other: &mut BluePowerConductor) -> f64 {
        self.cond.step_iterate(other)
    }

    pub fn from_nbt(nbt: &HashMap<String, String>) -> Self {
        let mut panel = Self::new();
        let get = |k: &str| nbt.get(k).and_then(|v| v.parse::<f64>().ok());
        panel.cond.charge = get("charge").unwrap_or(0.0).max(0.0);
        panel.cond.current = get("current").unwrap_or(0.0);
        panel.cond.resistance = get("resistance").unwrap_or(BLUTRICITY_CONDUCTOR_RESISTANCE);
        panel.cond.capacitance = get("capacitance").unwrap_or(SOLAR_CAPACITANCE).max(0.01);
        panel.cond.voltage = panel.cond.charge / panel.cond.capacitance;
        if let Some(mask) = nbt.get("con_mask").and_then(|v| v.parse::<i32>().ok()) {
            panel.con_mask = mask;
        }
        panel
    }

    pub fn to_nbt(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("charge".into(), self.cond.charge.to_string());
        nbt.insert("current".into(), self.cond.current.to_string());
        nbt.insert("resistance".into(), self.cond.resistance.to_string());
        nbt.insert("capacitance".into(), self.cond.capacitance.to_string());
        nbt.insert("con_mask".into(), self.con_mask.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solar_panel_daylight_generation() {
        let mut solar = TileSolarPanel::new();
        assert_eq!(solar.voltage(), 0.0);

        let generated = solar.tick(true, true);
        assert_eq!(generated, 2.0);

        assert!((solar.voltage() - 0.4).abs() < 1e-6);

        let gen_night = solar.tick(true, false);
        assert_eq!(gen_night, 0.0);
        assert!((solar.voltage() - 0.4).abs() < 1e-6);

        let gen_obstructed = solar.tick(false, true);
        assert_eq!(gen_obstructed, 0.0);
    }

    #[test]
    fn test_solar_panel_voltage_cutoff() {
        let mut solar = TileSolarPanel::new();
        solar.cond.voltage = 100.1;
        solar.cond.charge = 100.1 * 0.25;

        let generated = solar.tick(true, true);
        assert_eq!(generated, 0.0);

        solar.cond.voltage = 100.0;
        solar.cond.charge = 100.0 * 0.25;
        let generated = solar.tick(true, true);
        assert_eq!(generated, 2.0);
    }

    #[test]
    fn test_solar_environment_checks() {
        let env_day = SolarEnvironment {
            sky_light: 15,
            day_time: 6000,
            rain: 0.0,
            thunder: 0.0,
        };
        assert!(env_day.sees_sky());
        assert!(env_day.is_day());

        let mut solar = TileSolarPanel::new();
        let gen = solar.tick_env(&env_day);
        assert_eq!(gen, 2.0);

        let env_night = SolarEnvironment {
            sky_light: 15,
            day_time: 18000,
            rain: 0.0,
            thunder: 0.0,
        };
        assert!(!env_night.is_day());
        assert_eq!(solar.tick_env(&env_night), 0.0);

        let rain = SolarEnvironment {
            rain: 1.0,
            ..env_day
        };
        let storm = SolarEnvironment {
            thunder: 1.0,
            ..rain
        };
        assert_eq!(solar.tick_env(&rain), 2.0);
        assert_eq!(solar.tick_env(&storm), 0.0);
    }

    #[test]
    fn test_solar_panel_conduction() {
        let mut solar = TileSolarPanel::new();
        solar.cond.add_charge(10.0);

        let mut wire = BluePowerConductor::new(0.25);
        assert_eq!(wire.voltage, 0.0);

        let flow = solar.conduct(&mut wire);
        assert!(flow > 0.0);
        assert!(wire.voltage > 0.0);
        assert!(solar.voltage() < 40.0);
    }

    #[test]
    fn test_solar_panel_chunk_reload_persistence() {
        let mut solar = TileSolarPanel::new();
        solar.tick(true, true);
        solar.tick(true, true);
        solar.con_mask = 42;

        let mut nbt = HashMap::new();
        solar.to_nbt(&mut nbt);

        let restored = TileSolarPanel::from_nbt(&nbt);
        assert_eq!(restored.con_mask, 42);
        assert!((restored.voltage() - solar.voltage()).abs() < 1e-6);
        assert!((restored.cond.charge - solar.cond.charge).abs() < 1e-6);
        assert_eq!(restored.cond.resistance, solar.cond.resistance);
    }
}
