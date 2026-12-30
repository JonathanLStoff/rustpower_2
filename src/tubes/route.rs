use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};
use std::hash::Hash;

const MAX_TUBES: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Beyond {

    Takes(u32),

    Tube(u32),
}

pub fn sides(mask: u8) -> impl Iterator<Item = u8> {
    (0..6).filter(move |n| mask & (1 << n) != 0)
}

pub fn find<P: Copy + Eq + Hash>(
    from: P,
    out_of: u8,
    first: u8,
    mut look: impl FnMut(P, u8) -> Option<(P, Beyond)>,
) -> Option<u8> {
    struct Found<P> {
        at: P,

        start: u8,

        side: u8,
        solved: bool,
    }
    let mut found: Vec<Found<P>> = Vec::new();

    let mut queue = BinaryHeap::new();
    let mut seen = HashSet::new();
    let mut add = |queue: &mut BinaryHeap<_>, found: &mut Vec<_>, at, n: u8, start, cost: u64| {
        let Some((next, beyond)) = look(at, n) else {
            return;
        };
        let (solved, more) = match beyond {
            Beyond::Takes(more) => (true, more),
            Beyond::Tube(more) => (false, more),
        };
        if solved || seen.insert(next) {
            queue.push(Reverse((cost + u64::from(more), found.len())));
            found.push(Found {
                at: next,
                start,
                side: n ^ 1,
                solved,
            });
        }
    };
    for n in sides(out_of) {
        add(&mut queue, &mut found, from, n, n, u64::from(n != first));
    }
    let mut tubes = 0;
    while let Some(Reverse((cost, i))) = queue.pop() {
        let Found {
            at,
            start,
            side,
            solved,
        } = found[i];
        if solved {
            return Some(start);
        }
        tubes += 1;
        if tubes > MAX_TUBES {
            return None;
        }
        for n in sides(63 & !(1 << side)) {
            add(&mut queue, &mut found, at, n, start, cost + 2);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    type At = (i32, i32);

    fn search(map: &[&str], from: At, out_of: u8, first: u8) -> Option<u8> {
        let cells: HashMap<At, char> = (0..)
            .zip(map)
            .flat_map(|(y, row)| (0..).zip(row.chars()).map(move |(x, c)| ((x, y), c)))
            .collect();
        find(from, out_of, first, |(x, y), n| {
            let next = match n {
                2 => (x, y - 1),
                3 => (x, y + 1),
                4 => (x - 1, y),
                5 => (x + 1, y),
                _ => return None,
            };
            let beyond = match cells.get(&next)? {
                't' => Beyond::Tube(0),
                'r' => Beyond::Tube(1_000_000),
                'C' => Beyond::Takes(0),
                _ => return None,
            };
            Some((next, beyond))
        })
    }

    #[test]
    fn the_closest_taker_wins() {
        assert_eq!(search(&["CtttC"], (1, 0), 0b110000, 5), Some(4));
        assert_eq!(search(&["CttttC"], (3, 0), 0b110000, 4), Some(5));
        assert_eq!(search(&["tttt"], (1, 0), 0b110000, 4), None);
    }

    #[test]
    fn equals_are_chosen_by_the_side_whose_turn_it_is() {
        assert_eq!(search(&["CtttC"], (2, 0), 0b110000, 4), Some(4));
        assert_eq!(search(&["CtttC"], (2, 0), 0b110000, 5), Some(5));
    }

    #[test]
    fn a_restrictor_comes_last_but_does_come() {
        let map = ["CrtttttttC"];
        assert_eq!(search(&map, (2, 0), 0b110000, 4), Some(5));
        assert_eq!(search(&["Crttt"], (2, 0), 0b110000, 5), Some(4));
    }

    #[test]
    fn a_ring_ends() {
        assert_eq!(search(&["ttt", "t t", "ttt"], (0, 0), 0b101000, 3), None);
        let map = ["ttt", "t t", "tttC"];
        assert_eq!(search(&map, (0, 0), 0b101000, 3), Some(3));
    }
}
