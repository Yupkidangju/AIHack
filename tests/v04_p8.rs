use aihack_ai_contract::{BucStatus, CommandIntent as C, ItemKind, Role};
use aihack_core::domain::entity::EntityLocation;
use aihack_runtime::{adapter::SessionAdapter, GameClient, GameSession};
fn loot() -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.submit(C::StartCampaign { role: Role::Knight }).accepted);
    let mut s = g.to_save_data();
    let owner = s.world.player_id;
    let bag = s
        .world
        .entities
        .spawn_item(ItemKind::Sack, EntityLocation::Inventory { owner })
        .unwrap();
    let l = s
        .world
        .inventory
        .add_existing_with_next_letter(bag)
        .unwrap();
    s.world.entities.set_item_letter(bag, l);
    for status in [BucStatus::Cursed, BucStatus::Blessed] {
        let i = s
            .world
            .entities
            .spawn_item(
                ItemKind::Rock,
                EntityLocation::InContainer { container: bag },
            )
            .unwrap();
        s.world.entities.set_item_buc(i, status);
        s.world.entities.set_item_buc_known(i, true);
        s.world.entities.push_contained_item(bag, i);
    }
    GameSession::from_save_data(s).unwrap()
}
#[test]
fn same_name_contents_keep_their_own_take_action() {
    for wanted in ["Blessed", "Cursed"] {
        let mut session = SessionAdapter::from(loot());
        let before = serde_json::to_value(session.view("test")).unwrap();
        let mut rows = before["contents"].as_array().unwrap().clone();
        rows.sort_by_key(|i| i["facts"]["buc"].as_str().unwrap().to_owned());
        rows.retain(|i| i["facts"]["buc"] == wanted);
        assert_eq!(rows.len(), 1);
        let id = rows[0]["takeActionId"]
            .as_str()
            .expect("A52-IMP-03: missing take action on content");
        assert!(before["actions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["actionId"] == id));
        let result = session.choose("test", id).unwrap();
        assert!(result.accepted && result.turn_advanced);
        assert!(session.choose("test", id).is_none());
        let after = serde_json::to_value(session.view("test")).unwrap();
        assert_eq!(after["contents"].as_array().unwrap().len(), 1);
        assert_ne!(after["contents"][0]["facts"]["buc"], wanted);
        let item = after["inventory"].as_array().unwrap().last().unwrap();
        assert_eq!(item["name"], "rock");
        assert_eq!(item["facts"]["buc"], wanted);
        assert_eq!(session.revision().turn, 1);
    }
}
