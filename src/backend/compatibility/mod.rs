mod report;
mod store;

use crate::backend::background::run_quietly;
use crate::state::{
    AppState, Client, CompatibilityOverview, CompatibilityReport, CompatibilityReports,
    GraphicsReport,
};
use anyhow::Context;
use serde::Serialize;
use std::cell::Cell;
use std::path::Path;
use std::sync::LazyLock;
use std::time::Duration;
use ureq::Agent;

const ENDPOINT_VARIABLE: &str = "QUADRA_COMPATIBILITY_ENDPOINT";
const REPORTS_PATH: &str = "v1/reports";
const OVERVIEW_PATH: &str = "v1/overview";
const EXPORT_VERSION: u8 = 1;

static COMPATIBILITY_AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::new_with_config(
        Agent::config_builder()
            .user_agent("Quadra")
            .timeout_global(Some(Duration::from_secs(15)))
            .timeout_connect(Some(Duration::from_secs(5)))
            .max_redirects(0)
            .build(),
    )
});

thread_local! {
    static UPLOADING: Cell<bool> = const { Cell::new(false) };
}

#[derive(Serialize)]
struct Export {
    version: u8,
    reports: Vec<CompatibilityReport>,
}

struct UploadOutcome {
    sent: Vec<CompatibilityReport>,
    failure: Option<String>,
}

pub fn initialize(state: &AppState) {
    state.set_compatibility_reports(store::load());
    state.set_compatibility_host(report::host_profile());
    refresh_status(state);
    if state.compatibility_opt_in() {
        upload_pending(state);
    }
}

pub fn refresh(state: &AppState) {
    state.set_compatibility_host(report::host_profile());
    refresh_status(state);
}

pub fn refresh_community(state: &AppState) {
    let Some(endpoint) = endpoint() else {
        state.set_compatibility_community(None);
        state.set_compatibility_community_status("This build has no community database endpoint.");
        return;
    };
    state.set_compatibility_community_status("Refreshing community compatibility…");
    let state = state.clone();
    run_quietly(
        move || get_json::<CompatibilityOverview>(&format!("{endpoint}/{OVERVIEW_PATH}")),
        move |result| match result {
            Ok(overview) => {
                state.set_compatibility_community_status(format!(
                    "{} community report{}.",
                    overview.total,
                    if overview.total == 1 { "" } else { "s" }
                ));
                state.set_compatibility_community(Some(overview));
            }
            Err(error) => {
                eprintln!("Couldn't load the community compatibility overview: {error:#}");
                state.set_compatibility_community_status(
                    "The community overview couldn't be loaded. Local reports still work.",
                );
            }
        },
    );
}

pub fn record_finished(
    state: &AppState,
    client: Client,
    graphics: &GraphicsReport,
    elapsed: Duration,
    graphics_started: bool,
    stopping: bool,
    exited_cleanly: bool,
) {
    if !state.compatibility_opt_in() {
        return;
    }
    let report = if exited_cleanly || stopping {
        report::finished(state, client, graphics, elapsed, graphics_started, stopping)
    } else {
        report::crashed(state, client, graphics, elapsed, graphics_started)
    };
    record(state, report);
}

pub fn record_failed(state: &AppState, client: Client, graphics: &GraphicsReport, error: &str) {
    if !state.compatibility_opt_in() {
        return;
    }
    record(state, report::failed(state, client, graphics, error));
}

pub fn send_pending(state: &AppState) {
    if !state.compatibility_opt_in() {
        state.set_compatibility_status("Turn on sharing before sending reports.");
        return;
    }
    if endpoint().is_none() {
        refresh_status(state);
        return;
    }
    upload_pending(state);
}

pub fn delete_all(state: &AppState) -> anyhow::Result<()> {
    store::clear()?;
    state.set_compatibility_reports(CompatibilityReports::default());
    refresh_status(state);
    Ok(())
}

pub fn export(path: &Path, state: &AppState) -> anyhow::Result<()> {
    let reports = state.compatibility_reports();
    let export = Export {
        version: EXPORT_VERSION,
        reports: reports
            .entries()
            .iter()
            .map(|entry| entry.report.clone())
            .collect(),
    };
    let contents = serde_json::to_string_pretty(&export)?;
    std::fs::write(path, contents).with_context(|| format!("Couldn't write {}", path.display()))?;
    Ok(())
}

pub fn upload_available() -> bool {
    endpoint().is_some()
}

pub fn refresh_status(state: &AppState) {
    let reports = state.compatibility_reports();
    let pending = reports.pending();
    let status = if !state.compatibility_opt_in() {
        "Sharing is off. No compatibility reports are collected or uploaded.".to_owned()
    } else if endpoint().is_none() {
        "Sharing is on, but this build has no community endpoint, so reports stay on this device. You can export them for a maintainer.".to_owned()
    } else if pending == 0 {
        if reports.is_empty() {
            "Ready to record your next launch. Nothing has been sent yet.".to_owned()
        } else {
            "All local reports have been shared.".to_owned()
        }
    } else {
        format!(
            "{pending} report{} waiting to be sent.",
            if pending == 1 { "" } else { "s" }
        )
    };
    state.set_compatibility_status(status);
}

fn record(state: &AppState, report: CompatibilityReport) {
    let reports = state.compatibility_reports().push(report);
    state.set_compatibility_reports(reports.clone());
    if let Err(error) = store::save(&reports) {
        eprintln!("Couldn't save compatibility reports: {error:#}");
    }
    refresh_status(state);
    upload_pending(state);
}

fn upload_pending(state: &AppState) {
    if !state.compatibility_opt_in() {
        return;
    }
    let Some(endpoint) = endpoint() else {
        return;
    };
    let pending: Vec<CompatibilityReport> = state
        .compatibility_reports()
        .entries()
        .iter()
        .filter(|entry| !entry.uploaded)
        .map(|entry| entry.report.clone())
        .collect();
    if pending.is_empty() || UPLOADING.replace(true) {
        return;
    }

    state.set_compatibility_status("Sending compatibility reports…");
    let state = state.clone();
    run_quietly(
        move || upload(&endpoint, &pending),
        move |result| {
            UPLOADING.set(false);
            match result {
                Ok(outcome) => {
                    if !outcome.sent.is_empty() {
                        let reports = state.compatibility_reports().mark_uploaded(&outcome.sent);
                        state.set_compatibility_reports(reports.clone());
                        if let Err(error) = store::save(&reports) {
                            eprintln!("Couldn't save uploaded reports: {error:#}");
                        }
                    }
                    if outcome.failure.is_some() {
                        state.set_compatibility_status(
                            "Some compatibility reports couldn't be sent. They stay on this device for later.",
                        );
                    } else {
                        refresh_status(&state);
                    }
                }
                Err(error) => {
                    eprintln!("Couldn't send compatibility reports: {error:#}");
                    state.set_compatibility_status(
                        "The community database couldn't be reached. Reports stay on this device.",
                    );
                }
            }
        },
    );
}

fn upload(endpoint: &str, reports: &[CompatibilityReport]) -> anyhow::Result<UploadOutcome> {
    let url = format!("{endpoint}/{REPORTS_PATH}");
    let mut sent = Vec::new();
    for report in reports {
        let response = match COMPATIBILITY_AGENT
            .post(&url)
            .header("content-type", "application/json")
            .send_json(report)
        {
            Ok(response) => response,
            Err(error) => {
                return Ok(UploadOutcome {
                    sent,
                    failure: Some(format!("{error:#}")),
                });
            }
        };
        if response.status().as_u16() / 100 != 2 {
            return Ok(UploadOutcome {
                sent,
                failure: Some(format!("The server answered {}", response.status())),
            });
        }
        sent.push(report.clone());
    }
    Ok(UploadOutcome {
        sent,
        failure: None,
    })
}

fn get_json<T: serde::de::DeserializeOwned>(url: &str) -> anyhow::Result<T> {
    COMPATIBILITY_AGENT
        .get(url)
        .call()
        .and_then(|mut response| response.body_mut().read_json())
        .with_context(|| format!("Couldn't get {url}"))
}

fn endpoint() -> Option<String> {
    let configured = std::env::var(ENDPOINT_VARIABLE)
        .ok()
        .or_else(|| option_env!("QUADRA_COMPATIBILITY_ENDPOINT").map(str::to_owned))?;
    endpoint_url(&configured)
}

fn endpoint_url(value: &str) -> Option<String> {
    let url = value.trim().trim_end_matches('/').to_owned();
    let secure = url.starts_with("https://");
    let local = url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:");
    (secure || local).then_some(url)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::GraphicsReport;

    #[test]
    fn opt_out_does_not_create_reports() {
        let state = AppState::default();
        record_failed(
            &state,
            Client::Player,
            &GraphicsReport::default(),
            "Vulkan device creation failed",
        );
        assert!(state.compatibility_reports().is_empty());
    }

    #[test]
    fn the_shared_report_fixture_matches_rust() {
        use crate::state::LaunchOutcome;

        let fixture = include_str!("../../../compatibility-server/test/fixtures/report.json");
        let report: CompatibilityReport = serde_json::from_str(fixture).unwrap();
        assert_eq!(report.schema, 1);
        assert_eq!(report.client, "roblox");
        assert_eq!(report.gpu_vendor, "Unknown");
        assert_eq!(report.outcome, LaunchOutcome::ClosedBeforeGraphics);
        let serialized = serde_json::to_value(&report).unwrap();
        let expected: serde_json::Value = serde_json::from_str(fixture).unwrap();
        assert_eq!(serialized, expected);
    }

    #[test]
    fn upload_posts_one_validated_report_to_loopback() {
        use std::io::{Read, Write};
        use std::net::TcpListener;

        let state = AppState::default();
        let report = report::failed(
            &state,
            Client::Player,
            &GraphicsReport::default(),
            "Vulkan device creation failed",
        );
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = Vec::new();
            loop {
                let mut chunk = [0; 1024];
                let read = stream.read(&mut chunk).unwrap();
                buffer.extend_from_slice(&chunk[..read]);
                let text = String::from_utf8_lossy(&buffer);
                if let Some(headers_end) = text.find("\r\n\r\n") {
                    let content_length = text[..headers_end]
                        .lines()
                        .find_map(|line| {
                            line.strip_prefix("content-length: ")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if buffer.len() >= headers_end + 4 + content_length {
                        break;
                    }
                }
            }
            let request = String::from_utf8_lossy(&buffer);
            assert!(request.starts_with("POST /v1/reports HTTP/1.1"));
            assert!(request.contains("\"gpu_vendor\""));
            stream
                .write_all(b"HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
        });

        let outcome = upload(&format!("http://{address}"), &[report]).unwrap();
        server.join().unwrap();
        assert_eq!(outcome.sent.len(), 1);
        assert!(outcome.failure.is_none());
    }

    #[test]
    fn only_https_or_loopback_endpoints_are_accepted() {
        assert_eq!(
            endpoint_url("https://compatibility.example/"),
            Some("https://compatibility.example".to_owned())
        );
        assert_eq!(
            endpoint_url("http://127.0.0.1:8787"),
            Some("http://127.0.0.1:8787".to_owned())
        );
        assert_eq!(endpoint_url("http://example.com"), None);
        assert_eq!(endpoint_url("file:///tmp/reports"), None);
        assert_eq!(endpoint_url(""), None);
    }

    #[test]
    fn exports_contain_only_reports() {
        let reports = CompatibilityReports::default();
        let export = Export {
            version: EXPORT_VERSION,
            reports: reports
                .entries()
                .iter()
                .map(|entry| entry.report.clone())
                .collect(),
        };
        let json = serde_json::to_value(export).unwrap();
        assert_eq!(json["version"], 1);
        assert_eq!(json["reports"].as_array().unwrap().len(), 0);
        assert!(json.get("settings").is_none());
    }
}
