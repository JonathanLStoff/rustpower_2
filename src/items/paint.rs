use crate::tubes::joins::PAINTS;
use crate::ItemStack;

pub const DRY_PAINT_BRUSH_ID: &str = "rustpower_2:dry_paint_brush";
pub const PAINT_BRUSH_ID: &str = "rustpower_2:paint_brush";
pub const EMPTY_PAINT_CAN_ID: &str = "rustpower_2:empty_paint_can";
pub const PAINT_CAN_ID: &str = "rustpower_2:paint_can";
pub const PAINT_MAX_USES: u16 = 15;

pub const DYE_COLORS: [&str; 16] = [
    "black",
    "red",
    "green",
    "brown",
    "blue",
    "purple",
    "cyan",
    "light_gray",
    "gray",
    "pink",
    "lime",
    "yellow",
    "light_blue",
    "magenta",
    "orange",
    "white",
];

pub fn color_name(color_idx: u8) -> &'static str {
    DYE_COLORS
        .get((color_idx as usize) % 16)
        .copied()
        .unwrap_or("white")
}

fn paint_in(item: &str, kind: &str) -> Option<&'static str> {
    let color = item.strip_prefix("rustpower_2:")?.strip_suffix(kind)?;
    let color = if color.is_empty() {
        "white"
    } else {
        color.strip_suffix('_').filter(|c| *c != "white")?
    };
    PAINTS.into_iter().find(|p| *p == color)
}

pub fn brush_paint(item: &str) -> Option<&'static str> {
    paint_in(item, "paint_brush")
}

pub fn can_paint(item: &str) -> Option<&'static str> {
    paint_in(item, "paint_can")
}

pub fn brush_id(color: &str) -> String {
    match color {
        "white" => PAINT_BRUSH_ID.to_string(),
        color => format!("rustpower_2:{color}_paint_brush"),
    }
}

pub fn can_id(color: &str) -> String {
    match color {
        "white" => PAINT_CAN_ID.to_string(),
        color => format!("rustpower_2:{color}_paint_can"),
    }
}

pub fn fill_paint_can(empty_can: &ItemStack, _dye_color_idx: u8) -> Option<ItemStack> {
    if empty_can.item_id != EMPTY_PAINT_CAN_ID {
        return None;
    }

    let mut can = ItemStack::new(PAINT_CAN_ID, 1);
    can.damage = 0;
    Some(can)
}

pub fn dip_paint_brush(can: &mut ItemStack, dry_brush: &ItemStack) -> Option<ItemStack> {
    let color = can_paint(&can.item_id)?;
    if dry_brush.item_id != DRY_PAINT_BRUSH_ID {
        return None;
    }

    can.damage += 1;
    if can.damage >= PAINT_MAX_USES {
        *can = ItemStack::new(EMPTY_PAINT_CAN_ID, 1);
    }

    Some(ItemStack::new(brush_id(color), 1))
}

pub fn use_paint_brush(brush: &mut ItemStack) -> bool {
    if brush_paint(&brush.item_id).is_none() {
        return false;
    }

    brush.damage += 1;
    if brush.damage >= PAINT_MAX_USES {
        *brush = ItemStack::new(DRY_PAINT_BRUSH_ID, 1);
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill_paint_can() {
        let empty = ItemStack::new(EMPTY_PAINT_CAN_ID, 1);
        let filled = fill_paint_can(&empty, 1).expect("fills can");
        assert_eq!(filled.item_id, PAINT_CAN_ID);
        assert_eq!(filled.damage, 0);
    }

    #[test]
    fn test_dip_brush_and_empty_can() {
        let mut can = ItemStack::new(PAINT_CAN_ID, 1);
        can.damage = 14;
        let dry = ItemStack::new(DRY_PAINT_BRUSH_ID, 1);

        let brush = dip_paint_brush(&mut can, &dry).expect("dips brush");
        assert_eq!(brush.item_id, PAINT_BRUSH_ID);
        assert_eq!(brush.damage, 0);

        assert_eq!(can.item_id, EMPTY_PAINT_CAN_ID);
    }

    #[test]
    fn a_can_colours_the_brush_it_fills() {
        let mut can = ItemStack::new("rustpower_2:light_blue_paint_can", 1);
        let dry = ItemStack::new(DRY_PAINT_BRUSH_ID, 1);
        let brush = dip_paint_brush(&mut can, &dry).expect("dips brush");
        assert_eq!(brush.item_id, "rustpower_2:light_blue_paint_brush");
        assert_eq!(can.damage, 1);
        assert_eq!(brush_paint(&brush.item_id), Some("light_blue"));
        assert_eq!(brush_paint(PAINT_BRUSH_ID), Some("white"));
        assert_eq!(brush_paint(DRY_PAINT_BRUSH_ID), None);
        assert_eq!(can_paint(EMPTY_PAINT_CAN_ID), None);
    }

    #[test]
    fn test_brush_wear_and_revert() {
        let mut brush = ItemStack::new(PAINT_BRUSH_ID, 1);
        brush.damage = 14;

        assert!(use_paint_brush(&mut brush));

        assert_eq!(brush.item_id, DRY_PAINT_BRUSH_ID);
    }
}
