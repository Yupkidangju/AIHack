use aihack_ai_contract::{CommandIntent as C, Direction as D, ItemKind as I, Role};
use aihack_core::ids::EntityId;
use aihack_runtime::{
    adapter::{field::Pick, SessionAdapter},
    save::ReplayLineV1,
    GameClient, GameSession,
};
fn game(role: Role) -> GameSession {
    let mut g = GameSession::try_new(42).unwrap();
    assert!(g.submit(C::Wait).accepted);
    assert!(g.start_equipped(C::StartCampaign { role }, "").accepted);
    g
}
#[derive(Clone)]
struct Play {
    g: GameSession,
    trace: Vec<ReplayLineV1>,
}
impl Play {
    fn play(&mut self, cmd: C) {
        let turn_before = self.g.turn();
        let out = self.g.submit(cmd);
        assert!(
            out.accepted,
            "{cmd:?} t={turn_before} {:?} {:?}",
            self.g.observation().player_pos,
            out.events
        );
        self.trace.push(ReplayLineV1 {
            turn_before,
            command: cmd,
            snapshot_hash_after: out.snapshot_hash.clone(),
            outcome: out,
        });
    }
    fn walk(&mut self, d: D, n: usize) {
        for _ in 0..n {
            self.play(C::Move(d));
        }
    }
    fn sale(&mut self, letter: char) {
        let item = self
            .g
            .observation()
            .inventory
            .iter()
            .find(|i| i.letter.0 == letter)
            .unwrap()
            .item;
        self.play(C::Sell { item });
    }
}
fn shop_start(role: Role) -> Play {
    let mut a = Play {
        g: game(role),
        trace: vec![],
    };
    println!(
        "{role:?} start {} {}",
        a.g.world().carried_weight(),
        a.g.world().carrying_capacity()
    );
    if role == Role::Mage {
        let item = a.g.observation().inventory[6].item;
        a.play(C::Drop { item });
    }
    a.walk(D::South, 11);
    a.walk(D::East, 33);
    println!("book {:?}", a.g.observation().player_pos);
    if role == Role::Mage {
        a.play(C::Pickup);
    }
    a.walk(D::North, 1);
    a.walk(D::East, 25);
    a.play(C::Descend);
    a.walk(D::East, 5);
    a.play(C::Open(D::East));
    a.walk(D::East, 16);
    a.play(C::Search);
    a.play(C::Open(D::East));
    a.walk(D::East, 4);
    a.walk(D::North, 1);
    a.walk(D::East, 4);
    println!(
        "shop {:?} {:?} {}g inventory {:?}",
        a.g.observation().current_level,
        a.g.observation().player_pos,
        a.g.observation().player.gold,
        a.g.observation()
            .inventory
            .iter()
            .map(|i| (i.letter, i.kind))
            .collect::<Vec<_>>()
    );
    if role == Role::Mage {
        for c in ['b', 'c', 'e', 'g'] {
            a.sale(c)
        }
    } else {
        a.sale('c')
    }
    println!("net {}g", a.g.observation().player.gold);
    a
}
#[path = "gp12/natural.rs"]
mod natural;
