// Phase 1: Basic Synchronous TCP Echo Server
//
// This server demonstrates fundamental Rust concepts:
// - Ownership and borrowing with network sockets
// - Error handling with Result<T, E>
// - Working with buffers and slices
// - Pattern matching and the ? operator
//
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};

// Maximum buffer size for reading data (16 KB)
const BUFFER_SIZE: usize = 16 * 1024;

// Handles a single client connection by echoing all received data back
//
// Key Rust concepts demonstrated:
// - Mutable borrowing (&mut stream)
// - Buffer management with arrays
// - Error propagation with ?
// - Slice operations
pub fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    // Get peer address for logging ( demonstrates Result handling )
    let peer_addr = stream.peer_addr()?;
    println!("[INFO] New connection from {}", peer_addr);

    // Stack-allocated buffer ( demonstrates fixed-sized arrays)
    // Using [0u8; BUFFER_SIZE] initializes all bytes to 0
    let mut buffer = [0u8; BUFFER_SIZE];

    // Echo loop: read data and write it back
    loop {
        // Read data into buffer
        // read() returns Result<usize, Error> where usize is bytes read

        match stream.read(&mut buffer) {
            Ok(0) => {
                // 0 bytes means client closed connection (EOF)
                println!("[INFO] Client {} disconnected", peer_addr);
                break;
            }
            Ok(bytes_read) => {
                // successfully read data - echo it back
                println!("[DEBUG] Received {} bytes from {}", bytes_read, peer_addr);
                // Write the data back ( only the portion we read: &buffer[..bytes_read])
                // This demonstrates slice operations [start..end]
                //
                match stream.write_all(&buffer[..bytes_read]) {
                    Ok(_) => {
                        // Ensure data is sent immediately (good for interactive protocols)
                        stream.flush()?;
                        println!("[DEBUG] Echoed {} bytes to {}", bytes_read, peer_addr);
                    }
                    Err(e) => {
                        eprintln!("[ERROR] Failed to write to {}: {}", peer_addr, e);
                        break;
                    }
                }
            }
            Err(ref e) if e.kind() == ErrorKind::WouldBlock => {
                // non-blocking read would return this ( not relevant for sync server)
                continue;
            }

            Err(ref e) if e.kind() == ErrorKind::Interrupted => {
                // System call interrupted - retry
                continue;
            }
            Err(e) => {
                // Other errors - log and close connection
                eprintln!("[ERROR] Error reading from {}: {}", peer_addr, e);
                break;
            }
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    // Create TCP listener bound to address
    // bind() returns Result<TcpListener, std::io::Error>
    let listener = TcpListener::bind("127.0.0.1:8000")?;

    println!("Server running on 127.0.0.1:8000");

    // Accept connections in a loop
    // incoming() returns iterator over Result<TcpStream, std::io::Error>
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                // Successfully accepted a connection
                // Handle the connection ( currently blocking - will fix in Phase 2)
                if let Err(e) = handle_client(stream) {
                    eprintln!("[ERROR] ERROR handling client: {}", e);
                }
            }
            // Error accepting connection ( log but keep server running)
            Err(e) => eprintln!("Failed to accept connection: {}", e),
        }
    }

    Ok(())
}
