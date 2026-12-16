use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use crate::DOC_UUID;
use crate::support::doc_json;
use shortcut_cli::{api, commands::doc};

#[tokio::test]
async fn get_doc() {
    let out = crate::support::make_output();
    let server = MockServer::start().await;

    let body = doc_json(DOC_UUID, Some("My Document"), Some("# Hello\nWorld"));

    Mock::given(method("GET"))
        .and(path(format!("/api/v3/documents/{DOC_UUID}")))
        .and(query_param("content_format", "markdown"))
        .respond_with(ResponseTemplate::new(200).set_body_json(&body))
        .expect(1)
        .mount(&server)
        .await;

    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = doc::DocArgs {
        action: doc::DocAction::Get {
            id: DOC_UUID.to_string(),
            content_format: api::types::GetDocContentFormat::Markdown,
        },
    };
    let result = doc::run(&args, &client, &out).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn get_doc_not_found() {
    let out = crate::support::make_output();
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(format!("/api/v3/documents/{DOC_UUID}")))
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = doc::DocArgs {
        action: doc::DocAction::Get {
            id: DOC_UUID.to_string(),
            content_format: api::types::GetDocContentFormat::Markdown,
        },
    };
    let result = doc::run(&args, &client, &out).await;
    assert!(result.is_err());
}

#[tokio::test]
async fn html_get_requests_and_displays_html() {
    use shortcut_cli::output::{ColorMode, OutputConfig, OutputMode};
    let (out, buf) = OutputConfig::with_buffer(OutputMode::Human, ColorMode::Never);
    let server = MockServer::start().await;
    let mut body = doc_json(DOC_UUID, Some("Doc"), Some("# Heading"));
    body["content_html"] = serde_json::json!("<h1>Heading</h1>");
    Mock::given(method("GET"))
        .and(path(format!("/api/v3/documents/{DOC_UUID}")))
        .and(query_param("content_format", "html"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .expect(1)
        .mount(&server)
        .await;
    let client = api::client_with_token("test-token", &server.uri()).unwrap();
    let args = doc::DocArgs {
        action: doc::DocAction::Get {
            id: DOC_UUID.to_string(),
            content_format: api::types::GetDocContentFormat::Html,
        },
    };
    doc::run(&args, &client, &out).await.unwrap();
    let text = String::from_utf8(buf.lock().unwrap().clone()).unwrap();
    assert!(text.contains("<h1>Heading</h1>"));
    assert!(!text.contains("# Heading"));
}
