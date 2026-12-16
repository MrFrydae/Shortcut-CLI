mod support;

#[path = "search/all.rs"]
mod all;
#[path = "search/documents.rs"]
mod documents;
#[path = "search/epics.rs"]
mod epics;
#[path = "search/iterations.rs"]
mod iterations;
#[path = "search/milestones.rs"]
mod milestones;
#[path = "search/objectives.rs"]
mod objectives;
#[path = "search/stories.rs"]
mod stories;

pub fn make_query(query: &str) -> shortcut_cli::commands::search::SearchQueryArgs {
    shortcut_cli::commands::search::SearchQueryArgs {
        query: query.to_string(),
        page_size: 25,
        next: None,
        desc: false,
    }
}

#[test]
fn page_size_must_match_shortcut_limits() {
    use clap::Parser;
    use shortcut_cli::cli::Cli;
    for (size, valid) in [("0", false), ("1", true), ("250", true), ("251", false)] {
        assert_eq!(
            Cli::try_parse_from(["shortcut", "search", "stories", "bugs", "--page-size", size])
                .is_ok(),
            valid
        );
    }
}

#[tokio::test]
async fn accepts_next_paths_and_raw_cursors_without_changing_the_request() {
    use clap::Parser;
    use shortcut_cli::cli::{Cli, Command};
    use shortcut_cli::{api, commands::search};
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let page = serde_json::json!({"data":[],"total":0,"next":null});
    for command in [
        "stories",
        "epics",
        "iterations",
        "milestones",
        "objectives",
        "documents",
        "all",
    ] {
        let route = if command == "all" {
            "/api/v3/search".into()
        } else {
            format!("/api/v3/search/{command}")
        };
        let query = if command == "documents" {
            "title"
        } else {
            "query"
        };
        let response = if command == "all" {
            serde_json::json!({})
        } else {
            page.clone()
        };
        Mock::given(method("GET"))
            .and(path(&route))
            .and(query_param(query, "original"))
            .and(query_param("page_size", "25"))
            .and(query_param("next", "a+b/c=="))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .expect(3)
            .mount(&server)
            .await;
        for cursor in [
            "a+b/c==".into(),
            format!("{route}?{query}=ignored&next=a%2Bb%2Fc%3D%3D&page_size=100"),
            format!("https://example.invalid{route}?next=a%2Bb%2Fc%3D%3D"),
        ] {
            let cli =
                Cli::try_parse_from(["shortcut", "search", command, "original", "--next", &cursor])
                    .unwrap();
            let Command::Search(args) = cli.command else {
                unreachable!()
            };
            search::run(&args, &client, &support::make_output())
                .await
                .unwrap();
        }
    }
}

#[tokio::test]
async fn malformed_next_links_fail_without_sending_requests() {
    use shortcut_cli::{api, commands::search};
    let server = wiremock::MockServer::start().await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    for link in [
        "",
        "/api/v3/search/stories?query=bugs",
        "?next=",
        "?next=one&next=two",
    ] {
        let mut q = make_query("test");
        q.next = Some(link.into());
        let args = search::SearchArgs {
            action: search::SearchAction::Stories(q),
        };
        let err = search::run(&args, &client, &support::make_output())
            .await
            .unwrap_err();
        assert!(err.to_string().contains("--next"));
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
