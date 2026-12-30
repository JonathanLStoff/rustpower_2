use super::world::{offset, opposite};
use rp2::Direction;
use rp2::fluid::{liquid, pipes};
use rp2::render::engine_parts;
use rp2::render::moving::{self, Quad, Spin};
use rp2::tubes::joins::named;

use crate::{Entity, Game};
use mod_api::{BlockEntityDrawContext, Compound as Nbt, Direction as Face, Tag};

type Draw<'a> = dyn BlockEntityDrawContext + 'a;

const PIPE: &str = "rustpower_2:pipe";
pub const PUMP: &str = "rustpower_2:pump";
pub const ENGINE: &str = "rustpower_2:blulectric_engine";
pub const TURBINE: &str = "rustpower_2:wind_turbine";
const BLADES: &str = "rustpower_2:block/vawt";
const FLANGE: &str = "rustpower_2:block/machine1_027";

const FLANGES: &str = "flanges";

const JOINED: &str = "joined";
const LIQUID: &str = "liquid";

const SINCE: &str = "since";

const BEAT: &str = "beat";

const SPIN: [&str; 3] = ["phase", "phase_at", "rate"];

const ROTOR: &str = "wmt";

fn number(nbt: &Nbt, key: &str) -> Option<i64> {
    match nbt.get(&key.into()) {
        Some(Tag::Long(n)) => Some(*n),
        Some(Tag::Int(n)) => Some(i64::from(*n)),
        _ => None,
    }
}

pub fn join(game: &mut Game, pos: [i32; 3]) {
    if game.native_block(pos) != PIPE {
        return;
    }
    for d in Direction::ALL {
        let next = offset(pos, d);
        let block = game.native_block(next);
        let front = game.native_block_property(next, "facing");
        let joined = match pipes::joins(&block, opposite(d), front.as_deref()) {
            Some(joined) => joined,
            None => super::liquids::fluids_at(game, next, opposite(d)),
        };
        let joined = if joined { "true" } else { "false" };
        if game.native_block_property(pos, named(d)).as_deref() != Some(joined) {
            game.native_set_block_property(pos, named(d), joined);
        }
    }
}

pub fn shape(
    to: Face,
    other: &str,
    own: impl Fn(&str) -> Option<String>,
    theirs: impl Fn(&str) -> Option<String>,
) -> Option<(&'static str, &'static str)> {
    let to = super::tubes::toward(to)?;
    let joined = match pipes::joins(other, opposite(to), theirs("facing").as_deref()) {
        Some(joined) => joined,
        None if other != "minecraft:air" && own(named(to)).as_deref() == Some("true") => true,
        None => return None,
    };
    Some((named(to), if joined { "true" } else { "false" }))
}

fn joined(game: &Game, pos: [i32; 3]) -> u8 {
    let on = |d| game.native_block_property(pos, named(d)).as_deref() == Some("true");
    let sides = Direction::ALL.into_iter().enumerate();
    sides.fold(0, |all, (i, d)| all | u8::from(on(d)) << i)
}

pub fn pipe(game: &mut Game, pos: [i32; 3], entity: &mut Entity) {

    if game.game_time() % 20 == 0 || number(&entity.nbt, FLANGES).is_none() {
        join(game, pos);
    }
    let flanges = moving::flanges(joined(game, pos), |i| {
        let next = offset(pos, Direction::ALL[i]);
        let block = game.native_block(next);
        let theirs = if block == PIPE { joined(game, next) } else { 0 };
        pipes::has_flange(&block, theirs)
    });
    let sides = joined(game, pos);
    let open: Vec<Direction> = Direction::ALL
        .into_iter()
        .enumerate()
        .filter(|&(i, _)| sides >> i & 1 != 0)
        .map(|(_, d)| d)
        .collect();
    let liquid = super::liquids::pipe(game, pos, entity, &open);
    let mut changed = false;
    for (key, value) in [
        (FLANGES, i32::from(flanges)),
        (JOINED, i32::from(sides)),
        (LIQUID, liquid),
    ] {
        if number(&entity.nbt, key) != Some(i64::from(value)) {
            entity.nbt.insert(key.into(), Tag::Int(value));
            changed = true;
        }
    }
    if changed {
        game.sync(pos);
    }
}

pub fn pump(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    charged: bool,
    stroke: Option<u8>,
) {
    let yes = |on: bool| if on { "true" } else { "false" };
    game.native_set_block_property(pos, "charged", yes(charged));
    game.native_set_block_property(pos, "active", yes(stroke.is_some()));
    let running = number(&entity.nbt, SINCE).is_some_and(|at| at >= 0);
    if running != stroke.is_some() {
        let since = stroke.map_or(-1, |tick| game.game_time() - i64::from(tick));
        entity.nbt.insert(SINCE.into(), Tag::Long(since));
        game.sync(pos);
    }
}

fn spinning(nbt: &Nbt) -> Spin {
    let [phase, at, rate] = SPIN.map(|key| number(nbt, key).unwrap_or(0));
    Spin { phase, at, rate }
}

pub fn spin(game: &mut Game, pos: [i32; 3], entity: &mut Entity, speed: i32, brakes: bool) {
    let Some(spin) = spinning(&entity.nbt).changed(game.game_time(), speed, brakes) else {
        return;
    };
    for (key, value) in SPIN.into_iter().zip([spin.phase, spin.at, spin.rate]) {
        entity.nbt.insert(key.into(), Tag::Long(value));
    }
    game.sync(pos);
}

pub fn engine(
    game: &mut Game,
    pos: [i32; 3],
    entity: &mut Entity,
    charged: bool,
    stroke: Option<(u8, u8)>,
) {
    let yes = |on: bool| if on { "true" } else { "false" };
    game.native_set_block_property(pos, "charged", yes(charged));
    game.native_set_block_property(pos, "active", yes(stroke.is_some()));
    let now = game.game_time();
    let was = number(&entity.nbt, SINCE).filter(|&at| at >= 0);
    let beat = number(&entity.nbt, BEAT).unwrap_or(0);

    let same = match (was, stroke) {
        (None, None) => true,
        (Some(at), Some((tick, speed))) => {
            let whole = i64::from(speed).max(1) * 2;
            beat == i64::from(speed) && (now - at - i64::from(tick)).rem_euclid(whole) == 0
        }
        _ => false,
    };
    if !same {
        let (tick, speed) = stroke.unwrap_or_default();
        let since = stroke.map_or(-1, |_| now - i64::from(tick));
        entity.nbt.insert(SINCE.into(), Tag::Long(since));
        entity.nbt.insert(BEAT.into(), Tag::Int(i32::from(speed)));
        game.sync(pos);
    }
}

pub fn sent(entity: &Entity) -> Option<Nbt> {
    let keys: &[&str] = match entity.id() {
        PIPE => &[FLANGES, JOINED, LIQUID],
        PUMP => &[SINCE],
        ENGINE => &[SINCE, BEAT],
        TURBINE => &[ROTOR, SPIN[0], SPIN[1], SPIN[2]],
        _ => return None,
    };
    let mut tag = Nbt::default();
    for &key in keys {
        if let Some(value) = entity.nbt.get(&key.into()) {
            tag.insert(key.into(), value.clone());
        }
    }
    Some(tag)
}

fn rotor(entity: &Entity) -> u8 {
    match entity.nbt.get(&ROTOR.into()) {
        Some(Tag::String(s)) => String::from_utf16_lossy(&s.0).parse().unwrap_or(0),
        _ => 0,
    }
}

pub fn reach(entity: &Entity, front: &str) -> Option<[f32; 6]> {
    let turbine = entity.id() == TURBINE;
    turbine
        .then(|| moving::reach(rotor(entity), front))
        .flatten()
}

pub fn draw(entity: &Entity, front: &str, draw: &mut Draw<'_>) {
    const PLAIN: u32 = 0x00FF_FFFF;
    let show = |draw: &mut Draw<'_>, sprite: &str, (corners, uv): Quad, dye: u32| {
        draw.quad(sprite, corners, uv, dye);
    };
    match entity.id() {
        PIPE => {
            let seen = |key| number(&entity.nbt, key).unwrap_or(0);
            let (kind, level) = liquid::seen(seen(LIQUID) as i32);
            if let Some((sprite, tint)) = liquid::sprite(kind) {
                for quad in liquid::inside(seen(JOINED) as u8, level) {
                    show(draw, sprite, quad, tint);
                }
            }
            let flanges = seen(FLANGES);
            for (i, d) in Direction::ALL.into_iter().enumerate() {
                if flanges >> i & 1 != 0 {
                    for quad in moving::flange(d) {
                        show(draw, FLANGE, quad, PLAIN);
                    }
                }
            }
        }
        PUMP => {
            let Some(since) = number(&entity.nbt, SINCE).filter(|&at| at >= 0) else {
                return;
            };
            let age = (draw.game_time() - since) as f32 + draw.partial();
            draw.push();
            let (axis, turn) = moving::turn(front);
            draw.rotate_about(axis, turn, [0.5; 3]);
            draw.translate([0.0, 0.0, -moving::slide(age)]);
            for (plate, quad) in moving::pump_slide() {
                let sprite = if plate { moving::PLATE } else { moving::EDGE };
                show(draw, sprite, quad, PLAIN);
            }
            draw.pop();
        }
        ENGINE => {
            let since = number(&entity.nbt, SINCE).filter(|&at| at >= 0);
            let age = since.map_or(0.0, |at| (draw.game_time() - at) as f32 + draw.partial());
            let beat = since.and(number(&entity.nbt, BEAT)).unwrap_or(0);
            let (lift, turned) = moving::engine(age, beat as f32);
            draw.push();
            let (axis, turn) = match front {
                "down" => ([1.0, 0.0, 0.0], 180.0),
                _ => moving::lay(front),
            };
            draw.rotate_about(axis, turn, [0.5; 3]);
            for (quad, sprite) in moving::engine_part(&engine_parts::PLATE, [0.0, lift, 0.0]) {
                show(draw, &sprite, quad, PLAIN);
            }
            draw.rotate_about([0.0, 1.0, 0.0], turned, [0.5; 3]);
            for (quad, sprite) in moving::engine_part(&engine_parts::GEAR, [0.5, 0.34375, 0.5]) {
                show(draw, &sprite, quad, PLAIN);
            }
            draw.pop();
        }
        TURBINE => {
            let kind = rotor(entity);
            let turned = spinning(&entity.nbt).degrees(draw.game_time(), draw.partial());

            let turned = if kind == 1 { -turned } else { turned };

            let light = draw.light() & 0xFF00 | 0xF0;
            draw.set_light(light);
            draw.push();
            let (axis, turn) = moving::lay(front);
            draw.rotate_about(axis, turn, [0.5; 3]);
            draw.rotate_about([0.0, 1.0, 0.0], turned, [0.5; 3]);
            for (quad, dye) in moving::rotor(kind) {
                show(draw, BLADES, quad, dye);
            }
            draw.pop();
        }
        _ => {}
    }
}
