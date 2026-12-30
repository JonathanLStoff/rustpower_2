use std::collections::{HashMap, HashSet};
use std::sync::{LazyLock, Mutex};

use crate::Game;
use mod_api::{
    AttackEntityEvent, LivingDamagePostEvent, LivingDeathEvent, LivingIncomingDamageEvent,
    ServerHost,
};
use rp2::items::enchantments::{VORPAL_ID, vorpal_decapitates, vorpal_head_drop};

static HEALTH: LazyLock<Mutex<HashMap<u32, f32>>> = LazyLock::new(Default::default);

static BLOWS: LazyLock<Mutex<HashMap<u32, (u32, f32)>>> = LazyLock::new(Default::default);

static HEADS: LazyLock<Mutex<HashSet<u32>>> = LazyLock::new(Default::default);

pub fn attacked(host: &mut dyn ServerHost, event: &AttackEntityEvent<'_>) {
    let health = u32::try_from(event.entity)
        .ok()
        .and_then(|id| host.entity(id).map(|e| (id, e)))
        .and_then(|(id, e)| host.living(e).and_then(|l| l.health(host)).map(|h| (id, h)));
    if let (Some((id, health)), Ok(mut map)) = (health, HEALTH.lock()) {
        map.insert(id, health);
    }
}

pub fn blow(event: &LivingIncomingDamageEvent<'_>) {
    let id = event.entity as u32;
    let level = event
        .weapon
        .filter(|_| event.source.damage_type == "minecraft:player_attack")
        .map_or(0, |w| {
            w.enchantments()
                .iter()
                .find(|(id, _)| id == VORPAL_ID)
                .map_or(0, |(_, level)| *level)
        });
    let before = HEALTH.lock().ok().and_then(|mut map| map.remove(&id));
    if let Ok(mut blows) = BLOWS.lock() {
        match before.filter(|_| level > 0) {
            Some(health) => {
                blows.insert(id, (level, health));
            }
            None => {
                blows.remove(&id);
            }
        }
    }
}

pub fn hit(event: &LivingDamagePostEvent<'_>) {
    let id = event.entity as u32;
    let blow = BLOWS.lock().ok().and_then(|mut blows| blows.remove(&id));
    let decapitates = blow.is_some_and(|(level, before)| {

        vorpal_decapitates(level, (before - event.container.health_damage()) as i32)
    });
    if let Ok(mut heads) = HEADS.lock() {
        if decapitates {
            heads.insert(id);
        } else {
            heads.remove(&id);
        }
    }
}

pub fn died(host: &mut dyn ServerHost, event: &LivingDeathEvent<'_>) {
    if !HEADS
        .lock()
        .is_ok_and(|mut heads| heads.remove(&event.entity))
    {
        return;
    }
    let Some(head) = vorpal_head_drop(event.kind, false) else {
        return;
    };
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let Some(entity) = event.entity_ref(&*game.host) else {
        return;
    };
    let Some(at) = entity.position(&*game.host) else {
        return;
    };
    let at = at.map(|v| v.floor() as i32);
    game.pop_resource(
        at,
        crate::Stack {
            item: head.item_id,
            count: 1,
            damage: 0,
            extra: None,
        },
    );
}
