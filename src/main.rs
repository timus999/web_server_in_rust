// Phase 1: Basic Synchronous TCP Echo Server
//
// This server demonstrates fundamental Rust concepts:
// - Ownership and borrowing with network sockets
// - Error handling with Result<T, E>
// - Working with buffers and slices
// - Pattern matching and the ? operator
//
use my_web_server::Router;
use my_web_server::{http::*, router::*};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;
// Handles a single client connection by echoing all received data back
//
// Key Rust concepts demonstrated:
// - Mutable borrowing (&mut stream)
// - Buffer management with arrays
// - Error propagation with ?
// - Slice operations
pub fn handle_client(mut stream: TcpStream, router: &Router) {
    // Get peer address for logging ( demonstrates Result handling )
    let peer_addr = stream.peer_addr().ok();
    // println!("[INFO] New connection from {}", peer_addr);

    // // Stack-allocated buffer ( demonstrates fixed-sized arrays)
    // // Using [0u8; BUFFER_SIZE] initializes all bytes to 0
    // let mut buffer = [0u8; BUFFER_SIZE];

    // // Echo loop: read data and write it back
    // loop {
    //     // Read data into buffer
    //     // read() returns Result<usize, Error> where usize is bytes read

    //     match stream.read(&mut buffer) {
    //         Ok(0) => {
    //             // 0 bytes means client closed connection (EOF)
    //             println!("[INFO] Client {} disconnected", peer_addr);
    //             break;
    //         }
    //         Ok(bytes_read) => {
    //             // successfully read data - echo it back
    //             println!("[DEBUG] Received {} bytes from {}", bytes_read, peer_addr);
    //             // Write the data back ( only the portion we read: &buffer[..bytes_read])
    //             // This demonstrates slice operations [start..end]
    //             //
    //             match stream.write_all(&buffer[..bytes_read]) {
    //                 Ok(_) => {
    //                     // Ensure data is sent immediately (good for interactive protocols)
    //                     stream.flush()?;
    //                     println!("[DEBUG] Echoed {} bytes to {}", bytes_read, peer_addr);
    //                 }
    //                 Err(e) => {
    //                     eprintln!("[ERROR] Failed to write to {}: {}", peer_addr, e);
    //                     break;
    //                 }
    //             }
    //         }
    //         Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
    //             // non-blocking read would return this ( not relevant for sync server)
    //             continue;
    //         }

    //         Err(ref e) if e.kind() == ErrorKind::Interrupted => {
    //             // System call interrupted - retry
    //             continue;
    //         }
    //         Err(e) => {
    //             // Other errors - log and close connection
    //             eprintln!("[ERROR] Error reading from {}: {}", peer_addr, e);
    //             break;
    //         }
    //     }
    // }
    //
    //
    match HttpRequest::parse(&mut stream) {
        Ok(request) => {
            println!(
                "[INFO] {} {} from {:?}",
                request.method, request.path, peer_addr
            );

            let response = router.handle(&request);

            if let Err(e) = response.send(&mut stream) {
                eprintln!("[ERROR] Failed to send response: {}", e);
            }
        }
        Err(e) => {
            eprintln!("[ERROR] Failed to parse request: {}", e);

            let error_response = HttpResponse::new(StatusCode::BadRequest)
                .with_content_type("text/plain")
                .with_body(b"400 Bad Request".to_vec());

            let _ = error_response.send(&mut stream);
        }
    }
}

fn main() -> std::io::Result<()> {
    // Create TCP listener bound to address
    // bind() returns Result<TcpListener, std::io::Error>

    let bind_addr = "127.0.0.1:8000";

    // Set up router with handlers
    let mut router = Arc::new(Mutex::new(Router::new()));
    router
        .lock()
        .unwrap()
        .route(HttpMethod::GET, "/", handle_root);
    router
        .lock()
        .unwrap()
        .route(HttpMethod::GET, "/hello", handle_hello);
    router
        .lock()
        .unwrap()
        .route(HttpMethod::GET, "/echo", handle_echo);
    router
        .lock()
        .unwrap()
        .route(HttpMethod::GET, "/json", handle_json);
    router
        .lock()
        .unwrap()
        .route(HttpMethod::POST, "/data", handle_post_data);

    println!("[INFO] Server listening on http://{}", bind_addr);
    println!("[INFO] Available routes:");
    println!("  GET  /");
    println!("  GET  /hello");
    println!("  GET  /echo?message=<text>");
    println!("  GET  /json");
    println!("  POST /data");
    println!("[INFO] Press Ctrl+C to stop\n");

    let listener = TcpListener::bind(bind_addr)?;

    // Accept connections in a loop
    // incoming() returns iterator over Result<TcpStream, std::io::Error>
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // Successfully accepted a connection
                // Handle the connection ( currently blocking - will fix in Phase 2)
                let client_rounter = Arc::clone(&router);
                thread::spawn(move || {
                    println!("hello from thread: {:#?}", thread::current().id());
                    handle_client(stream, &client_rounter.lock().unwrap());
                });
            }
            // Error accepting connection ( log but keep server running)
            Err(e) => eprintln!("[ERROR]Failed to accept connection: {}", e),
        }
    }

    Ok(())
}

// UNIT TESTS
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_method_parsing() {
        assert_eq!(HttpMethod::from_str("GET").unwrap(), HttpMethod::GET);
        assert_eq!(HttpMethod::from_str("POST").unwrap(), HttpMethod::POST);
        assert!(HttpMethod::from_str("INVALID").is_err());
    }

    #[test]
    fn test_path_and_query_parsing() {
        let (path, params) = HttpRequest::parse_path_and_query("/test?key=value&foo=bar");
        assert_eq!(path, "/test");
        assert_eq!(params.get("key"), Some(&"value".to_string()));
        assert_eq!(params.get("foo"), Some(&"bar".to_string()));
    }

    #[test]
    fn test_response_serialization() {
        let response = HttpResponse::new(StatusCode::Ok)
            .with_content_type("text/plain")
            .with_body(b"Hello".to_vec());

        let bytes = response.to_bytes();
        let response_str = String::from_utf8_lossy(&bytes);

        assert!(response_str.contains("HTTP/1.1 200 OK"));
        assert!(response_str.contains("Content-Type: text/plain"));
        assert!(response_str.contains("Hello"));
    }
}
