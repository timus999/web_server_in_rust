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

### Phase 2: HTTP Parsing and Response (Protocol Handling – 2-3 weeks)

Goals: Parse HTTP requests and send valid responses. No external crates for parsing—build your own to learn deeply.
Key Rust Skills: String manipulation, enums for HTTP methods/statuses, borrowing in parsers, pattern matching.
Steps:
Define HTTP structures: Enums for Method (GET, POST), structs for Request (method, path, headers as HashMap<String, String>, body).
Write a parser: Read from TcpStream into a buffer, split on \r\n\r\n for headers/body. Use str::split and matching for method/path/version.
Handle responses: Struct for Response (status, headers, body). Serialize to bytes and write back.
Add simple routing: Match path to handlers (e.g., "/" returns "Hello, World!").
Edge cases: Handle malformed requests, large bodies (chunked reading), query params.
Test: Unit tests for parser; integration with curl for GET/POST.

### Milestone: Server responds to basic HTTP requests like curl -X GET localhost:8080/ with 200 OK.


### Phase 3: Introduce Concurrency with Threads (Multi-Threading – 2-3 weeks)

Goals: Handle multiple connections simultaneously using threads.
Key Rust Skills: Threads (std::thread), channels (mpsc), shared state with Mutex/Arc, Send/Sync traits.
Steps:
Thread per connection: In the accept loop, spawn a thread for each TcpStream.
Thread pool: Limit threads with a fixed pool (implement a simple one using Vec<JoinHandle> or use threadpool crate later).
Shared resources: If needed (e.g., for a counter), use Arc<Mutex<u32>>.
Graceful shutdown: Use channels to signal threads to stop.
Test: Stress with multiple curls or ab (Apache Benchmark); monitor with htop.

### Milestone: Server handles 100+ concurrent connections without blocking.
