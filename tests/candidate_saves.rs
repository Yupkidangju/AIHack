//! Desktop 해시의 독립 입력. 미리보기와 무관하게 공통 게임 명령을 직접 제출한다.
use aihack_ai_contract::{CommandIntent as C, Direction as D, Role};
use aihack_runtime::{adapter::SessionAdapter, save::ArtifactStore, GameClient, GameSession};
use std::path::Path;
#[test]
fn manual_and_equipped_saves() {
    let capture = std::env::var_os("AIHACK_CANDIDATE_SAVES")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("target/v04/integration")
                .join(format!("save-contract-{}", std::process::id()))
        });
    let store = ArtifactStore::open(&capture).unwrap();
    for (name, modern) in [("manual-turn1.json", false), ("equipped-turn4.json", true)] {
        let mut game = GameSession::try_new(42).unwrap();
        assert!(game.submit(C::Wait).accepted);
        let cmd = C::StartCampaign { role: Role::Knight };
        assert!(
            (if modern {
                game.start_equipped(cmd, "")
            } else {
                game.submit(cmd)
            })
            .accepted
        );
        let sword = game.observation().inventory[0].item;
        let mut a = SessionAdapter::from(game);
        if modern {
            assert!(a.submit(C::Drop { item: sword }).turn_advanced);
            a.control("auto").unwrap();
            for dir in [D::East, D::West] {
                assert!(a.submit(C::Move(dir)).turn_advanced);
            }
            let step = a.progress().next.unwrap();
            assert!(a.control(&step).unwrap());
            assert!(a.progress().next.is_none());
            assert!(a.observation().inventory.iter().any(|i| i.item == sword));
        } else {
            assert!(a.submit(C::Wait).turn_advanced);
        }
        assert_eq!(a.revision().turn, if modern { 4 } else { 1 });
        {
            a.save_to_store(&store, Path::new(name)).unwrap();
            let g = store.load_session(Path::new(name)).unwrap();
            assert_eq!(g.revision(), a.revision());
            assert_eq!(g.observation(), a.observation());
            let s = g.to_save_data();
            assert_eq!(s.world.abilities.modern, modern);
            assert_eq!(s.auto_pickup, modern);
            assert_eq!(s.rng_state.draws, s.turn);
            let c = s.journal.conduct.unwrap();
            assert!(c.known && c.meals == 0 && c.kills == 0);
            println!("{name} {:?}", g.revision());
        }
    }
}
