use app_core::api::notes::DeleteResponse;
use app_core::domain::notes::{Note, NoteInput};
use app_core::host;
use app_core::ProductConfig;
use lan_net::protocol::DeviceView;
use lan_net::{LanClient, NetError};
use uuid::Uuid;

#[tokio::test]
async fn paired_client_uses_notes_api_end_to_end() {
    let state = host::build_state_in_memory(ProductConfig::notes_example());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));

    let base = format!("http://{addr}");
    let anonymous = LanClient::new(base.clone()).unwrap();
    let input = NoteInput {
        title: "First note".into(),
        body: "hello starter".into(),
    };
    let denied = anonymous
        .post_json::<Note, _>("/api/v1/notes", &input, None)
        .await;
    assert!(matches!(denied, Err(NetError::Unauthorized)), "{denied:?}");

    let code = state.pairing.start().code;
    let device_id = Uuid::new_v4();
    let pair = anonymous
        .pair(&code, &device_id.to_string(), "Test PC")
        .await
        .unwrap();
    assert_eq!(pair.device_id, device_id.to_string());
    assert_eq!(pair.token.len(), 64);

    let client = LanClient::new(base).unwrap().with_token(pair.token);
    let created = client
        .post_json::<Note, _>("/api/v1/notes", &input, Some("key-1"))
        .await
        .unwrap();
    let replay = client
        .post_json::<Note, _>("/api/v1/notes", &input, Some("key-1"))
        .await
        .unwrap();
    assert_eq!(created.id, replay.id);

    let found = client
        .get_json_query::<Vec<Note>>("/api/v1/notes", &[("q", "first")])
        .await
        .unwrap();
    assert_eq!(found.len(), 1);

    let updated = client
        .put_json::<Note, _>(
            &format!("/api/v1/notes/{}", created.id),
            &NoteInput {
                title: "First note edited".into(),
                body: "edited".into(),
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.title, "First note edited");

    let devices = client
        .get_json::<Vec<DeviceView>>("/api/v1/devices")
        .await
        .unwrap();
    assert_eq!(devices.len(), 1);
    assert!(!devices[0].revoked);

    let deleted = client
        .delete_json::<DeleteResponse>(&format!("/api/v1/notes/{}", created.id))
        .await
        .unwrap();
    assert!(deleted.deleted);

    server.abort();
}

#[tokio::test]
async fn wrong_pairing_code_is_rejected() {
    let state = host::build_state_in_memory(ProductConfig::notes_example());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(host::serve_on_listener(listener, state.clone()));

    let client = LanClient::new(format!("http://{addr}")).unwrap();
    let code = state.pairing.start().code;
    let wrong = if code == "000000" { "111111" } else { "000000" };
    let attempt = client
        .pair(wrong, &Uuid::new_v4().to_string(), "Stranger PC")
        .await;
    assert!(attempt.is_err(), "{attempt:?}");

    server.abort();
}
