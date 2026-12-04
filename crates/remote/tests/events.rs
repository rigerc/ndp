//! The events WebSocket over a real TLS listener.

mod common;

use std::time::Duration;

use common::{Fixture, Running, drain_json, next_json};
use futures_util::StreamExt;
use ndp_core::{QueueCommand, QueueSource};
use serde_json::{Value, json};
use tokio_tungstenite::tungstenite::Message;

const WAIT: Duration = Duration::from_secs(5);
const QUIET: Duration = Duration::from_millis(500);

async fn add(run: &Running, token: &str, song: &str) {
    let body = json!({"source": {"type": "songs", "ids": [song]}, "position": "last"});
    assert_eq!(run.post(token, "/queue/items", body).await.status(), 204);
}

fn of_type<'a>(messages: &'a [Value], kind: &str) -> Vec<&'a Value> {
    messages.iter().filter(|m| m["type"] == kind).collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn reconnecting_with_since_replays_exactly_the_missed_queue_events() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;

    // Connect: the first message is a snapshot.
    let mut ws = run.ws(Some(&token), false, None).await.expect("connects");
    let first = next_json(&mut ws, WAIT).await.expect("a first message");
    assert_eq!(first["type"], "snapshot");
    let seq = first["seq"].as_u64().unwrap();
    assert_eq!(first["data"]["seq"], seq);
    assert_eq!(first["data"]["queue"]["items"], json!([]));
    assert!(
        first["data"].get("account").is_none(),
        "internals are not sent"
    );
    assert!(first["data"].get("settings").is_none());
    assert!(first["data"].get("remote").is_none());
    drop(ws);

    // Change the queue three times while disconnected.
    for song in ["s1", "s2", "s3"] {
        add(&run, &token, song).await;
    }

    // Reconnect from the last seen sequence number.
    let mut ws = run
        .ws(Some(&token), false, Some(seq))
        .await
        .expect("reconnects");
    let messages = drain_json(&mut ws, QUIET).await;
    let queue = of_type(&messages, "queue");
    assert_eq!(
        queue.len(),
        3,
        "exactly the three queue events: {messages:#?}"
    );
    assert!(
        of_type(&messages, "snapshot").is_empty(),
        "no snapshot when the history is there"
    );
    let versions: Vec<u64> = queue
        .iter()
        .map(|m| m["data"]["version"].as_u64().unwrap())
        .collect();
    assert_eq!(versions[1], versions[0] + 1);
    assert_eq!(versions[2], versions[1] + 1);
    for m in &queue {
        assert_eq!(m["data"]["patch"]["op"], "insert");
        assert!(m["seq"].as_u64().unwrap() > seq);
    }
    let seqs: Vec<u64> = messages
        .iter()
        .map(|m| m["seq"].as_u64().unwrap())
        .collect();
    assert!(seqs.windows(2).all(|w| w[0] < w[1]), "ordered: {seqs:?}");
    for m in &messages {
        let kind = m["type"].as_str().unwrap();
        assert!(
            ["playback", "nowPlaying", "queue", "library"].contains(&kind),
            "{kind}"
        );
    }

    // The connection stays live for new events.
    add(&run, &token, "s1").await;
    let live = drain_json(&mut ws, QUIET).await;
    assert_eq!(of_type(&live, "queue").len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn live_events_are_forwarded_after_the_snapshot() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    let mut ws = run.ws(Some(&token), false, None).await.unwrap();
    let snapshot = next_json(&mut ws, WAIT).await.unwrap();
    assert_eq!(snapshot["type"], "snapshot");
    let seq = snapshot["seq"].as_u64().unwrap();

    let res = run
        .http
        .put(run.url("/player/volume"))
        .bearer_auth(&token)
        .json(&json!({"volume": 42}))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 204);
    let messages = drain_json(&mut ws, QUIET).await;
    let playback = of_type(&messages, "playback");
    assert_eq!(playback.len(), 1, "{messages:#?}");
    assert_eq!(playback[0]["data"]["volume"], 42);
    assert!(playback[0]["seq"].as_u64().unwrap() > seq);
    // Changing a setting also emits core's internal settings event: not forwarded.
    assert!(of_type(&messages, "settings").is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_history_gap_gets_a_fresh_snapshot() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    // More than the 512 events the ring buffer holds.
    for _ in 0..520 {
        fx.core
            .send(QueueCommand::AddLast {
                source: QueueSource::Songs {
                    ids: vec!["s1".into()],
                    name: None,
                },
            })
            .await
            .unwrap();
    }
    let mut ws = run.ws(Some(&token), false, Some(1)).await.unwrap();
    let first = next_json(&mut ws, WAIT).await.unwrap();
    assert_eq!(first["type"], "snapshot");
    assert_eq!(
        first["data"]["queue"]["items"].as_array().unwrap().len(),
        520
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_token_may_come_in_the_query_and_is_required() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    let mut ws = run
        .ws(Some(&token), true, None)
        .await
        .expect("?token= works");
    assert_eq!(next_json(&mut ws, WAIT).await.unwrap()["type"], "snapshot");

    for (t, q) in [
        (None, false),
        (Some("wrong-token"), false),
        (Some("wrong-token"), true),
    ] {
        match run.ws(t, q, None).await {
            Err(tokio_tungstenite::tungstenite::Error::Http(res)) => assert_eq!(res.status(), 401),
            other => panic!("expected 401, got {:?}", other.map(|_| ())),
        }
    }
    // The query token is accepted only on the events route.
    let res = run
        .http
        .get(format!("{}/state?token={token}", run.base))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 401);
    // A plain request to the events route is not an upgrade.
    let res = run.get(&token, "/events").await;
    assert_eq!(res.status(), 400);
    assert_eq!(res.headers()["content-type"], "application/problem+json");
}

#[tokio::test(flavor = "multi_thread")]
async fn revoking_the_device_closes_its_socket() {
    let fx = Fixture::new();
    let run = Running::start(&fx);
    let token = fx.add_device("Pixel", &["control"]).await;
    let mut ws = run.ws(Some(&token), false, None).await.unwrap();
    assert_eq!(next_json(&mut ws, WAIT).await.unwrap()["type"], "snapshot");
    fx.core
        .send(ndp_core::RemoteCommand::RevokeDevice {
            id: fx.device_id(&token),
        })
        .await
        .unwrap();
    let closed = tokio::time::timeout(WAIT, async {
        while let Some(msg) = ws.next().await {
            if let Ok(Message::Close(Some(frame))) = msg {
                return Some(u16::from(frame.code));
            }
        }
        None
    })
    .await
    .expect("closed in time");
    assert_eq!(closed, Some(4401));
}
