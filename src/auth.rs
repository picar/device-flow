use std::thread;
use std::time::Duration;

use reqwest::blocking::Client;
use serde::Deserialize;

const DEVICE_CODE_URL: &str = "https://oauth2.googleapis.com/device/code";
const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const DEVICE_GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";

#[derive(Deserialize)]
pub struct DeviceCodeResponse {
    pub device_code: String,
    pub user_code: String,
    pub verification_url: String,
    pub interval: u64,
}

#[derive(Deserialize)]
pub struct TokenResponse {
    pub id_token: String,
    pub refresh_token: Option<String>,
}

#[derive(Deserialize)]
struct PollResponse {
    id_token: Option<String>,
    refresh_token: Option<String>,
    error: Option<String>,
}

pub fn request_device_code(
    client: &Client,
    client_id: &str,
    scopes: &str,
) -> Result<DeviceCodeResponse, String> {
    let resp = client
        .post(DEVICE_CODE_URL)
        .form(&[
            ("client_id", client_id),
            ("scope", scopes),
            ("access_type", "offline"),
        ])
        .send()
        .map_err(|e| format!("Request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("Device code request failed ({status}): {body}"));
    }

    resp.json::<DeviceCodeResponse>()
        .map_err(|e| format!("Failed to parse device code response: {e}"))
}

pub fn poll_for_token(
    client: &Client,
    client_id: &str,
    client_secret: &str,
    device_code: &str,
    interval: u64,
) -> Result<TokenResponse, String> {
    let mut wait = interval;

    loop {
        thread::sleep(Duration::from_secs(wait));

        let resp = client
            .post(TOKEN_URL)
            .form(&[
                ("client_id", client_id),
                ("client_secret", client_secret),
                ("device_code", device_code),
                ("grant_type", DEVICE_GRANT_TYPE),
            ])
            .send()
            .map_err(|e| format!("Token request failed: {e}"))?;

        let poll: PollResponse = resp
            .json()
            .map_err(|e| format!("Failed to parse token response: {e}"))?;

        if let Some(id_token) = poll.id_token {
            return Ok(TokenResponse {
                id_token,
                refresh_token: poll.refresh_token,
            });
        }

        match poll.error.as_deref() {
            Some("authorization_pending") => continue,
            Some("slow_down") => {
                wait += 5;
                continue;
            }
            Some("expired_token") => return Err("Device code expired. Please run again.".into()),
            Some("access_denied") => return Err("Authorization was denied by the user.".into()),
            Some(other) => return Err(format!("Unexpected error from Google: {other}")),
            None => return Err("Unexpected empty response from token endpoint.".into()),
        }
    }
}

pub fn refresh_access_token(
    client: &Client,
    client_id: &str,
    client_secret: &str,
    refresh_token: &str,
) -> Result<TokenResponse, String> {
    let resp = client
        .post(TOKEN_URL)
        .form(&[
            ("client_id", client_id),
            ("client_secret", client_secret),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .map_err(|e| format!("Refresh request failed: {e}"))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().unwrap_or_default();
        return Err(format!("Token refresh failed ({status}): {body}"));
    }

    resp.json::<TokenResponse>()
        .map_err(|e| format!("Failed to parse refresh token response: {e}"))
}
