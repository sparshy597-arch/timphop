//! Gemini CLI and Antigravity quotas.

use chrono::{DateTime, Utc};
use reqwest::blocking::Client;
use serde_json::Value;
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

use super::{Provider, ProviderUsage, Window, auth, home, ready, sign_in, unavailable};

pub(super) fn fetch_gemini(client: &Client, antigravity: bool) -> ProviderUsage {
    // Antigravity and Gemini CLI have distinct accounts and quotas. Prefer the
    // running desktop app's own local quota service when it is available.
    if antigravity {
        // A failed IDE query must not fall through to another client's account
        // or claim that signing into Gemini CLI would repair Antigravity.
        return fetch_antigravity().unwrap_or_else(unavailable);
    }
    let config = env::var_os("GEMINI_CLI_HOME").map(PathBuf::from);
    let home = home();
    let Some(path) = auth::gemini_path(config.as_deref(), home.as_deref()) else {
        return unavailable();
    };
    fetch_gemini_cli_at(
        client,
        &path,
        "https://cloudcode-pa.googleapis.com/v1internal",
    )
}

pub(super) fn fetch_gemini_cli_at(client: &Client, path: &Path, endpoint: &str) -> ProviderUsage {
    let auth = match auth::read_credentials(path, Provider::Gemini) {
        Ok(value) => value,
        Err(state) => {
            return ProviderUsage {
                state,
                ..Default::default()
            };
        }
    };
    let Some(token) = auth
        .get("access_token")
        .and_then(Value::as_str)
        .filter(|token| !token.is_empty())
    else {
        return sign_in();
    };
    if auth
        .get("expiry_date")
        .and_then(Value::as_i64)
        .is_some_and(|expiry_ms| expiry_ms <= Utc::now().timestamp_millis())
    {
        return sign_in();
    }
    let Ok(response) = client
        .post(format!("{endpoint}:loadCodeAssist"))
        .bearer_auth(token)
        .header("Content-Type", "application/json")
        .body(r#"{"metadata":{"ideType":"GEMINI_CLI","pluginType":"GEMINI"}}"#)
        .send()
    else {
        return unavailable();
    };
    let project = match auth::response_json(response, Provider::Gemini) {
        Ok(value) => value,
        Err(state) => {
            return ProviderUsage {
                state,
                ..Default::default()
            };
        }
    };
    let body = project
        .get("cloudaicompanionProject")
        .and_then(Value::as_str)
        .map_or_else(
            || "{}".to_owned(),
            |project| serde_json::json!({"project": project}).to_string(),
        );
    let Ok(response) = client
        .post(format!("{endpoint}:retrieveUserQuota"))
        .bearer_auth(token)
        .header("Content-Type", "application/json")
        .body(body)
        .send()
    else {
        return unavailable();
    };
    let value = match auth::response_json(response, Provider::Gemini) {
        Ok(value) => value,
        Err(state) => {
            return ProviderUsage {
                state,
                ..Default::default()
            };
        }
    };
    let windows = parse_gemini(&value);
    if windows.is_empty() {
        unavailable()
    } else {
        ready(windows)
    }
}

pub(super) fn fetch_antigravity() -> Option<ProviderUsage> {
    let daemon = home()?.join(".gemini/antigravity/daemon");
    let mut files = fs::read_dir(daemon)
        .ok()?
        .flatten()
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with("hub_") && name.ends_with(".json"))
        })
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .collect::<Vec<_>>();
    files.sort_unstable_by_key(|(modified, _)| std::cmp::Reverse(*modified));
    let client = Client::builder()
        .timeout(Duration::from_millis(700))
        .danger_accept_invalid_certs(true)
        .build()
        .ok()?;
    for (_, path) in files.into_iter().take(8) {
        let Ok(contents) = fs::read(path) else {
            continue;
        };
        let Ok(info) = serde_json::from_slice::<Value>(&contents) else {
            continue;
        };
        let Some(token) = info.get("csrfToken").and_then(Value::as_str) else {
            continue;
        };
        if token.is_empty() || token.len() > 512 {
            continue;
        }
        for (scheme, port) in [
            ("https", info.get("httpsPort").and_then(Value::as_u64)),
            ("http", info.get("httpPort").and_then(Value::as_u64)),
        ] {
