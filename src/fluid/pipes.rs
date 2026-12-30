use crate::tubes::joins::named;
use crate::Direction;

pub fn joins(other: &str, side: Direction, facing: Option<&str>) -> Option<bool> {
    let name = other.strip_prefix("rustpower_2:")?;
    let at = |d: Direction| facing == Some(named(d));
    Some(match name {
        "pipe" => true,
        "grate" => at(side),
        "pump" => at(side) || at(side.opposite()),
        _ => false,
    })
}

pub fn has_flange(other: &str, joined: u8) -> bool {
    match other {
        "rustpower_2:grate" | "rustpower_2:pump" => true,
        "rustpower_2:pipe" => crate::render::moving::flanges(joined, |_| false) != 0,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pipe_joins_only_openings() {
        use Direction::*;
        assert_eq!(joins("minecraft:stone", Up, None), None);
        assert_eq!(joins("rustpower_2:pipe", Up, None), Some(true));
        assert_eq!(joins("rustpower_2:grate", Up, Some("up")), Some(true));
        assert_eq!(joins("rustpower_2:grate", Down, Some("up")), Some(false));
        for (side, joined) in [(North, true), (South, true), (East, false), (Up, false)] {
            assert_eq!(joins("rustpower_2:pump", side, Some("north")), Some(joined));
        }
        assert_eq!(joins("rustpower_2:frame", Up, None), Some(false));
    }

    #[test]
    fn a_bent_pipe_has_flanges() {
        assert!(has_flange("rustpower_2:pipe", 0b101));
        assert!(!has_flange("rustpower_2:pipe", 0b11));
        assert!(has_flange("rustpower_2:pump", 0));
        assert!(!has_flange("rustpower_2:frame", 0b101));
    }
}
