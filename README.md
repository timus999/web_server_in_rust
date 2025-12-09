This project involves creating a high-performance HTTP/1.1 web server from scratch in Rust, evolving it into a concurrent system with async capabilities, and adding features like routing, middleware, and WebSockets for real-time functionality. The "custom runtime" aspect means you'll build or integrate your own handling for concurrency (e.g. using Tokio or even a minimal async executor), rather than relying on a full framework like Actix or Rocket. To make it engaging, we'll aim to turn it into a backend for a simple real-time application, like a multiplayer tic-tac-toe game over WebSockets.

Why this project for mastering Rust? It deeply engages with ownership, borrowing, lifetimes, generics, traits, concurrency (threads, async), error handling, performance optimizations, and even unsafe code.

### Phase 1: Basic Synchronous TCP Server (Foundation – 1-2 weeks)

Goals: Handle incoming connections and echo back data. Focus on networking basics without concurrency.
Key Rust Skills: Ownership/borrowing with sockets, error handling with Result/Option, strings/slices.
Steps:
1. Set up a TCP listener: Use std::net::TcpListener to bind to 127.0.0.1:8080.
2. Accept connections in a loop: For each TcpStream, read data into a buffer (e.g., Vec<u8>) and write it back.
3. Handle basic errors: Use ? operator for propagation; add logging with println! or the log crate later.
4. Test: Send requests via curl localhost:8080 and verify echoes.

### Milestone: A server that runs and responds to telnet/curl without crashing.
