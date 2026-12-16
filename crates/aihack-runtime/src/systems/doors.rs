use aihack_core::{
    domain::tile::DoorState, error::GameError, event::GameEvent, position::Direction,
};

use crate::world::GameWorld;

pub fn open_door(
    world: &mut GameWorld,
    direction: Direction,
) -> Result<(DoorState, DoorState), GameError> {
    change_door(world, direction, DoorState::Closed, DoorState::Open)
}

pub fn close_door(
    world: &mut GameWorld,
    direction: Direction,
) -> Result<(DoorState, DoorState), GameError> {
    let target = world.player_pos().offset(direction.delta());
    let level = world.current_level();
    if world.entities.alive_actor_at(level, target).is_some()
        || world.entities.item_at(level, target).is_some()
    {
        return Err(GameError::CommandRejected(
            "The doorway is obstructed.".into(),
        ));
    }
    change_door(world, direction, DoorState::Open, DoorState::Closed)
}

pub fn kick_door(world: &mut GameWorld, direction: Direction) -> Result<Vec<GameEvent>, GameError> {
    let pos = world.player_pos().offset(direction.delta());
    aihack_core::doors::kick_door(world.current_map_mut(), pos)
}

fn change_door(
    world: &mut GameWorld,
    direction: Direction,
    expected: DoorState,
    next: DoorState,
) -> Result<(DoorState, DoorState), GameError> {
    let pos = world.player_pos().offset(direction.delta());
    aihack_core::doors::change_door(world.current_map_mut(), pos, expected, next)
}
