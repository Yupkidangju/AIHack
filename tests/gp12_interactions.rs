use aihack_ai_contract::{
    CommandIntent as C, Direction as D, DoorState, ItemKind as I, Pos, Role, TileKind as T,
};
use aihack_core::{
    domain::entity::EntityLocation as L,
    ids::{EntityId, LevelId},
};
use aihack_runtime::{save::SaveDataV1, GameClient, GameSession};
fn game(role: Role) -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.start_equipped(C::StartCampaign { role }, "").accepted);
    g
}
fn load(s: SaveDataV1) -> GameSession {
    GameSession::from_save_data(s).unwrap()
}
fn at(s: &mut SaveDataV1, level: LevelId, x: i16, y: i16) {
    s.world.current_level = level;
    assert!(s
        .world
        .entities
        .set_actor_location(s.world.player_id, level, Pos { x, y }));
}
fn door() -> SaveDataV1 {
    let mut s = game(Role::Knight).to_save_data();
    at(&mut s, LevelId::main(1), 13, 5);
    s
}
#[test]
fn door_obstruction() {
    for creature in [false, true] {
        let mut s = door();
        let level = s.world.current_level;
        let pos = Pos { x: 14, y: 5 };
        s.world
            .levels
            .map_mut(level)
            .unwrap()
            .set_tile(pos, T::Door(DoorState::Open))
            .unwrap();
        if creature {
            let id = s
                .world
                .entities
                .alive_actor_at(level, Pos { x: 7, y: 3 })
                .unwrap();
            s.world.entities.set_actor_location(id, level, pos);
        } else {
            s.world
                .entities
                .spawn_item(I::Rock, L::OnMap { level, pos })
                .unwrap();
        }
        let mut g = load(s);
        let old = g.to_save_data();
        let out = g.submit(C::Close(D::East));
        println!("occupied creature={creature} accepted={}", out.accepted);
        assert!(!out.accepted);
        assert!(g.to_save_data() == old);
    }
}
fn give(s: &mut SaveDataV1, kind: I) -> EntityId {
    let w = &mut s.world;
    let item = w
        .entities
        .spawn_item(kind, L::Inventory { owner: w.player_id })
        .unwrap();
    let letter = w.inventory.add_existing_with_next_letter(item).unwrap();
    w.entities.set_item_letter(item, letter);
    item
}
fn restore(g: &GameSession) -> GameSession {
    let back =
        load(serde_json::from_slice(&serde_json::to_vec(&g.to_save_data()).unwrap()).unwrap());
    assert_eq!(back.observation(), g.observation());
    assert_eq!(back.revision(), g.revision());
    back
}
#[path = "gp12/effects.rs"]
mod effects;

#[path = "gp12/interactions.rs"]
mod interactions;
