use super::gates::input;
use super::world::{facing, offset, opposite};
use rp2;
use rp2::Direction;
use rp2::logic::{self, Wire};
use rp2::tubes::joins;
use std::cell::RefCell;
use std::collections::HashSet;

use crate::Game;

const MAX_WIRES: usize = 1024;

type Node = ([i32; 3], u8);

const LINE: u8 = 16;

const ALONG: u8 = logic::BACK | logic::FRONT;
const ACROSS: u8 = logic::LEFT | logic::RIGHT;

fn wire(game: &Game, pos: [i32; 3], block: &str) -> Option<Wire> {
    Wire::of(block, || game.native_block_property(pos, "color"))
}

fn line((_, lane): Node) -> Option<u8> {
    (lane >= LINE).then(|| lane - LINE)
}

fn run_at(
    game: &Game,
    from: Node,
    kind: Wire,
    pos: [i32; 3],
    block: &str,
    face: Direction,
) -> Result<Option<Node>, ()> {
    if let Some(next) = wire(game, pos, block) {
        let lane = kind.passes(line(from), next);
        return Ok(lane.map(|l| (pos, l.map_or(0, |l| LINE + l))));
    }
    if !logic::kind(block).is_some_and(logic::is_cell) {
        return Err(());
    }
    if !kind.joins(Wire::Bare) {
        return Ok(None);
    }
    let side = logic::side(facing(game, pos), face);
    let lane = [ALONG, ACROSS].into_iter().find(|lane| lane & side != 0);
    Ok(lane.map(|lane| (pos, lane)))
}

fn is_on(game: &Game, (pos, lane): Node) -> bool {
    let (key, on) = if lane == ACROSS {
        ("sides", "5")
    } else {
        ("powered", "true")
    };
    game.native_block_property(pos, key).as_deref() == Some(on)
}

thread_local! {

    static SOLVED: RefCell<(i64, HashSet<Node>)> = RefCell::new((-1, HashSet::new()));
}

pub fn tick(game: &mut Game, pos: [i32; 3]) {
    let block = game.native_block(pos);
    let kind = wire(game, pos, &block);
    if let Some(kind @ (Wire::Insulated(_) | Wire::Cable(_))) = kind {
        part(game, pos, kind);
    }
    if matches!(kind, Some(Wire::Cable(_))) {

    } else if kind.is_some() {
        solve(game, (pos, 0));
    } else {
        solve(game, (pos, ALONG));
        solve(game, (pos, ACROSS));
    }
}

fn part(game: &mut Game, pos: [i32; 3], kind: Wire) {
    for d in Direction::ALL {
        let side = joins::named(d);
        if game.native_block_property(pos, side).as_deref() != Some("true") {
            continue;
        }
        let next = offset(pos, d);
        let other = wire(game, next, &game.native_block(next));
        if other.is_some_and(|other| !kind.joins(other)) {
            game.native_set_block_property(pos, side, "false");
        }
    }
}

pub fn shape(
    block: &str,
    own: impl Fn(&str) -> Option<String>,
    to: Direction,
    other: &str,
    theirs: impl Fn(&str) -> Option<String>,
) -> Option<(&'static str, &'static str)> {
    if other == "rustpower_2:transformer" && block.contains("blutricity") {

        let end = if block == "rustpower_2:wire_blutricity_insulated" {
            to
        } else {
            opposite(to)
        };
        let meets = theirs("facing").as_deref() == Some(joins::named(end));
        return (!meets).then_some((joins::named(to), "false"));
    }
    let mine = Wire::of(block, || own("color"))?;
    let other = Wire::of(other, || theirs("color"))?;
    (!mine.joins(other)).then_some((joins::named(to), "false"))
}

fn source(game: &Game, pos: [i32; 3], d: Direction) -> bool {
    let (level, host) = (game.level, &*game.host);
    if level.is_redstone_conductor(host, pos) != Some(true) {
        return game.signal(pos, d);
    }
    if level.direct_signal_to(host, pos).unwrap_or(0) == 0 {

        return game.signal(pos, d);
    }
    Direction::ALL.into_iter().any(|e| {
        let from = offset(pos, e);
        let block = game.native_block(from);
        block != "minecraft:redstone_wire"
            && wire(game, from, &block).is_none()
            && !logic::kind(&block).is_some_and(logic::is_cell)
            && level
                .direct_signal(host, from, rekkit_hooks::game::face(e))
                .is_some_and(|power| power > 0)
    })
}

fn solve(game: &mut Game, start: Node) {
    let now = game.game_time();
    let fresh = SOLVED.with_borrow_mut(|(tick, seen)| {
        if *tick != now {
            *tick = now;
            seen.clear();
        }
        !seen.contains(&start)
    });
    if !fresh {
        return;
    }
    let mut run = vec![start];
    let mut seen = HashSet::from([start]);

    let mut hard = false;
    let mut dust = Vec::new();
    let mut next_index = 0;
    while next_index < run.len() {
        let (at, lane) = run[next_index];
        next_index += 1;

        hard |= lane == ACROSS && game.native_block_property(at, "lit").as_deref() == Some("true");
        let back = matches!(lane, ALONG | ACROSS).then(|| facing(game, at));
        let kind = wire(game, at, &game.native_block(at)).unwrap_or(Wire::Bare);

        let takes = match kind {
            Wire::Bare => None,
            Wire::Insulated(color) => Some(color),
            Wire::Cable(_) => line((at, lane)),
        };
        for d in Direction::ALL {
            if back.is_some_and(|back| logic::side(back, d) & lane == 0) {
                continue;
            }
            let next = offset(at, d);
            let block = game.native_block(next);
            match run_at(game, (at, lane), kind, next, &block, opposite(d)) {
                Ok(Some(node)) => {
                    if seen.len() < MAX_WIRES && seen.insert(node) {
                        run.push(node);
                    }
                }
                Ok(None) => {}
                Err(()) if super::computer::drives(&block) => {
                    let lines = super::computer::output(game, next, opposite(d));
                    hard |= takes.is_some_and(|n| lines >> n & 1 != 0);
                }

                Err(()) if lane >= LINE => {}
                Err(()) if block == "minecraft:redstone_wire" => dust.push((at, d)),
                Err(()) => hard = hard || source(game, next, d),
            }
        }
    }
    SOLVED.with_borrow_mut(|(_, done)| done.extend(seen));
    let was = is_on(game, start);
    let mut powered = hard || dust.iter().any(|&(at, d)| input(game, at, d));

    if was && powered && !hard {
        show(game, &run, false);
        powered = dust.iter().any(|&(at, d)| input(game, at, d));
    }
    show(game, &run, powered);
}

fn show(game: &mut Game, run: &[Node], powered: bool) {
    let changed: Vec<Node> = run
        .iter()
        .copied()

        .filter(|&node| line(node).is_none() && is_on(game, node) != powered)
        .collect();
    for &(at, lane) in &changed {
        let (key, value) = match (lane == ACROSS, powered) {
            (true, true) => ("sides", "5"),
            (true, false) => ("sides", "0"),
            (false, true) => ("powered", "true"),
            (false, false) => ("powered", "false"),
        };
        game.native_set_block_property(at, key, value);
    }
    for (at, _) in changed {
        game.native_update_signal_neighbors(at);
    }
}
