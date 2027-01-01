pub const REACH: i32 = 15;
pub const CONDUIT_DEPTH: i32 = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Basalt,
    Lava,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volcano {
    pub ground: i32,
    pub height: i32,
}

impl Volcano {
    pub fn new(ground: i32, roll: &mut dyn FnMut(i32) -> i32) -> Self {
        Self {
            ground,
            height: 12 + roll(9),
        }
    }

    pub fn peak(self) -> i32 {
        self.ground + self.height
    }

    fn slope_top(self, squared: i32, rough: i32) -> i32 {
        let away = f64::from(squared).sqrt();
        let fall = away * f64::from(self.height) / f64::from(REACH - 1);
        self.peak() + 2 - fall.round() as i32 - rough
    }

    pub fn column(
        self,
        dx: i32,
        dz: i32,
        floor: i32,
        rough: i32,
    ) -> Vec<(std::ops::RangeInclusive<i32>, Part)> {
        let squared = dx * dx + dz * dz;
        let deep = self.ground - CONDUIT_DEPTH;
        if squared <= 2 {
            return vec![(deep - 1..=deep - 1, Part::Basalt), (deep..=self.peak() - 1, Part::Lava)];
        }
        if squared <= 8 {
            return vec![(deep..=self.peak(), Part::Basalt)];
        }
        let top = self.slope_top(squared, rough);
        if squared > REACH * REACH || top <= floor {
            return Vec::new();
        }
        vec![(floor - 2..=top, Part::Basalt)]
    }
}
