use super::bridge;
use super::world::{facing, offset, opposite};
use crate::{Entity, Game};
use mod_api::{ClientHost, Compound, InteractionResult, ItemStack, PlayerRef};
use rp2::Direction;
use rp2::control::cpu::El02;
use rp2::control::panel;
use rp2::control::rig::{self, Device, Site};
use rp2::logic::Wire;
use rp2::machine::backplane::Backplane;
use rp2::machine::disk::FloppyDisk;
use std::collections::{HashMap, HashSet};

type Nbt = HashMap<String, String>;

const MAX_CABLES: usize = 1024;

const DISK: u32 = 0;

fn view(game: &Game, mut nbt: Nbt, disk: Option<&ItemStack>) -> Nbt {
    nbt.retain(|k, _| !k.starts_with("disk"));
    if let Some(stack) = disk {
        nbt.insert("disk".into(), game.item_id(stack.item()));
        nbt.extend(bridge::custom_data(stack));
    }
    nbt
}

fn split(before: &Nbt, after: Nbt) -> (Nbt, Option<Nbt>) {
    let (mut disk, own): (Nbt, Nbt) = after.into_iter().partition(|(k, _)| k.starts_with("disk"));
    disk.remove("disk");
    let written = disk.iter().any(|(k, v)| before.get(k) != Some(v));
    (own, written.then_some(disk))
}

fn write_disk(stack: &mut ItemStack, disk: &Nbt) {
    let label = disk.get("disk_label").map(String::as_str);
    bridge::set_custom_data(stack, disk, label);
}

fn load(game: &mut Game, pos: [i32; 3]) -> Option<Nbt> {
    let nbt = game.native_with_mod_block_entity(pos, |e| bridge::nbt(&e.nbt))?;
    let disk = game.item_slot(pos, DISK);
    Some(view(game, nbt, disk.as_ref()))
}

fn change(game: &mut Game, pos: [i32; 3], f: impl FnOnce(&mut Nbt)) {
    let Some(before) = load(game, pos) else {
        return;
    };
    let mut after = before.clone();
    f(&mut after);
    let (own, disk) = split(&before, after);
    game.native_with_mod_block_entity(pos, |e| {
        let old = bridge::nbt(&e.nbt);
        let mut new = old.clone();
        new.extend(own);
        bridge::write(&old, &new, &mut e.nbt);
    });
    if let (Some(disk), Some(mut stack)) = (disk, game.item_slot(pos, DISK)) {
        write_disk(&mut stack, &disk);
        game.set_item_slot(pos, DISK, Some(stack));
    }
}

fn own_view(game: &Game, e: &Entity) -> Nbt {
    let disk = e.items.first().and_then(Option::as_ref);
    view(game, bridge::nbt(&e.nbt), disk)
}

fn put(e: &mut Entity, before: &Nbt, after: Nbt) {
    let (own, disk) = split(before, after);
    let old = bridge::nbt(&e.nbt);
    let mut new = old.clone();
    new.extend(own);
    bridge::write(&old, &new, &mut e.nbt);
    if let (Some(disk), Some(Some(stack))) = (disk, e.items.first_mut()) {
        write_disk(stack, &disk);
    }
}

fn is_cable(block: &str) -> bool {
    block == "rustpower_2:ribbon_cable"
}

struct Around<'a, 'g> {
    game: &'a mut Game<'g>,
    pos: [i32; 3],

    back: Direction,
}

impl Around<'_, '_> {
    fn bank_pos(&self, bank: usize) -> [i32; 3] {
        (0..=bank).fold(self.pos, |at, _| offset(at, self.back))
    }
}

impl Site for Around<'_, '_> {
    fn backplane(&mut self, bank: usize) -> Option<Backplane> {
        let at = self.bank_pos(bank);
        match self.game.native_block(at).as_str() {
            "rustpower_2:backplane" => Some(Backplane::bare(0)),
            "rustpower_2:ram_module" => {
                let nbt = load(self.game, at);
                Some(Backplane::from_nbt_map(true, &nbt.unwrap_or_default()))
            }
            _ => None,
        }
    }

    fn device(&mut self, address: u8) -> Option<([i32; 3], Device)> {
        let mut seen = HashSet::from([self.pos]);
        let mut reached = vec![self.pos];
        let mut next = 0;
        while next < reached.len() {
            let from = reached[next];
            next += 1;
            for d in Direction::ALL {
                let at = offset(from, d);
                if !seen.insert(at) {
                    continue;
                }
                let block = self.game.native_block(at);
                if Device::is(&block) {
                    let nbt = load(self.game, at);
                    let device = Device::load(&block, &nbt.unwrap_or_default());
                    if let Some(device) = device.filter(|d| d.address() == address) {
                        return Some((at, device));
                    }
                } else if is_cable(&block) && reached.len() < MAX_CABLES {
                    reached.push(at);
                }
            }
        }
        None
    }
}

pub fn cpu(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = own_view(game, entity);
    let mut cpu = El02::load(&before);
    if cpu.running() {
        let back = opposite(facing(game, pos));
        let mut site = Around { game, pos, back };
        let changes = rig::tick(&mut cpu, &mut site);
        for (bank, backplane) in changes.banks {
            let at = site.bank_pos(bank);
            change(site.game, at, |nbt| nbt.extend(backplane.to_nbt_map()));
        }
        for (at, device) in changes.devices {
            change(site.game, at, |nbt| device.save(nbt));
        }
        if std::mem::take(&mut cpu.on_fire) {
            let above = offset(pos, Direction::Up);
            if super::world::is_air(&game.native_block(above)) {
                super::world::set(game, above, "minecraft:fire");
            }
        }
        let mut after = before.clone();
        cpu.save(&mut after);
        put(entity, &before, after);
    }
    let data = panel::cpu_data(&cpu);
    if entity.data != data {
        entity.data = data;
    }
}

const TEXT: &str = "fb";

pub fn sent(entity: &Entity) -> Option<Compound> {
    let mut tag = Compound::default();
    tag.insert(TEXT.into(), entity.nbt.get(&TEXT.into())?.clone());
    Some(tag)
}

pub fn text(host: &dyn ClientHost, pos: Option<[i32; 3]>) -> Vec<i32> {
    let read = || {
        let level = host.client_session().client_level()?;
        let nbt = host.block_entity(level, pos?)?.data(host)?;
        Some(panel::cells(bridge::nbt(&nbt).get(TEXT)?))
    };
    read().unwrap_or_default()
}

pub fn device(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {
    let before = own_view(game, entity);
    let Some(mut device) = Device::load(entity.id(), &before) else {
        return;
    };
    match &mut device {
        Device::Display(d) => {
            d.tick();
        }
        Device::Disk(d) => {
            d.tick_self();
        }
        Device::Io(io) => {
            io.tick_step();
            let lines = bundled(game, pos);
            io.sample_inputs(|n| lines >> n & 1 != 0);
        }
        Device::Computer(_) | Device::Sortron(_) => {}
    }
    let mut after = before.clone();
    device.save(&mut after);
    if before.get(TEXT) != after.get(TEXT) {
        game.sync(pos);
    }
    put(entity, &before, after);
    let bus_view = before.get("view").is_some_and(|v| v == "bus");
    let mut data = panel::device_data(&device, bus_view);

    data.truncate(panel::DISPLAY_HEAD);
    if entity.data != data {
        entity.data = data;
    }
}

pub fn drives(block: &str) -> bool {
    matches!(
        block,
        "rustpower_2:io_expander" | "rustpower_2:bus_transceiver"
    )
}

pub fn output(game: &mut Game, pos: [i32; 3], d: Direction) -> u16 {
    if game.native_block(pos) == "rustpower_2:bus_transceiver" {
        return super::gates::transceiver(game, pos, d);
    }
    let nbt = game.native_with_mod_block_entity(pos, |e| bridge::nbt(&e.nbt));
    nbt.and_then(|n| n.get("wb")?.parse().ok()).unwrap_or(0)
}

pub fn bundled(game: &mut Game, pos: [i32; 3]) -> u16 {
    bundled_at(game, pos, &Direction::ALL)
}

pub fn bundled_at(game: &mut Game, pos: [i32; 3], sides: &[Direction]) -> u16 {
    let mut seen = HashSet::from([pos]);
    let mut reached = vec![(pos, Wire::Cable(None))];
    let mut next = 0;
    let mut lines = 0;
    while next < reached.len() {
        let (from, cable) = reached[next];
        next += 1;
        let around = if from == pos { sides } else { &Direction::ALL };
        for &d in around {
            let at = offset(from, d);
            let block = game.native_block(at);
            if drives(&block) && from != pos && at != pos {
                lines |= output(game, at, opposite(d));
            }
            match Wire::of(&block, || game.native_block_property(at, "color")) {
                Some(Wire::Insulated(color)) => {
                    let on = game.native_block_property(at, "powered");
                    lines |= u16::from(on.as_deref() == Some("true")) << color;
                }

                Some(to @ Wire::Cable(_))
                    if cable.joins(to) && reached.len() < MAX_CABLES && seen.insert(at) =>
                {
                    reached.push((at, to));
                }
                _ => {}
            }
        }
    }
    lines
}

pub fn address(game: &mut Game, pos: [i32; 3], player: PlayerRef) -> bool {
    let block = game.native_block(pos);
    if !Device::is(&block) || block == "rustpower_2:cpu" {
        return false;
    }
    change(game, pos, |nbt| {
        nbt.insert("view".into(), "bus".into());
    });
    game.open_menu(pos, player)
}

pub fn click(
    game: &mut Game,
    pos: [i32; 3],
    player: PlayerRef,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let block = game.native_block(pos);
    match block.as_str() {
        "rustpower_2:disk_drive" => {
            return drive(game, pos, held).then_some(InteractionResult::Success);
        }

        "rustpower_2:io_expander" | "rustpower_2:sortron" => return Some(InteractionResult::Pass),
        _ => {}
    }
    if Device::is(&block) {
        change(game, pos, |nbt| {
            if let Some(view) = nbt.get_mut("view") {
                *view = "screen".into();
            }
        });
    }
    game.open_menu(pos, player)
        .then_some(InteractionResult::Success)
}

fn drive(game: &mut Game, pos: [i32; 3], held: Option<&ItemStack>) -> bool {
    let inside = game.item_slot(pos, DISK);
    let Some(out) = inside else {
        let disk = held.filter(|s| FloppyDisk::from_item_id(&game.item_id(s.item())).is_some());
        let Some(mut disk) = disk.cloned() else {
            return false;
        };
        return disk.set_count(1).is_ok()
            && game.set_item_slot(pos, DISK, Some(disk))
            && game.consume_held();
    };
    let busy = load(game, pos).is_some_and(|n| n.get("act").is_some_and(|v| v == "1"));
    if busy || !game.set_item_slot(pos, DISK, None) {
        return false;
    }
    let front = offset(pos, facing(game, pos));
    let _ = game.level.pop_resource(game.host, front, out);
    true
}
