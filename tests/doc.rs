mod support;

#[path = "doc/create.rs"]
mod create;
#[path = "doc/delete.rs"]
mod delete;
#[path = "doc/epics.rs"]
mod epics;
#[path = "doc/get.rs"]
mod get;
#[path = "doc/link.rs"]
mod link;
#[path = "doc/list.rs"]
mod list;
#[path = "doc/unlink.rs"]
mod unlink;
#[path = "doc/update.rs"]
mod update;

pub const DOC_UUID: &str = "aaaaaaaa-bbbb-cccc-dddd-eeeeeeeeeeee";
pub const DOC_UUID2: &str = "11111111-2222-3333-4444-555555555555";

#[tokio::test]
async fn previews_use_document_routes_and_explicit_formats_without_network_access() {
    use clap::Parser;
    use serde_json::{Value, json};
    use shortcut_cli::cli::{Cli, Command};
    use shortcut_cli::{api, commands::doc};
    use wiremock::MockServer;

    let server = MockServer::start().await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let route = format!("/api/v3/documents/{DOC_UUID}");
    for (args, expected, body) in [
        (
            &["create", "--title", "T", "--content", "# Heading"][..],
            "POST /api/v3/documents".to_owned(),
            Some(json!({"title":"T","content":"# Heading","content_format":"markdown"})),
        ),
        (
            &[
                "update",
                "--id",
                DOC_UUID,
                "--content",
                "<p>Body</p>",
                "--content-format",
                "html",
            ],
            format!("PUT {route}"),
            Some(json!({"content":"<p>Body</p>","content_format":"html"})),
        ),
        (
            &["get", "--id", DOC_UUID],
            format!("GET {route}?content_format=markdown"),
            None,
        ),
        (
            &["delete", "--id", DOC_UUID],
            format!("DELETE {route}"),
            None,
        ),
        (
            &["link", "--doc-id", DOC_UUID, "--epic-id", "42"],
            format!("PUT {route}/epics/42"),
            None,
        ),
        (
            &["unlink", "--doc-id", DOC_UUID, "--epic-id", "42"],
            format!("DELETE {route}/epics/42"),
            None,
        ),
        (&["list"], "GET /api/v3/documents".to_owned(), None),
        (
            &["epics", "--id", DOC_UUID],
            format!("GET {route}/epics"),
            None,
        ),
    ] {
        let Command::Doc(cmd) =
            Cli::try_parse_from(["shortcut", "doc"].into_iter().chain(args.iter().copied()))
                .unwrap()
                .command
        else {
            unreachable!()
        };
        let (out, buf) = support::make_dry_run_output();
        doc::run(&cmd, &client, &out).await.unwrap();
        let text = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
        let (header, payload) = text.split_once('\n').unwrap();
        assert_eq!(header, format!("[dry-run] {expected}"));
        match body {
            Some(body) => assert_eq!(serde_json::from_str::<Value>(payload).unwrap(), body),
            None => assert!(payload.is_empty()),
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
