use clap::Parser;
use serde_json::{Value, json};
use shortcut_cli::cli::{Cli, Command};
use shortcut_cli::output::{ColorMode, OutputConfig, OutputMode};
use shortcut_cli::{api, commands::health};
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ID: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";

fn record() -> Value {
    json!({
        "id": ID, "entity_type": "health", "status": "At Risk",
        "text": "Waiting on review", "created_at": "2026-11-03T16:30:00Z",
    })
}

async fn run(server: &MockServer, args: &[&str], mode: OutputMode) -> Result<String, String> {
    let cli = Cli::try_parse_from(
        ["shortcut", "health"]
            .into_iter()
            .chain(args.iter().copied()),
    )
    .unwrap();
    let Command::Health(args) = cli.command else {
        unreachable!()
    };
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let (out, buf) = OutputConfig::with_buffer(mode, ColorMode::Never);
    health::run(&args, &client, &out.with_dry_run(cli.dry_run))
        .await
        .map_err(|e| e.to_string())?;
    Ok(String::from_utf8(buf.lock().unwrap().clone()).unwrap())
}

#[test]
fn validates_targets_and_changes_before_sending() {
    for args in [
        &["get"][..],
        &["history", "--epic-id", "1", "--objective-id", "2"],
        &["create", "--status", "On Track"],
        &["create", "--epic-id", "1", "--status", "unknown"],
        &["update", "--id", ID],
        &["update", "--id", "123", "--text", "note"],
    ] {
        assert!(
            Cli::try_parse_from(
                ["shortcut", "health"]
                    .into_iter()
                    .chain(args.iter().copied())
            )
            .is_err(),
            "{args:?}"
        );
    }
}

#[tokio::test]
async fn get_and_history_work_for_both_parent_types() {
    let server = MockServer::start().await;
    for (flag, entity) in [("--epic-id", "epics"), ("--objective-id", "objectives")] {
        let base = format!("/api/v3/{entity}/42/health");
        Mock::given(method("GET"))
            .and(path(&base))
            .respond_with(ResponseTemplate::new(200).set_body_json(record()))
            .expect(2)
            .mount(&server)
            .await;
        let history = json!([record(), {"id":null,"status":"No Health","entity_type":"health"}]);
        Mock::given(method("GET"))
            .and(path(format!("{base}-history")))
            .respond_with(ResponseTemplate::new(200).set_body_json(&history))
            .expect(2)
            .mount(&server)
            .await;

        let rendered = run(&server, &["get", flag, "42"], OutputMode::Human)
            .await
            .unwrap();
        assert!(
            rendered.contains("At Risk")
                && rendered.contains(ID)
                && rendered.contains("Waiting on review")
        );
        let custom = run(
            &server,
            &["get", flag, "42"],
            OutputMode::Format("{status} {text}".into()),
        )
        .await
        .unwrap();
        assert_eq!(custom, "At Risk Waiting on review\n");
        let json = run(&server, &["history", flag, "42"], OutputMode::Json)
            .await
            .unwrap();
        assert_eq!(serde_json::from_str::<Value>(&json).unwrap(), history);
        let quiet = run(&server, &["history", flag, "42"], OutputMode::Quiet)
            .await
            .unwrap();
        assert_eq!(quiet, format!("{ID}\n"));
    }
}

#[tokio::test]
async fn creates_health_and_edits_only_provided_fields() {
    let server = MockServer::start().await;
    for (flag, entity) in [("--epic-id", "epics"), ("--objective-id", "objectives")] {
        Mock::given(method("POST"))
            .and(path(format!("/api/v3/{entity}/42/health")))
            .and(body_json(
                json!({"status":"At Risk", "text":"Waiting on review"}),
            ))
            .respond_with(ResponseTemplate::new(201).set_body_json(record()))
            .expect(1)
            .mount(&server)
            .await;
        let output = run(
            &server,
            &[
                "create",
                flag,
                "42",
                "--status",
                "At Risk",
                "--text",
                "Waiting on review",
            ],
            OutputMode::Json,
        )
        .await
        .unwrap();
        assert_eq!(serde_json::from_str::<Value>(&output).unwrap(), record());
    }
    for (field, value) in [("text", "Review complete"), ("status", "On Track")] {
        Mock::given(method("PUT"))
            .and(path(format!("/api/v3/health/{ID}")))
            .and(body_json(json!({(field): value})))
            .respond_with(ResponseTemplate::new(200).set_body_json(record()))
            .expect(1)
            .mount(&server)
            .await;
        let output = run(
            &server,
            &["update", "--id", ID, &format!("--{field}"), value],
            OutputMode::Quiet,
        )
        .await
        .unwrap();
        assert_eq!(output, format!("{ID}\n"));
    }
}

#[tokio::test]
async fn dry_run_shows_exact_body_and_never_sends() {
    let server = MockServer::start().await;
    for (args, expected, body) in [
        (
            [
                "create",
                "--objective-id",
                "42",
                "--status",
                "Off Track",
                "--dry-run",
            ],
            "POST /api/v3/objectives/42/health".to_string(),
            json!({"status":"Off Track"}),
        ),
        (
            ["update", "--id", ID, "--text", "ok", "--dry-run"],
            format!("PUT /api/v3/health/{ID}"),
            json!({"text":"ok"}),
        ),
    ] {
        let output = run(&server, &args, OutputMode::Human).await.unwrap();
        let (header, json) = output.split_once('\n').unwrap();
        assert_eq!(header, format!("[dry-run] {expected}"));
        assert_eq!(serde_json::from_str::<Value>(json).unwrap(), body);
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn forwards_shortcut_error_message() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v3/epics/42/health"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"message":"Missing epic"})))
        .expect(1)
        .mount(&server)
        .await;
    let error = run(&server, &["get", "--epic-id", "42"], OutputMode::Human)
        .await
        .unwrap_err();
    assert!(error.contains("404") && error.contains("Missing epic"));
}
