use std::error::Error;

use crate::api;
use crate::out_println;
use crate::output::OutputConfig;

pub async fn run(
    id: &str,
    confirm: bool,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let doc_id: uuid::Uuid = id
        .parse()
        .map_err(|e| format!("Invalid document UUID: {e}"))?;

    if out.is_dry_run() {
        return out.dry_run_request::<serde_json::Value>(
            "DELETE",
            &format!("/api/v3/documents/{doc_id}"),
            None,
        );
    }

    if !confirm {
        return Err("Deleting a document is irreversible. Pass --confirm to proceed.".into());
    }

    let doc = client
        .get_doc()
        .doc_public_id(doc_id)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Failed to get document: {}",
                crate::api::format_api_error(&e)
            )
        })?;

    let title = doc.title.as_deref().unwrap_or("(untitled)").to_string();

    client
        .delete_doc()
        .doc_public_id(doc_id)
        .body_map(|b| b)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Failed to delete document: {}",
                crate::api::format_api_error(&e)
            )
        })?;

    if out.is_quiet() {
        return Ok(());
    }

    out_println!(out, "Deleted document {id} - {title}");
    Ok(())
}
