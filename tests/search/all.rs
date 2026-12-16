use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::make_query;
use crate::support::{search_epic_result_json, search_story_result_json};
use shortcut_cli::{api, commands::search};

#[tokio::test]
async fn search_all_with_results() {
    let out = crate::support::make_output();
    let server = MockServer::start().await;

    let body = serde_json::json!({
        "stories": {
            "data": [search_story_result_json(1, "Login bug", "bug")],
            "next": null,
            "total": 1,
        },
        "epics": {
            "data": [search_epic_result_json(10, "Authentication")],
            "next": null,
            "total": 1,
        },
    });

    Mock::given(method("GET"))
        .and(path("/api/v3/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&body))
        .expect(1)
        .mount(&server)
        .await;

    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = search::SearchArgs {
        action: search::SearchAction::All(make_query("login")),
    };
    let result = search::run(&args, &client, &out).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn search_all_empty() {
    let out = crate::support::make_output();
    let server = MockServer::start().await;

    let body = serde_json::json!({});

    Mock::given(method("GET"))
        .and(path("/api/v3/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&body))
        .expect(1)
        .mount(&server)
        .await;

    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = search::SearchArgs {
        action: search::SearchAction::All(make_query("nonexistent")),
    };
    let result = search::run(&args, &client, &out).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn requests_all_supported_entities_and_honors_output_mode() {
    use crate::support::{search_iteration_result_json, search_objective_result_json};
    use serde_json::json;
    use shortcut_cli::output::{ColorMode, OutputConfig, OutputMode};

    let server = MockServer::start().await;
    let page = |item| json!({"data": [item], "next": null, "total": 1});
    let iteration = search_iteration_result_json(
        3,
        "Sprint",
        "started",
        "2024-01-01T00:00:00Z",
        "2024-01-14T00:00:00Z",
    );
    let body = json!({
        "stories": page(search_story_result_json(1, "Bug", "bug")),
        "epics": page(search_epic_result_json(2, "Epic")),
        "iterations": page(iteration),
        "milestones": page(search_objective_result_json(4, "Goal", "to do")),
    });
    Mock::given(method("GET"))
        .and(path("/api/v3/search"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(2)
        .mount(&server)
        .await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = search::SearchArgs {
        action: search::SearchAction::All(make_query("plan")),
    };
    for (mode, expected) in [
        (OutputMode::Quiet, "1\n2\n3\n4\n"),
        (
            OutputMode::Format("{id} {name}".into()),
            "1 Bug\n2 Epic\n3 Sprint\n4 Goal\n",
        ),
    ] {
        let (out, buf) = OutputConfig::with_buffer(mode, ColorMode::Never);
        search::run(&args, &client, &out).await.unwrap();
        assert_eq!(
            String::from_utf8(buf.lock().unwrap().clone()).unwrap(),
            expected
        );
    }
    for req in server.received_requests().await.unwrap() {
        let mut types: Vec<_> = req
            .url
            .query_pairs()
            .filter(|(key, _)| key == "entity_types")
            .map(|(_, v)| v.into_owned())
            .collect();
        types.sort();
        assert_eq!(types, ["epic", "iteration", "objective", "story"]);
    }
}
