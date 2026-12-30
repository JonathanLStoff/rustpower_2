use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const DIRMAP: [u8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 11, 14, 18, 23];

pub const CON_DIR_MASK: [u32; 6] = [
    17_895_680,
    35_791_360,
    71_565_329,
    143_130_658,
    268_452_932,
    536_905_864,
];

pub const RESISTANCE: f64 = 0.01;

pub const IND_SCALE: f64 = 0.07;

pub const COND_PARALLEL: f64 = 0.5;

pub const INV_CAP_ENDPOINT: f64 = 0.25;

pub const INV_CAP_PANEL: f64 = 4.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlueConductor {

    pub imask: u32,

    pub currents: Vec<f64>,

    pub vcap: f64,

    pub icap: f64,

    pub veff: f64,

    pub last_tick: u32,

    pub it1: f64,

    pub itot: f64,

    pub inv_cap: f64,

    pub endpoint: bool,

    pub charge: i32,

    pub flow: i32,
}

pub type BluePowerConductor = BlueConductor;

impl BlueConductor {

    pub fn new(inv_cap: f64) -> Self {
        Self {
            imask: 0,
            currents: Vec::new(),
            vcap: 0.0,
            icap: 0.0,
            veff: 0.0,
            last_tick: 0,
            it1: 0.0,
            itot: 0.0,
            inv_cap,
            endpoint: false,
            charge: 0,
            flow: 0,
        }
    }

    pub fn endpoint() -> Self {
        Self {
            endpoint: true,
            ..Self::new(INV_CAP_ENDPOINT)
        }
    }

    pub fn panel() -> Self {
        Self::new(INV_CAP_PANEL)
    }

    pub fn recache(&mut self, conm: u32, econm: u32) {
        let mut imo = 0u32;
        for a in 0..3 {
            if conm & CON_DIR_MASK[a * 2] != 0 {
                imo |= 1 << a;
            }
        }
        for (a, d) in DIRMAP.iter().enumerate() {
            if econm & (1 << d) != 0 {
                imo |= 8 << a;
            }
        }
        if self.imask == imo {
            return;
        }
        let mut c2 = Vec::with_capacity(imo.count_ones() as usize);
        let mut s = 0usize;
        for a in 0..15 {
            let m = 1u32 << a;
            let mut v = 0.0;
            if self.imask & m != 0 {
                v = self.currents[s];
                s += 1;
            }
            if imo & m != 0 {
                c2.push(v);
            }
        }
        self.currents = c2;
        self.imask = imo;
    }

    pub fn add_slot(&mut self, slot: u32) {
        let m = 1u32 << slot;
        if self.imask & m != 0 {
            return;
        }
        let idx = (self.imask & (m - 1)).count_ones() as usize;
        self.currents.insert(idx, 0.0);
        self.imask |= m;
    }

    pub fn remove_slot(&mut self, slot: u32) {
        let m = 1u32 << slot;
        if self.imask & m == 0 {
            return;
        }
        let idx = (self.imask & (m - 1)).count_ones() as usize;
        self.currents.remove(idx);
        self.imask &= !m;
    }

    fn compute_voltage(&mut self) {
        self.itot = 0.5 * self.it1;
        self.it1 = 0.0;
        self.vcap += 0.05 * self.icap * self.inv_cap;
        self.icap = 0.0;
    }

    pub fn voltage(&mut self, tick: u64) -> f64 {
        let lt = (tick & 0xFFFF) as u32;
        if lt != self.last_tick {
            self.last_tick = lt;
            self.compute_voltage();
        }
        self.vcap
    }

    pub fn apply_current(&mut self, tick: u64, i_in: f64) {
        self.voltage(tick);
        self.icap += i_in;
        self.it1 += i_in.abs();
    }

    pub fn apply_direct(&mut self, tick: u64, i_in: f64) {
        self.apply_current(tick, i_in);
    }

    pub fn draw_power(&mut self, tick: u64, p: f64) {
        let p1 = self.vcap * self.vcap - 0.1 * p * self.inv_cap;
        let t = if p1 < 0.0 { 0.0 } else { p1.sqrt() - self.vcap };
        self.apply_direct(tick, 20.0 * t / self.inv_cap);
    }

    pub fn energy(&mut self, tick: u64, vthresh: f64) -> f64 {
        let d = self.voltage(tick);
        let tr = 0.5 * (d * d - vthresh * vthresh) / self.inv_cap;
        if tr < 0.0 {
            0.0
        } else {
            tr
        }
    }

    pub fn apply_power(&mut self, tick: u64, p: f64) {
        let t = (self.vcap * self.vcap + 0.1 * p * self.inv_cap).sqrt() - self.vcap;
        self.apply_direct(tick, 20.0 * t / self.inv_cap);
    }

    pub fn endpoint_update(&mut self, tick: u64) {
        self.charge = (self.voltage(tick) * 10.0) as i32;
        self.flow = (self.flow << 1) | i32::from(self.charge >= 600);
    }

    pub fn charge_scaled(&self, i: i32) -> i32 {
        if self.endpoint {
            i.min(i * self.charge / 1000)
        } else {
            0
        }
    }

    pub fn flow_scaled(&self, i: i32) -> i32 {
        if self.endpoint {
            self.flow.count_ones() as i32 * i / 32
        } else {
            0
        }
    }

    pub fn save(&self, nbt: &mut HashMap<String, String>) {
        nbt.insert("bpim".into(), self.imask.to_string());
        let list: Vec<String> = self.currents.iter().map(|c| c.to_string()).collect();
        nbt.insert("bpil".into(), list.join(","));
        nbt.insert("vcap".into(), self.vcap.to_string());
        nbt.insert("icap".into(), self.icap.to_string());
        nbt.insert("veff".into(), self.veff.to_string());
        nbt.insert("it1".into(), self.it1.to_string());
        nbt.insert("itot".into(), self.itot.to_string());
        nbt.insert("ltk".into(), self.last_tick.to_string());
        if self.endpoint {
            nbt.insert("chg".into(), self.charge.to_string());
            nbt.insert("flw".into(), self.flow.to_string());
        }
    }

    pub fn load(&mut self, nbt: &HashMap<String, String>) {
        let f = |k: &str| {
            nbt.get(k)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        self.imask = nbt
            .get("bpim")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(0);
        let l = self.imask.count_ones() as usize;
        self.currents = vec![0.0; l];
        let list: Vec<f64> = nbt
            .get("bpil")
            .map(|s| {
                s.split(',')
                    .filter(|p| !p.is_empty())
                    .filter_map(|p| p.parse().ok())
                    .collect()
            })
            .unwrap_or_default();
        if list.len() == l {
            self.currents = list;
            self.vcap = f("vcap");
            self.icap = f("icap");
            self.veff = f("veff");
            self.it1 = f("it1");
            self.itot = f("itot");
            self.last_tick = nbt
                .get("ltk")
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0);
        }
        if let Some(c) = nbt.get("chg").and_then(|v| v.parse::<i32>().ok()) {
            self.charge = c;
        }
        if let Some(fl) = nbt.get("flw").and_then(|v| v.parse::<i32>().ok()) {
            self.flow = fl;
        }
    }
}

#[derive(Debug, Default)]
pub struct BlueGrid {

    pub nodes: HashMap<u64, BlueConductor>,

    links: HashMap<(u64, u32), u64>,
}

impl BlueGrid {

    pub fn add(&mut self, id: u64, c: BlueConductor) {
        self.nodes.insert(id, c);
    }

    pub fn link(&mut self, a: u64, slot_a: u32, b: u64, slot_b: u32) {
        self.links.insert((a, slot_a), b);
        self.links.insert((b, slot_b), a);
        for (id, slot) in [(a, slot_a), (b, slot_b)] {
            if let Some(n) = self.nodes.get_mut(&id) {
                n.add_slot(slot);
            }
        }
    }

    pub fn remove(&mut self, id: u64) {
        self.links.retain(|(n, _), other| *n != id && *other != id);
        self.nodes.remove(&id);
    }

    pub fn iterate(&mut self, id: u64, tick: u64) {
        let Some(mut me) = self.nodes.remove(&id) else {
            return;
        };
        me.voltage(tick);
        let mut s = 0usize;
        let mut dm = me.imask;
        while dm > 0 {
            let d = dm.trailing_zeros();
            dm &= !(1u32 << d);
            let Some(other_id) = self.links.get(&(id, d)).copied() else {
                s += 1;
                continue;
            };
            let Some(other) = self.nodes.get_mut(&other_id) else {
                s += 1;
                continue;
            };
            let i = me.currents.get(s).copied().unwrap_or(0.0);
            let v = me.vcap - other.voltage(tick);
            let r = RESISTANCE + RESISTANCE;
            let i_next = i + (v - i * r) * IND_SCALE;
            if let Some(cur) = me.currents.get_mut(s) {
                *cur = i_next;
            }

            let i_flow = i + v * COND_PARALLEL;
            me.apply_current(tick, -i_flow);
            other.apply_current(tick, i_flow);
            s += 1;
        }
        if me.endpoint {
            me.endpoint_update(tick);
        }
        self.nodes.insert(id, me);
    }

    pub fn tick(&mut self, tick: u64) {
        let mut ids: Vec<u64> = self.nodes.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            self.iterate(id, tick);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-12
    }

    #[test]
    fn voltage_calculation_is_exact_and_settles_once_per_tick() {
        let mut c = BlueConductor::endpoint();
        c.apply_current(1, 100.0);

        assert_eq!(c.vcap, 0.0);

        assert!(approx(c.voltage(2), 1.25), "v={}", c.voltage(2));

        assert!(approx(c.voltage(2), 1.25));
        assert_eq!(c.icap, 0.0);

        let mut p = BlueConductor::panel();
        p.apply_current(1, 10.0);
        assert!(approx(p.voltage(2), 2.0));

        let mut d = BlueConductor::endpoint();
        d.apply_current(1, 3.0);
        d.apply_current(1, -5.0);
        assert!(approx(d.it1, 8.0));
        d.voltage(2);
        assert!(approx(d.itot, 4.0));
        assert_eq!(d.it1, 0.0);
    }

    #[test]
    fn voltage_wraps_at_65536_ticks() {
        let mut c = BlueConductor::endpoint();
        c.last_tick = 5;
        c.vcap = 7.0;

        assert_eq!(c.voltage(65_541), 7.0);

        assert_eq!(c.voltage(65_542), 7.0);
        assert_eq!(c.last_tick, 6);
    }

    #[test]
    fn exact_current_iteration_step() {
        let mut g = BlueGrid::default();
        let mut a = BlueConductor::endpoint();
        a.vcap = 100.0;
        a.last_tick = 5;
        g.add(1, a);
        let mut b = BlueConductor::endpoint();
        b.last_tick = 5;
        g.add(2, b);
        g.link(1, 0, 2, 0);

        g.iterate(1, 5);
        assert!(
            approx(g.nodes[&1].currents[0], 7.0),
            "{:?}",
            g.nodes[&1].currents
        );

        assert!(approx(g.nodes[&1].icap, -50.0));
        assert!(approx(g.nodes[&2].icap, 50.0));
        assert!(approx(g.nodes[&1].it1, 50.0));

        g.iterate(2, 5);
        assert!(approx(g.nodes[&2].currents[0], -7.0));

        assert!(approx(g.nodes[&2].icap, 100.0));
        assert!(approx(g.nodes[&1].icap, -100.0));

        let va = g.nodes.get_mut(&1).unwrap().voltage(6);
        let vb = g.nodes.get_mut(&2).unwrap().voltage(6);
        assert!(approx(va, 98.75), "va={va}");
        assert!(approx(vb, 1.25), "vb={vb}");

        g.iterate(1, 6);
        assert!(approx(g.nodes[&1].currents[0], 13.8152));

        assert!(approx(g.nodes[&1].icap, -55.75));
        assert!(approx(g.nodes[&2].icap, 55.75));
    }

    #[test]
    fn parallel_flow_uses_pre_update_current() {
        let mut g = BlueGrid::default();
        let mut a = BlueConductor::endpoint();
        a.vcap = 100.0;
        a.last_tick = 5;
        a.add_slot(0);
        a.currents[0] = 10.0;
        g.add(1, a);
        let mut b = BlueConductor::endpoint();
        b.last_tick = 5;
        g.add(2, b);
        g.link(1, 0, 2, 0);
        g.nodes.get_mut(&1).unwrap().currents[0] = 10.0;

        g.iterate(1, 5);

        assert!(approx(g.nodes[&1].currents[0], 16.986));

        assert!(approx(g.nodes[&1].icap, -60.0));
        assert!(approx(g.nodes[&2].icap, 60.0));
    }

    #[test]
    fn parallel_links_carry_separate_currents() {
        let mut g = BlueGrid::default();
        let mut src = BlueConductor::endpoint();
        src.vcap = 100.0;
        src.last_tick = 1;
        g.add(1, src);
        for id in 2..=3 {
            let mut e = BlueConductor::endpoint();
            e.last_tick = 1;
            g.add(id, e);
        }
        g.link(1, 0, 2, 0);
        g.link(1, 1, 3, 0);

        g.iterate(1, 1);
        assert_eq!(g.nodes[&1].imask, 0b11);
        assert_eq!(g.nodes[&1].currents.len(), 2);

        assert!(approx(g.nodes[&1].currents[0], 7.0));
        assert!(approx(g.nodes[&1].currents[1], 7.0));

        assert!(approx(g.nodes[&1].icap, -100.0));
        assert!(approx(g.nodes[&2].icap, 50.0));
        assert!(approx(g.nodes[&3].icap, 50.0));
    }

    #[test]
    fn endpoint_charge_storage_and_flow_history() {
        let mut e = BlueConductor::endpoint();
        e.last_tick = 5;

        e.vcap = 80.0;
        e.endpoint_update(5);
        assert_eq!(e.charge, 800);
        assert_eq!(e.flow & 1, 1);

        e.vcap = 40.0;
        e.endpoint_update(6);
        assert_eq!(e.charge, 400);
        assert_eq!(e.flow & 1, 0);
        assert_eq!(e.flow, 0b10);

        e.vcap = 60.0;
        e.endpoint_update(7);
        assert_eq!(e.charge, 600);
        assert_eq!(e.flow, 0b101);

        assert_eq!(e.charge_scaled(10), 6);
        assert_eq!(e.flow_scaled(32), 2);

        assert_eq!(BlueConductor::panel().charge_scaled(10), 0);
        assert_eq!(BlueConductor::panel().flow_scaled(32), 0);
    }

    #[test]
    fn endpoint_charge_persists() {
        let mut e = BlueConductor::endpoint();
        e.vcap = 80.0;
        e.last_tick = 5;
        e.endpoint_update(5);
        e.recache(CON_DIR_MASK[0], 0);
        e.currents[0] = 1.5;
        let mut nbt = HashMap::new();
        e.save(&mut nbt);
        assert_eq!(nbt["chg"], "800");
        assert_eq!(nbt["flw"], "1");

        let mut r = BlueConductor::endpoint();
        r.load(&nbt);
        assert_eq!(r.imask, 1);
        assert_eq!(r.currents, vec![1.5]);
        assert_eq!(r.vcap, 80.0);
        assert_eq!(r.charge, 800);
        assert_eq!(r.flow, 1);
    }

    #[test]
    fn load_ignores_scalars_when_current_list_is_short() {
        let mut nbt = HashMap::new();
        nbt.insert("bpim".to_string(), "3".to_string());
        nbt.insert("bpil".to_string(), "1.0".to_string());
        nbt.insert("vcap".to_string(), "50.0".to_string());
        let mut c = BlueConductor::endpoint();
        c.load(&nbt);
        assert_eq!(c.imask, 3);
        assert_eq!(c.currents, vec![0.0, 0.0]);
        assert_eq!(c.vcap, 0.0);
    }

    #[test]
    fn recache_maps_axis_and_edge_bits() {

        let mut c = BlueConductor::endpoint();
        c.recache((1 << 24) | (1 << 26), 0);
        assert_eq!(c.imask, 0b011);
        assert_eq!(c.currents, vec![0.0, 0.0]);

        c.recache(0, 1 << 11);
        assert_eq!(c.imask, 0b1000_0000_0000, "imask={:#b}", c.imask);
        assert_eq!(c.currents.len(), 1);

        let mut d = BlueConductor::endpoint();
        d.recache(1 << 24, 0);
        d.currents[0] = 4.0;
        d.recache((1 << 24) | (1 << 28), 0);
        assert_eq!(d.imask, 0b101);
        assert_eq!(d.currents, vec![4.0, 0.0]);

        d.recache((1 << 24) | (1 << 28), 0);
        assert_eq!(d.currents, vec![4.0, 0.0]);
    }

    #[test]
    fn draw_and_apply_power_match_the_formulas() {

        let mut c = BlueConductor::endpoint();
        c.vcap = 100.0;
        c.last_tick = 1;
        c.apply_power(1, 1_000.0);
        let t = (100.0f64 * 100.0 + 0.1 * 1_000.0 * 0.25).sqrt() - 100.0;
        assert!(approx(c.icap, 20.0 * t / 0.25));
        let charged = c.voltage(2);

        let mut d = BlueConductor::endpoint();
        d.vcap = 100.0;
        d.last_tick = 1;
        d.draw_power(1, 1_000.0);
        let t = (100.0f64 * 100.0 - 0.1 * 1_000.0 * 0.25).sqrt() - 100.0;
        assert!(approx(d.icap, 20.0 * t / 0.25));
        assert!(d.voltage(2) < 100.0);
        assert!(charged > 100.0);

        let mut e = BlueConductor::endpoint();
        e.vcap = 10.0;
        e.last_tick = 1;
        e.draw_power(1, 1.0e9);
        assert!(approx(e.voltage(2), 10.0));
        assert!(approx(e.energy(2, 0.0), 200.0));
    }

    #[test]
    fn energy_above_threshold() {
        let mut c = BlueConductor::endpoint();
        c.vcap = 100.0;
        c.last_tick = 3;

        assert!(approx(c.energy(3, 60.0), 12_800.0));
        assert!(approx(c.energy(3, 120.0), 0.0));
    }

    #[test]
    fn missing_neighbour_skips_its_slot() {
        let mut g = BlueGrid::default();
        let mut a = BlueConductor::endpoint();
        a.vcap = 100.0;
        a.last_tick = 5;
        a.add_slot(0);
        a.add_slot(1);
        a.currents[0] = 3.0;
        g.add(1, a);
        g.link(1, 0, 2, 0);
        g.iterate(1, 5);
        assert_eq!(g.nodes[&1].currents[0], 3.0);
        assert_eq!(g.nodes[&1].icap, 0.0);
    }

    #[test]
    fn grid_tick_runs_every_node_and_endpoint_step() {
        let mut g = BlueGrid::default();
        let mut a = BlueConductor::endpoint();
        a.vcap = 100.0;
        a.last_tick = 1;
        g.add(1, a);
        let mut b = BlueConductor::endpoint();
        b.last_tick = 1;
        g.add(2, b);
        g.link(1, 0, 2, 0);

        g.tick(1);

        assert!(approx(g.nodes[&1].icap, -100.0));
        assert!(approx(g.nodes[&2].icap, 100.0));

        assert_eq!(g.nodes[&1].charge, 1000);
        assert_eq!(g.nodes[&2].charge, 0);

        for t in 2..7 {
            g.tick(t);
        }
        assert!(g.nodes[&1].vcap > 0.0 && g.nodes[&2].vcap > 0.0);
        assert_ne!(g.nodes[&1].flow, 0);
    }

    #[test]
    fn remove_drops_links() {
        let mut g = BlueGrid::default();
        g.add(1, BlueConductor::endpoint());
        g.add(2, BlueConductor::endpoint());
        g.link(1, 0, 2, 0);
        g.remove(2);
        g.iterate(1, 1);
        assert_eq!(g.nodes[&1].currents[0], 0.0);
    }
}
