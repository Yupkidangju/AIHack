use super::*;
use aihack_runtime::save::ArtifactStore;
use std::path::Path;

#[test]
fn refreshing_is_not_consent_to_overwrite() {
    let dir = Folder::new();
    let mut host = Host::open(&dir.0).unwrap();
    let mut other = game();
    for _ in 0..2 {
        assert!(other.submit(C::Wait).accepted);
    }
    let fresh = start(&mut host);
    let played = host.handle(Request::Submit(submit(&fresh, "Wait")));
    let save = |r: &Reply, id, token| {
        Request::Save(SlotRequest {
            header: header(r),
            slot_id: id,
            expected_version: token,
        })
    };
    let first = host.handle(save(&played, SlotId::Quick, None));
    let path = dir.0.join("quick-save.json");
    ArtifactStore::open(&dir.0)
        .unwrap()
        .save_session(&other, Path::new("quick-save.json"))
        .unwrap();
    let original = fs::read(&path).unwrap();
    let blocked = host.handle(save(&first, SlotId::Quick, first.slot_version.clone()));
    assert_eq!(blocked.error_code, Some("Conflict"));
    for _ in 0..2 {
        let read = view(&mut host);
        let token = read.slots.as_ref().unwrap()[0].version.clone();
        let failed = host.handle(save(&read, SlotId::Quick, token));
        assert_eq!(
            failed.error_code,
            Some("Conflict"),
            "game_view must not adopt the foreign version"
        );
        assert_eq!(
            (&failed.session_id, &failed.revision, &failed.turn),
            (&played.session_id, &played.revision, &played.turn)
        );
        assert!(fs::read(&path).unwrap() == original);
    }
    let read = view(&mut host);
    let alt = host.handle(save(&read, SlotId::Alternate, None));
    assert_eq!(alt.status, "ok");
    let read = view(&mut host);
    let token = read.slots.as_ref().unwrap()[0].version.clone();
    let restored = host.handle(Request::Load(SlotRequest {
        header: header(&read),
        slot_id: SlotId::Quick,
        expected_version: token.clone(),
    }));
    assert_eq!(restored.turn, "2");
    assert_eq!(restored.status, "ok");
    let after = host.handle(save(&restored, SlotId::Quick, token));
    assert_eq!(after.status, "ok");
    assert!(fs::read(&path).unwrap() == original);
}
