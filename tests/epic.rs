mod support;

#[path = "epic/comment.rs"]
mod comment;
#[path = "epic/create.rs"]
mod create;
#[path = "epic/delete.rs"]
mod delete;
#[path = "epic/docs.rs"]
mod docs;
#[path = "epic/get.rs"]
mod get;
#[path = "epic/list.rs"]
mod list;
#[path = "epic/update.rs"]
mod update;
#[path = "epic/wizard.rs"]
mod wizard;

pub const UUID_ALICE: &str = "aaaaaaaa-aaaa-aaaa-aaaa-aaaaaaaaaaaa";
pub const UUID_BOB: &str = "bbbbbbbb-bbbb-bbbb-bbbb-bbbbbbbbbbbb";

pub fn make_list_args(desc: bool) -> shortcut_cli::commands::epic::EpicArgs {
    shortcut_cli::commands::epic::EpicArgs {
        action: shortcut_cli::commands::epic::EpicAction::List { desc },
    }
}

pub fn make_update_args(id: i64) -> shortcut_cli::commands::epic::UpdateArgs {
    shortcut_cli::commands::epic::UpdateArgs {
        id,
        name: None,
        description: None,
        deadline: None,
        size: None,
        archived: None,
        epic_state_id: None,
        labels: vec![],
        objective_ids: vec![],
        owner: vec![],
        add_owner: vec![],
        follower: vec![],
        requested_by: None,
        unless_state: vec![],
    }
}

pub fn make_create_args(name: &str) -> shortcut_cli::commands::epic::CreateArgs {
    shortcut_cli::commands::epic::CreateArgs {
        interactive: false,
        name: Some(name.to_string()),
        description: None,
        state: None,
        deadline: None,
        size: None,
        owners: vec![],
        group_ids: vec![],
        labels: vec![],
        objective_ids: vec![],
        followers: vec![],
        requested_by: None,
    }
}

#[tokio::test]
async fn epic_size_and_full_output_across_commands() {
    use clap::Parser;
    use serde_json::{Value, json};
    use shortcut_cli::cli::{Cli, Command};
    use shortcut_cli::output::{ColorMode, OutputConfig, OutputMode};
    use shortcut_cli::{api, commands::epic};
    use wiremock::matchers::{body_json, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let mut full = support::full_epic_json(42, "Launch", "Plan");
    full["size"] = json!("large");
    let mut slim = support::epic_json(42, "Launch", Some("Plan"));
    slim["size"] = json!("large");

    Mock::given(method("POST"))
        .and(path("/api/v3/epics"))
        .and(body_json(json!({"name":"Launch","size":"large"})))
        .respond_with(ResponseTemplate::new(201).set_body_json(&full))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("PUT"))
        .and(path("/api/v3/epics/42"))
        .and(body_json(json!({"size":"large"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(&full))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v3/epics/42"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&full))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v3/epics"))
        .and(query_param("includes_description", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json([slim]))
        .expect(1)
        .mount(&server)
        .await;
    for args in [
        &["create", "--name", "Launch", "--size", "large"][..],
        &["update", "--id", "42", "--size", "large"],
        &["get", "--id", "42"],
        &["list", "--desc"],
    ] {
        let Command::Epic(cmd) =
            Cli::try_parse_from(["shortcut", "epic"].into_iter().chain(args.iter().copied()))
                .unwrap()
                .command
        else {
            unreachable!()
        };
        let (out, buf) = OutputConfig::with_buffer(OutputMode::Json, ColorMode::Never);
        epic::run(&cmd, &client, cache.path().to_owned(), &out)
            .await
            .unwrap();
        let output: Value = serde_json::from_slice(&buf.lock().unwrap()).unwrap();
        let obj = if args[0] == "list" {
            &output[0]
        } else {
            &output
        };
        assert_eq!(obj["size"], "large");
        assert_eq!(obj["description"], "Plan");
        assert_eq!(obj["app_url"], full["app_url"]);
        assert!(obj["stats"].is_object());
    }
    assert_eq!(server.received_requests().await.unwrap().len(), 4);
    assert!(
        Cli::try_parse_from(["shortcut", "epic", "update", "--id", "42", "--size", "huge"])
            .is_err()
    );
}

#[tokio::test]
async fn preview_includes_only_the_requested_epic_fields() {
    use serde_json::{Value, json};
    use shortcut_cli::{api, commands::epic};

    let server = wiremock::MockServer::start().await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let cache = tempfile::tempdir().unwrap();
    let mut update = make_update_args(42);
    update.size = Some("xlarge".parse().unwrap());
    update.archived = Some(false);
    let args = epic::EpicArgs {
        action: epic::EpicAction::Update(Box::new(update)),
    };
    let (out, buf) = support::make_dry_run_output();
    epic::run(&args, &client, cache.path().to_owned(), &out)
        .await
        .unwrap();
    let text = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
    let (header, payload) = text.split_once('\n').unwrap();
    assert_eq!(header, "[dry-run] PUT /api/v3/epics/42");
    assert_eq!(
        serde_json::from_str::<Value>(payload).unwrap(),
        json!({"size": "xlarge", "archived":false})
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}
