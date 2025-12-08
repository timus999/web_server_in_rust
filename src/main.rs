use std::io::prelude::*;
use std::net::{TcpListener, TcpStream};

pub fn handle_client(mut stream: TcpStream) {
    // if let Ok(stream) = TcpStream::connect("127.0.0.1:8000") {
    //     println!("Connected to server");
    // } else {
    //     println!("Failed to connect to server");
    // }
    println!("New connection: {}", stream.peer_addr().unwrap());
    loop {
        let mut buffer = [0; 1024];
        let byte_read = stream.read(&mut buffer).unwrap();

        if byte_read == 0 {
            break;
        }

        println!(
            "Received: {}",
            String::from_utf8_lossy(&buffer[..byte_read])
        );

        let body = "hello from rust server";
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nContent-Type: text/plain\r\n\r\n{}",
            body.len(),
            body
        );

        stream.write_all(response.as_bytes()).unwrap();
    }
}

fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8000")?;

    println!("Server running on 127.0.0.1:8000");
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => handle_client(stream),
            Err(e) => eprintln!("Failed to accept connection: {}", e),
        }
    }

    Ok(())
}
