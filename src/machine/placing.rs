const SIDES: [&str; 4] = ["south", "west", "north", "east"];

pub fn facing(block: &str, pos: [i32; 3], feet: [f64; 3], yaw: f32) -> [&'static str; 2] {
    let look = ((yaw / 90.0).round() as i32).rem_euclid(4) as usize;
    let (away, toward) = (SIDES[look], SIDES[(look + 2) % 4]);

    let near = |i: usize| (feet[i] - f64::from(pos[i])).abs() < 2.0;
    let eyes = feet[1] + 1.82 - f64::from(pos[1]);
    let steep = match (near(0) && near(2), eyes) {
        (true, e) if e > 2.0 => Some(("down", "up")),
        (true, e) if e < 0.0 => Some(("up", "down")),
        _ => None,
    };
    match block.strip_prefix("rustpower_2:").unwrap_or(block) {

        "pump" => [SIDES[(look + 3) % 4]; 2],

        "transformer" => [away; 2],

        "grate" | "accelerator" => [steep.map_or(away, |s| s.0), away],
        _ => [steep.map_or(toward, |s| s.1), toward],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: [i32; 3] = [0, 64, 0];

    #[test]
    fn a_machine_looks_back_at_the_player() {
        let far = [0.5, 64.0, -3.0];
        assert_eq!(facing("rustpower_2:deployer", AT, far, 0.0)[0], "north");
        assert_eq!(facing("rustpower_2:deployer", AT, far, 90.0)[0], "east");
        assert_eq!(facing("rustpower_2:deployer", AT, far, -90.0)[0], "west");

        let close = [0.5, 64.0, -0.6];
        assert_eq!(facing("rustpower_2:deployer", AT, close, 0.0)[0], "north");
    }

    #[test]
    fn one_above_or_below_turns_it() {
        let (above, below) = ([0.5, 65.0, 0.5], [0.5, 61.0, 0.5]);
        assert_eq!(facing("rustpower_2:deployer", AT, above, 0.0)[0], "up");
        assert_eq!(facing("rustpower_2:deployer", AT, below, 0.0)[0], "down");
        assert_eq!(facing("rustpower_2:grate", AT, above, 0.0)[0], "down");

        assert_eq!(facing("rustpower_2:cpu", AT, above, 0.0)[1], "north");
        let aside = [2.5, 65.0, 0.5];
        assert_eq!(facing("rustpower_2:deployer", AT, aside, 0.0)[0], "north");
    }

    #[test]
    fn some_go_their_own_way() {
        let far = [0.5, 64.0, -3.0];
        assert_eq!(facing("rustpower_2:grate", AT, far, 0.0), ["south"; 2]);
        assert_eq!(
            facing("rustpower_2:transformer", AT, far, 0.0),
            ["south"; 2]
        );

        assert_eq!(facing("rustpower_2:pump", AT, far, 0.0), ["east"; 2]);
        assert_eq!(facing("rustpower_2:pump", AT, far, 180.0), ["west"; 2]);
    }
}
