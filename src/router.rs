use std::collections::HashMap;

use crate::http::{HttpMethod, HttpRequest, HttpResponse, StatusCode};
// Simple Routing System
//
type HandlerFn = fn(&HttpRequest) -> HttpResponse;

pub struct Router {
    routes: HashMap<(HttpMethod, String), HandlerFn>,
}

impl Router {
    pub fn new() -> Self {
        Router {
            routes: HashMap::new(),
        }
    }

    /// Register a route handler
    pub fn route(&mut self, method: HttpMethod, path: &str, handler: HandlerFn) {
        self.routes.insert((method, path.to_string()), handler);
    }

    /// Find and execute the appropriate handler
    pub fn handle(&self, request: &HttpRequest) -> HttpResponse {
        let key = (request.method.clone(), request.path.clone());

        if let Some(handler) = self.routes.get(&key) {
            handler(request)
        } else {
            // No matching route Found

            HttpResponse::new(StatusCode::NotFound)
                .with_content_type("text/plain")
                .with_body(b"404 Not Found".to_vec())
        }
    }
}

// ROUTE HANDLERS
//
pub fn handle_root(_req: &HttpRequest) -> HttpResponse {
    let body = r#"<!DOCTYPE html>
        <html>
        <head><title> Rust HTTP Server</title></head>
        <body>
            <h1> Welcome to Rust HTTP Server</h1>
            <p> This server was build from scratch without external HTTP libraries. </p>
            <ul>
                <li><a href="/hello">GET /hello</a></li>
                <li><a href="/echo?message=test">GET /echo?message=test</a></li>
                <li><a href="/json">GET /json</a></li>
            </ul>
        </body>
        </html>
        "#;
    HttpResponse::new(StatusCode::Ok)
        .with_content_type("text/html")
        .with_body(body.as_bytes().to_vec())
}
pub fn handle_hello(_req: &HttpRequest) -> HttpResponse {
    HttpResponse::new(StatusCode::Ok)
        .with_content_type("text/plain")
        .with_body(b"Hello, World!".to_vec())
}

pub fn handle_echo(req: &HttpRequest) -> HttpResponse {
    if let Some(message) = req.query_params.get("message") {
        let body = format!("Echo: {}", message);

        HttpResponse::new(StatusCode::Ok)
            .with_content_type("text/plain")
            .with_body(body.into_bytes())
    } else {
        HttpResponse::new(StatusCode::BadRequest)
            .with_content_type("text/plain")
            .with_body(b"Missing 'message' query_parameter".to_vec())
    }
}

pub fn handle_json(_req: &HttpRequest) -> HttpResponse {
    let json = r#"{"status":"success","message":"Hello from Rust!","server":"RustHTTP/0.1"}"#;

    HttpResponse::new(StatusCode::Ok)
        .with_content_type("application/json")
        .with_body(json.as_bytes().to_vec())
}

pub fn handle_post_data(req: &HttpRequest) -> HttpResponse {
    let body_str = String::from_utf8_lossy(&req.body);
    let response_body = format!("Received {} bytes:\n{}", req.body.len(), body_str);

    HttpResponse::new(StatusCode::Ok)
        .with_content_type("text/plain")
        .with_body(response_body.into_bytes())
}
