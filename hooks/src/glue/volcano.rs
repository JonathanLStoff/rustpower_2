use mod_api::*;
use rp2::r#gen::{Part, REACH, Volcano};

struct BasaltVolcano {
    basalt: BlockKey,
    lava: BlockKey,
}

impl FeatureType for BasaltVolcano {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        [x, _, z]: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(ground) = context.height(HeightmapType::OceanFloorWg, x, z) else {
            return Ok(false);
        };
        let volcano = Volcano::new(ground, &mut |n| context.random().next_int_bound(n));
        let basalt = context.state(self.basalt);
        let lava = context.state(self.lava);
        for dx in -REACH..=REACH {
            for dz in -REACH..=REACH {
                let (at_x, at_z) = (x + dx, z + dz);
                let Some(floor) = context.height(HeightmapType::OceanFloorWg, at_x, at_z) else {
                    continue;
                };
                let rough = context.random().next_int_bound(2);
                for (rows, part) in volcano.column(dx, dz, floor, rough) {
                    let state = match part {
                        Part::Basalt => basalt,
                        Part::Lava => lava,
                    };
                    for y in rows {
                        context.set_block([at_x, y, at_z], state, BlockUpdateFlags::CLIENTS);
                    }
                }
            }
        }
        Ok(true)
    }
}

pub fn register(r: &mut dyn Registrar) {
    let kind = BasaltVolcano {
        basalt: r.block_key("rustpower_2:basalt"),
        lava: r.block_key("minecraft:lava"),
    };
    r.register_feature_type("basalt_volcano", Vec::new(), kind);
}
