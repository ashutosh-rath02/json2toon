use axum::{
    extract::Json,
    http::StatusCode,
    response::{Html, Json as ResponseJson},
    routing::{get, post},
    Router,
};
use json2toon_rs::{decode, encode, DecoderOptions, EncoderOptions};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
struct EncodeRequest {
    json: Value,
    #[serde(default)]
    options: EncoderOptionsRequest,
}

#[derive(Deserialize, Default)]
struct EncoderOptionsRequest {
    indent: Option<usize>,
    delimiter: Option<String>,
}

#[derive(Serialize)]
struct EncodeResponse {
    toon: String,
    json_tokens: Option<usize>,
    toon_tokens: Option<usize>,
}

#[derive(Deserialize)]
struct DecodeRequest {
    toon: String,
    #[serde(default)]
    options: DecoderOptionsRequest,
}

#[derive(Deserialize, Default)]
struct DecoderOptionsRequest {
    indent: Option<usize>,
    strict: Option<bool>,
}

#[derive(Serialize)]
struct DecodeResponse {
    json: Value,
    json_tokens: Option<usize>,
    toon_tokens: Option<usize>,
}

#[derive(Deserialize)]
struct CountTokensRequest {
    text: String,
}

#[derive(Serialize)]
struct CountTokensResponse {
    tokens: usize,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(serve_index))
        .route("/api/encode", post(handle_encode))
        .route("/api/decode", post(handle_decode))
        .route("/api/count-tokens", post(handle_count_tokens))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("🚀 Server running at http://{}", addr);
    println!("📝 Open http://localhost:3000 in your browser");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn serve_index() -> Html<&'static str> {
    Html(include_str!("../static/index.html"))
}

async fn handle_encode(
    Json(req): Json<EncodeRequest>,
) -> Result<ResponseJson<EncodeResponse>, (StatusCode, ResponseJson<ErrorResponse>)> {
    let encoder_options = EncoderOptions {
        indent: req.options.indent.unwrap_or(2),
        delimiter: match req.options.delimiter.as_deref() {
            Some("tab") => json2toon_rs::Delimiter::Tab,
            Some("pipe") => json2toon_rs::Delimiter::Pipe,
            _ => json2toon_rs::Delimiter::Comma,
        },
    };

    let toon = encode(&req.json, &encoder_options);

    // Estimate tokens (simple approximation: ~4 chars per token)
    let json_str = match serde_json::to_string(&req.json) {
        Ok(s) => s,
        Err(e) => {
            let error_response = ErrorResponse {
                error: format!("Failed to serialize JSON: {}", e),
            };
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                ResponseJson(error_response),
            ));
        }
    };
    let json_tokens = estimate_tokens(&json_str);
    let toon_tokens = estimate_tokens(&toon);

    Ok(ResponseJson(EncodeResponse {
        toon,
        json_tokens: Some(json_tokens),
        toon_tokens: Some(toon_tokens),
    }))
}

async fn handle_decode(
    Json(req): Json<DecodeRequest>,
) -> Result<ResponseJson<DecodeResponse>, (StatusCode, ResponseJson<ErrorResponse>)> {
    let decoder_options = DecoderOptions {
        indent: req.options.indent.unwrap_or(2),
        strict: req.options.strict.unwrap_or(true),
    };

    match decode(&req.toon, &decoder_options) {
        Ok(json) => {
            let json_str = match serde_json::to_string(&json) {
                Ok(s) => s,
                Err(e) => {
                    let error_response = ErrorResponse {
                        error: format!("Failed to serialize JSON: {}", e),
                    };
                    return Err((
                        StatusCode::INTERNAL_SERVER_ERROR,
                        ResponseJson(error_response),
                    ));
                }
            };
            let json_tokens = estimate_tokens(&json_str);
            let toon_tokens = estimate_tokens(&req.toon);

            Ok(ResponseJson(DecodeResponse {
                json,
                json_tokens: Some(json_tokens),
                toon_tokens: Some(toon_tokens),
            }))
        }
        Err(e) => {
            let error_response = ErrorResponse {
                error: format!("{}", e),
            };
            Err((StatusCode::BAD_REQUEST, ResponseJson(error_response)))
        }
    }
}

async fn handle_count_tokens(
    Json(req): Json<CountTokensRequest>,
) -> Result<ResponseJson<CountTokensResponse>, (StatusCode, ResponseJson<ErrorResponse>)> {
    let tokens = estimate_tokens(&req.text);
    Ok(ResponseJson(CountTokensResponse { tokens }))
}

// Simple token estimation (approximates cl100k_base)
// For production, consider using a proper tiktoken library
// This matches the client-side algorithm for consistency
fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return 0;
    }

    // Count words and characters (similar to client-side)
    let words: Vec<&str> = trimmed
        .split_whitespace()
        .filter(|w| !w.is_empty())
        .collect();

    let mut token_count = 0;

    // Count tokens for each word (similar to client-side logic)
    for word in words {
        // Base token for the word
        token_count += 1;

        // Additional tokens for special characters
        let special_chars: usize = word
            .chars()
            .filter(|c| {
                matches!(
                    c,
                    '{' | '}'
                        | '['
                        | ']'
                        | ':'
                        | ','
                        | '.'
                        | '"'
                        | '\''
                        | '`'
                        | '~'
                        | '!'
                        | '@'
                        | '#'
                        | '$'
                        | '%'
                        | '^'
                        | '&'
                        | '*'
                        | '('
                        | ')'
                        | '_'
                        | '+'
                        | '-'
                        | '='
                        | '\\'
                        | '|'
                        | '<'
                        | '>'
                        | '?'
                        | '/'
                )
            })
            .count();
        token_count += (special_chars as f64 * 0.5).ceil() as usize;

        // Very long words may be split
        if word.len() > 20 {
            token_count += ((word.len() - 20) as f64 / 10.0).ceil() as usize;
        }
    }

    // Add tokens for structural elements (newlines)
    let newlines = trimmed.matches('\n').count();
    token_count += (newlines as f64 * 0.3).ceil() as usize;

    token_count.max(1)
}
