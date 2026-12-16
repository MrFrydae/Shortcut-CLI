use std::error::Error;

use crate::api;
use crate::out_println;
use crate::output::{OutputConfig, Table};

pub async fn run(
    desc: bool,
    client: &api::Client,
    out: &OutputConfig,
) -> Result<(), Box<dyn Error>> {
    if out.is_dry_run() {
        let path = if desc {
            "/api/v3/epics?includes_description=true"
        } else {
            "/api/v3/epics"
        };
        return out.dry_run_request::<()>("GET", path, None);
    }
    let mut req = client.list_epics();
    if desc {
        req = req.includes_description(true);
    }
    let epics = req
        .send()
        .await
        .map_err(|e| format!("Failed to list epics: {}", crate::api::format_api_error(&e)))?;

    if out.is_machine_readable() {
        out_println!(out, "{}", serde_json::to_string_pretty(&*epics)?);
        return Ok(());
    }
    if out.is_quiet() {
        for epic in epics.iter() {
            out_println!(out, "{}", epic.id);
        }
        return Ok(());
    }

    if let Some(template) = out.format_template() {
        for epic in epics.iter() {
            out_println!(out, "{}", crate::output::format_template(template, epic)?);
        }
        return Ok(());
    }

    let mut table = Table::new(vec!["ID", "Name"]);
    for epic in epics.iter() {
        table.add_row(vec![epic.id.to_string(), epic.name.clone()]);
    }
    out.write_str(format_args!("{}", table.render()))?;

    if desc {
        for epic in epics.iter() {
            if let Some(d) = &epic.description {
                out_println!(out, "  {}: {}", epic.id, d);
            }
        }
    }
    Ok(())
}
