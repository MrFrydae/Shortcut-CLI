use std::error::Error;

use crate::api;
use crate::out_println;
use crate::output::OutputConfig;

pub async fn run(
    doc_id: &str,
    epic_id: i64,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    let doc_uuid: uuid::Uuid = doc_id
        .parse()
        .map_err(|e| format!("Invalid document UUID: {e}"))?;

    if out.is_dry_run() {
        return out.dry_run_request::<serde_json::Value>(
            "PUT",
            &format!("/api/v3/documents/{doc_uuid}/epics/{epic_id}"),
            None,
        );
    }

    client
        .link_document_to_epic()
        .doc_public_id(doc_uuid)
        .epic_public_id(epic_id)
        .send()
        .await
        .map_err(|e| {
            format!(
                "Failed to link document to epic: {}",
                crate::api::format_api_error(&e)
            )
        })?;

    if out.is_quiet() {
        return Ok(());
    }

    out_println!(out, "Linked document {doc_id} to epic {epic_id}");
    Ok(())
}
