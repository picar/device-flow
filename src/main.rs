mod auth;
mod token;

use std::fs;
use std::path::PathBuf;

use clap::Parser;
use reqwest::blocking::Client;

#[derive(Parser)]
#[command(name = "device-flow", about = "Authenticate with Google via Device Flow and display the JWT token")]
struct Args {
    /// Google OAuth2 client ID
    #[arg(long, env = "GOOGLE_CLIENT_ID")]
    client_id: String,

    /// Google OAuth2 client secret
    #[arg(long, env = "GOOGLE_CLIENT_SECRET")]
    client_secret: String,

    /// OAuth2 scopes (space-separated)
    #[arg(long, default_value = "openid email profile")]
    scopes: String,

    /// Use the saved refresh token instead of running the device flow
    #[arg(long, default_value_t = false)]
    refresh_token: bool,
}

fn refresh_token_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home)
        .join(".config")
        .join("device-flow")
        .join("refresh_token")
}

fn save_refresh_token(token: &str) {
    let path = refresh_token_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    match fs::write(&path, token) {
        Ok(()) => println!("Refresh token saved to {}", path.display()),
        Err(e) => eprintln!("Warning: could not save refresh token to {}: {e}", path.display()),
    }
}

fn load_refresh_token() -> Result<String, String> {
    let path = refresh_token_path();
    fs::read_to_string(&path)
        .map(|s| s.trim().to_string())
        .map_err(|_| format!(
            "No saved refresh token at {}. Run without --refresh-token first.",
            path.display()
        ))
}

fn main() {
    let args = Args::parse();
    let client = Client::new();

    let token_resp = if args.refresh_token {
        let rt = load_refresh_token().unwrap_or_else(|e| {
            eprintln!("Error: {e}");
            std::process::exit(1);
        });
        let mut resp =
            auth::refresh_access_token(&client, &args.client_id, &args.client_secret, &rt)
                .unwrap_or_else(|e| {
                    eprintln!("Error: {e}");
                    std::process::exit(1);
                });
        if let Some(new_rt) = &resp.refresh_token {
            save_refresh_token(new_rt);
        } else {
            resp.refresh_token = Some(rt);
        }
        resp
    } else {
        let device_code_resp =
            auth::request_device_code(&client, &args.client_id, &args.scopes)
                .unwrap_or_else(|e| {
                    eprintln!("Error: {e}");
                    std::process::exit(1);
                });

        println!("Open : {}", device_code_resp.verification_url);
        println!("Code : {}", device_code_resp.user_code);
        println!("Waiting for authorization...");

        let resp = auth::poll_for_token(
            &client,
            &args.client_id,
            &args.client_secret,
            &device_code_resp.device_code,
            device_code_resp.interval,
        )
        .unwrap_or_else(|e| {
            eprintln!("Error: {e}");
            std::process::exit(1);
        });

        if let Some(rt) = &resp.refresh_token {
            save_refresh_token(rt);
        }

        resp
    };

    let claims =
        token::verify_and_decode(&token_resp.id_token, &args.client_id, &client)
            .unwrap_or_else(|e| {
                eprintln!("Error: {e}");
                std::process::exit(1);
            });

    println!();
    println!("Signature verified (RS256, Google JWKS)");
    println!();
    println!("=== Token Claims ===");
    token::print_claims(&claims);

    println!();
    println!("=== Raw id_token ===");
    println!("{}", token_resp.id_token);

    if let Some(rt) = &token_resp.refresh_token {
        println!();
        println!("=== Refresh Token ===");
        println!("{rt}");
    }
}
