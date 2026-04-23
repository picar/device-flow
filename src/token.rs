use chrono::{DateTime, Local};
use jsonwebtoken::{decode, decode_header, Algorithm, DecodingKey, Validation};
use reqwest::blocking::Client;
use serde::Deserialize;
use serde_json::Value;

const JWKS_URL: &str = "https://www.googleapis.com/oauth2/v3/certs";

#[derive(Deserialize)]
struct Jwk {
    kid: String,
    n: String,
    e: String,
}

#[derive(Deserialize)]
struct Jwks {
    keys: Vec<Jwk>,
}

fn fetch_jwks(client: &Client) -> Result<Jwks, String> {
    client
        .get(JWKS_URL)
        .send()
        .map_err(|e| format!("Failed to fetch Google JWKS: {e}"))?
        .json::<Jwks>()
        .map_err(|e| format!("Failed to parse JWKS: {e}"))
}

pub fn verify_and_decode(
    id_token: &str,
    client_id: &str,
    client: &Client,
) -> Result<Value, String> {
    let header = decode_header(id_token)
        .map_err(|e| format!("Failed to decode JWT header: {e}"))?;

    let kid = header
        .kid
        .ok_or_else(|| "JWT header missing 'kid' field".to_string())?;

    let jwks = fetch_jwks(client)?;

    let jwk = jwks
        .keys
        .iter()
        .find(|k| k.kid == kid)
        .ok_or_else(|| format!("No matching JWKS key found for kid '{kid}'"))?;

    let decoding_key = DecodingKey::from_rsa_components(&jwk.n, &jwk.e)
        .map_err(|e| format!("Failed to construct RSA decoding key: {e}"))?;

    let mut validation = Validation::new(Algorithm::RS256);
    validation.set_audience(&[client_id]);
    validation.set_issuer(&["accounts.google.com", "https://accounts.google.com"]);

    decode::<Value>(id_token, &decoding_key, &validation)
        .map(|data| data.claims)
        .map_err(|e| format!("JWT signature verification failed: {e}"))
}

pub fn print_claims(claims: &Value) {
    let obj = match claims.as_object() {
        Some(o) => o,
        None => {
            println!("{claims}");
            return;
        }
    };

    let timestamp_keys = ["exp", "iat", "auth_time"];

    for (key, value) in obj {
        if timestamp_keys.contains(&key.as_str()) {
            if let Some(ts) = value.as_i64() {
                if let Some(dt) = DateTime::from_timestamp(ts, 0) {
                    let local: DateTime<Local> = dt.into();
                    println!("  {key}: {}", local.format("%Y-%m-%d %H:%M:%S %Z"));
                    continue;
                }
            }
        }
        println!("  {key}: {value}");
    }
}
