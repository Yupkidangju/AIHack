use super::*;
use serde_json::{json, Value};
use tauri::{
    ipc::CallbackFn,
    test::{get_ipc_response, mock_builder, MockRuntime, INVOKE_KEY},
    webview::InvokeRequest,
};
fn call(
    w: &WebviewWindow<MockRuntime>,
    url: &str,
    name: &str,
    body: Value,
) -> Result<Value, Value> {
    get_ipc_response(
        w,
        InvokeRequest {
            cmd: name.into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: url.parse().unwrap(),
            body: body.into(),
            headers: Default::default(),
            invoke_key: INVOKE_KEY.into(),
        },
    )
    .map(|r| r.deserialize().unwrap())
}
const LOCAL: &str = "http://tauri.localhost/";
fn header(reply: &Value) -> Value {
    json!({"v":1,"sessionId":reply["sessionId"],"requestId":reply["nextRequestId"],"expectedRevision":reply["revision"]})
}
fn start(h: Value) -> Value {
    json!({"header":h,"build":{"mode":"campaign","role":"Knight","race":"Human","alignment":"Lawful","seed":"18446744073709551615"}})
}
fn action(r: &Value, label: &str) -> Value {
    r["view"]["actions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["label"] == label)
        .unwrap()["actionId"]
        .clone()
}

#[test]
fn local_invoke_round_trip_and_permissions() {
    let dir = tempfile::tempdir().unwrap();
    let app = configure(mock_builder())
        .manage(DesktopState::start(dir.path().to_owned()).unwrap())
        .build(tauri::generate_context!())
        .unwrap();
    let main = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let other = WebviewWindowBuilder::new(&app, "other", Default::default())
        .build()
        .unwrap();
    let invoke = |name: &str, v: Value| call(&main, LOCAL, name, v).unwrap();
    let view = || invoke("game_view", json!({"v":1}));
    let title = view();
    assert_eq!(title["nextRequestId"], "1");
    assert!(title.get("view").is_none());
    assert!(call(&other, LOCAL, "game_view", json!({"v":1})).is_err());
    assert!(call(&main, "https://example.org/", "game_view", json!({"v":1})).is_err());
    assert!(call(&main, LOCAL, "game_view", json!({"v":1,"path":"x"})).is_err());
    assert!(call(
        &main,
        LOCAL,
        "game_close",
        json!({"header":header(&title),"extra":"x".repeat(5000)})
    )
    .is_err());
    assert!(call(
        &main,
        LOCAL,
        "game_save",
        json!({"header":header(&title),"slotId":"../file","expectedVersion":null})
    )
    .is_err());
    assert!(call(
        &main,
        LOCAL,
        "game_save",
        json!({"header":header(&title),"slotId":"quick"})
    )
    .is_err());
    assert_eq!(view(), title);
    assert_eq!(invoke("game_view", json!({"v":2}))["errorCode"], "Version");
    for seed in ["-1", "01", "18446744073709551616"] {
        let invalid = invoke(
            "game_new",
            json!({"header":header(&view()),"build":{"mode":"legacy","seed":seed}}),
        );
        assert_eq!(invalid["errorCode"], "InvalidSeed");
        assert!(invalid.get("view").is_none());
    }
    let invalid = invoke(
        "game_new",
        json!({"header":header(&view()),"build":{"mode":"campaign","role":"Knight","race":"Orc","alignment":"Chaotic","seed":"42"}}),
    );
    assert_eq!(invalid["errorCode"], "InvalidBuild");
    let title = view();
    let new = invoke("game_new", start(header(&title)));
    assert_eq!(new["status"], "ok");
    assert_eq!(new["revision"], "0");
    for private in [
        "EntityId",
        "snapshot_hash",
        "legal_actions",
        "identified_items",
        "rng_state",
        "18446744073709551615",
        "quick-save.json",
    ] {
        assert!(!new.to_string().contains(private), "{private}");
    }
    assert_ne!(new["sessionId"], title["sessionId"]);
    let wait = action(&new, "Wait");
    let submit = json!({"header":header(&new),"actionId":wait,"choice":null});
    let next = invoke("game_submit", submit.clone());
    assert_eq!(next["turn"], "1");
    assert_eq!(next["revision"], "1");
    assert_eq!(invoke("game_submit", submit)["errorCode"], "Duplicate");
    assert_eq!(view()["view"], next["view"]);
    let invalid = invoke(
        "game_submit",
        json!({"header":header(&next),"actionId":wait,"choice":null}),
    );
    assert_eq!(invalid["errorCode"], "InvalidChoice");
    assert_eq!(invalid["turn"], "1");
    let save = invoke(
        "game_save",
        json!({"header":header(&invalid),"slotId":"quick","expectedVersion":null}),
    );
    assert_eq!(save["status"], "ok");
    assert_eq!(save["revision"], "1");
    let closed = invoke("game_close", json!({"header":header(&save)}));
    assert!(closed.get("view").is_none());
    let loaded = invoke(
        "game_load",
        json!({"header":header(&closed),"slotId":"quick","expectedVersion":save["slotVersion"]}),
    );
    assert_eq!(loaded["turn"], "1");
    assert_eq!(loaded["revision"], "0");
    assert_ne!(action(&loaded, "Wait"), action(&next, "Wait"));
    assert_eq!(loaded["view"]["map"], next["view"]["map"]);
    assert_eq!(
        invoke("game_close", json!({"header":header(&save)}))["errorCode"],
        "Stale"
    );
    assert_eq!(view()["turn"], "1");
}

#[test]
fn bounded_queue_never_replays_or_blocks_when_saturated() {
    let (tx, rx) = mpsc::sync_channel(1);
    let state = DesktopState(tx);
    let req = || Request::View(aihack_runtime::adapter::protocol::View { v: 1 });
    let _answer = state.enqueue(req()).unwrap();
    assert!(matches!(state.enqueue(req()), Err("Busy")));
    assert_eq!(rx.try_iter().count(), 1);
    drop(rx);
    assert!(matches!(state.enqueue(req()), Err("Unavailable")));
}

#[test]
fn origins_are_exact() {
    for url in [LOCAL, "tauri://localhost/index.html"] {
        assert!(local(&url.parse().unwrap()));
    }
    for url in [
        "http://tauri.localhost.example.org/",
        "https://example.org",
        "http://tauri.localhost:4000/",
        "tauri://localhost/other",
        "http://127.0.0.1/",
    ] {
        assert!(!local(&url.parse().unwrap()));
    }
}

#[test]
fn simultaneous_input_advances_once() {
    use aihack_runtime::adapter::protocol::View;
    use std::sync::Barrier;
    let dir = tempfile::tempdir().unwrap();
    let state = DesktopState::start(dir.path().to_owned()).unwrap();
    let request =
        |job| tauri::async_runtime::block_on(state.enqueue(job)?).map_err(|_| "Unavailable");
    let read = || serde_json::to_value(request(Request::View(View { v: 1 })).unwrap()).unwrap();
    let begin = request(Request::New(
        serde_json::from_value(start(header(&read()))).unwrap(),
    ))
    .unwrap();
    let current = serde_json::to_value(begin).unwrap();
    let submit =
        json!({"header":header(&current),"actionId":action(&current,"Wait"),"choice":null});
    let barrier = Barrier::new(2);
    let send = || {
        let req = Request::Submit(serde_json::from_value(submit.clone()).unwrap());
        barrier.wait();
        match request(req) {
            Ok(r) => r.error_code.unwrap_or(r.status),
            Err(code) => code,
        }
    };
    std::thread::scope(|scope| {
        let a = scope.spawn(send);
        let b = send();
        let pair = [a.join().unwrap(), b];
        assert!(
            pair.contains(&"ok") && (pair.contains(&"Duplicate") || pair.contains(&"Busy")),
            "{pair:?}"
        );
    });
    let after = read();
    assert_eq!(after["turn"], "1");
    assert_eq!(after["nextRequestId"], "2");
}

#[test]
fn restored_prompt_roundtrip_uses_current_actions_only() {
    let dir = tempfile::tempdir().unwrap();
    let app = configure(mock_builder())
        .manage(DesktopState::start(dir.path().to_owned()).unwrap())
        .build(tauri::generate_context!())
        .unwrap();
    let main = WebviewWindowBuilder::new(&app, "main", Default::default())
        .build()
        .unwrap();
    let invoke = |name: &str, v: Value| call(&main, LOCAL, name, v).unwrap();
    let view = || invoke("game_view", json!({"v":1}));
    let created = invoke(
        "game_new",
        json!({"header":header(&view()),"build":{"mode":"role","role":"Knight","seed":"42"}}),
    );
    let saved = invoke(
        "game_save",
        json!({"header":header(&created),"slotId":"quick","expectedVersion":null}),
    );
    assert_eq!(saved["status"], "ok");
    let path = dir.path().join("quick-save.json");
    let mut source: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    let load = || {
        let r = view();
        invoke(
            "game_load",
            json!({"header":header(&r),"slotId":"quick","expectedVersion":r["slots"][0]["version"]}),
        )
    };
    let choose = |r: &Value, id: &Value| {
        invoke(
            "game_submit",
            json!({"header":header(r),"actionId":id,"choice":null}),
        )
    };
    source["run_state"] = json!({"AwaitingDirection":{"action":"Open"}});
    let bytes = serde_json::to_vec(&source).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let begin = load();
    assert_eq!(
        begin["view"]["prompt"],
        json!({"kind":"direction","action":"Open"})
    );
    let id = action(&begin, "Open East");
    let reject = choose(&begin, &id);
    assert_eq!(reject["errorCode"], "ActionRejected");
    assert_eq!(reject["view"]["state"], "Playing");
    assert_eq!(reject["sessionId"], begin["sessionId"]);
    assert_eq!(reject["revision"], "1");
    assert_eq!(reject["view"], view()["view"]);
    assert_eq!(choose(&reject, &id)["errorCode"], "InvalidChoice");
    assert_eq!(view()["turn"], "0");
    assert!(std::fs::read(&path).unwrap() == bytes);
    source["run_state"] = json!({"AwaitingInventorySelection":{"action":"Read"}});
    let bytes = serde_json::to_vec(&source).unwrap();
    std::fs::write(&path, &bytes).unwrap();
    let empty = load();
    assert_eq!(
        empty["view"]["prompt"],
        json!({"kind":"inventory","action":"Read"})
    );
    assert_eq!(empty["view"]["actions"].as_array().unwrap().len(), 1);
    let cancel = choose(&empty, &action(&empty, "Cancel"));
    assert_eq!(cancel["turnAdvanced"], false);
    assert_eq!(cancel["revision"], "1");
    assert_eq!(cancel["sessionId"], empty["sessionId"]);
    assert_eq!(cancel["view"]["state"], "Playing");
    assert_eq!(choose(&cancel, &action(&cancel, "Wait"))["turn"], "1");
    assert!(std::fs::read(path).unwrap() == bytes);
}
