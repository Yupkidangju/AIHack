use aihack_content::{registry, CONTENT_SCHEMA_VERSION};

#[test]
fn content_crate_owns_the_embedded_registry_contract() {
    let registry = registry().expect("embedded content must validate");

    assert_eq!(registry.schema_version(), CONTENT_SCHEMA_VERSION);
    assert!(registry.item("item.weapon.dagger").is_some());
    assert!(registry.monster("monster.jackal").is_some());
    assert!(registry.level("main:1").is_some());
    use std::collections::BTreeMap;
    let mut items: BTreeMap<_, _> = registry.items().map(|i| (i.id.as_str(), i)).collect();
    let monsters: BTreeMap<_, _> = registry.monsters().map(|m| (&m.id, m)).collect();
    let levels: BTreeMap<_, _> = registry.levels().map(|l| (&l.level_id, l)).collect();
    assert_eq!((monsters.len(), levels.len()), (95, 2));
    // 공개 정의를 ID로 정렬해 제품의 해시 함수를 호출하지 않고 각 추가분의 영향을 검산한다.
    let verify = |defs: &BTreeMap<_, _>, count, expected: &str| {
        assert_eq!(defs.len(), count);
        let bytes =
            serde_json::to_vec(&(CONTENT_SCHEMA_VERSION, defs, &monsters, &levels)).unwrap();
        let mut hash = 14_695_981_039_346_656_037_u64;
        for byte in bytes {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(1_099_511_628_211);
        }
        println!("items={count} monsters=95 levels=2 {hash:016x}");
        assert_eq!(format!("{hash:016x}"), expected);
    };
    const CURRENT: &str = "8204764a18a63214";
    verify(&items, 133, CURRENT);
    assert_eq!(registry.content_hash(), CURRENT);
    assert!(items.remove("item.tool.saddle").is_some());
    verify(&items, 132, "9522d7d47d174a8e");
    for id in ["item.weapon.rune_arrow", "item.weapon.rune_bow"] {
        assert!(items.remove(id).is_some());
    }
    verify(&items, 130, "ff431c962a7c5861");
}
