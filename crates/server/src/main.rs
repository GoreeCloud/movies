// SPDX-License-Identifier: AGPL-3.0-or-later
#![forbid(unsafe_code)]

use axum::{Json, Router, routing::get};
use movies_playback::{Compatibility, negotiate, synthetic_capabilities};
use serde_json::{Value, json};
use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    process::ExitCode,
};

fn app() -> Router {
    Router::new().route("/api/v1/health", get(health))
}

async fn health() -> Json<Value> {
    Json(json!({"status":"ok","stage":"development","media_ready":false}))
}

fn loopback(port: u16) -> SocketAddr {
    SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port)
}

async fn serve(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let listener = tokio::net::TcpListener::bind(loopback(port)).await?;
    eprintln!(
        "Movies development diagnostics on {}",
        listener.local_addr()?
    );
    axum::serve(listener, app())
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [a] if a == "--version" => {
            println!("gc-movies {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        [a] if a == "--help" || a == "help" => {
            println!(
                "gc-movies (development only)\n  server start [PORT]  Loopback-only diagnostics\n  playback demo        Synthetic audio-only conversion decision\n  --version"
            );
            ExitCode::SUCCESS
        }
        [a, b] if a == "playback" && b == "demo" => {
            let mut c = synthetic_capabilities();
            c.audio = Compatibility::Incompatible;
            match negotiate(c) {
                Ok(p) => {
                    println!("{p:#?}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Decision blocked: {e:?}");
                    ExitCode::FAILURE
                }
            }
        }
        [a, b] if a == "server" && b == "start" => report(serve(8096).await),
        [a, b, p] if a == "server" && b == "start" => match p.parse::<u16>() {
            Ok(port) => report(serve(port).await),
            Err(_) => {
                eprintln!("Invalid port");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("Unknown command; run gc-movies --help");
            ExitCode::FAILURE
        }
    }
}

fn report(result: Result<(), Box<dyn std::error::Error>>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;
    #[tokio::test]
    async fn health_is_honest() {
        let response = app()
            .oneshot(
                Request::builder()
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 4096).await.unwrap();
        let value: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(value["media_ready"], false);
        assert_eq!(value["stage"], "development");
    }
    #[tokio::test]
    async fn no_private_media_routes() {
        for path in [
            "/api/v1/media/1",
            "/api/v1/libraries",
            "/api/v1/playback",
            "/",
        ] {
            let r = app()
                .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
                .await
                .unwrap();
            assert_eq!(r.status(), StatusCode::NOT_FOUND);
        }
    }
    #[tokio::test]
    async fn mutation_is_not_available() {
        let r = app()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::METHOD_NOT_ALLOWED);
    }
    #[test]
    fn bind_is_loopback() {
        assert!(loopback(8096).ip().is_loopback());
    }
}
