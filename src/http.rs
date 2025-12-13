// Phase 2: HTTP/1.1 Parser and Response System
//
// This implementation demonratates:
// - Custom HTTP parsing without external crates
// - Enums and pattern matching for HTTP methods
// - HashMap for headers
// - String manipulation and Lifetime management
// - Error handling with custom error types
// - Basic routing system
use std::{
    collections::HashMap,
    fmt,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
};

// HTTP Method Enum
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    HEAD,
    OPTIONS,
    CONNECT,
    TRACE,
    PATCH,
}

impl HttpMethod {
    /// Parse Http Method from string slice
    pub fn from_str(s: &str) -> Result<Self, ParseError> {
        match s {
            "GET" => Ok(HttpMethod::GET),
            "POST" => Ok(HttpMethod::POST),
            "PUT" => Ok(HttpMethod::PUT),
            "DELETE" => Ok(HttpMethod::DELETE),
            "HEAD" => Ok(HttpMethod::HEAD),
            "OPTIONS" => Ok(HttpMethod::OPTIONS),
            "CONNECT" => Ok(HttpMethod::CONNECT),
            "TRACE" => Ok(HttpMethod::TRACE),
            "PATCH" => Ok(HttpMethod::PATCH),
            _ => Err(ParseError::InvalidMethod(s.to_string())),
        }
    }
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            HttpMethod::GET => write!(f, "GET"),
            HttpMethod::POST => write!(f, "POST"),
            HttpMethod::PUT => write!(f, "PUT"),
            HttpMethod::DELETE => write!(f, "DELETE"),
            HttpMethod::HEAD => write!(f, "HEAD"),
            HttpMethod::OPTIONS => write!(f, "OPTIONS"),
            HttpMethod::CONNECT => write!(f, "CONNECT"),
            HttpMethod::TRACE => write!(f, "TRACE"),
            HttpMethod::PATCH => write!(f, "PATCH"),
        }
    }
}

// HTTP STATUS ENUM
//
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusCode {
    Ok = 200,
    Created = 201,
    NoContent = 204,
    BadRequest = 400,
    NotFound = 404,
    MethodNotAllowed = 405,
    InternalServerError = 500,
}

impl StatusCode {
    fn reason_phrase(&self) -> &'static str {
        match self {
            StatusCode::Ok => "OK",
            StatusCode::Created => "Created",
            StatusCode::NoContent => "No Content",
            StatusCode::BadRequest => "Bad Request",
            StatusCode::NotFound => "Not Found",
            StatusCode::MethodNotAllowed => "Method Not Allowed",
            StatusCode::InternalServerError => "Internal Server Error",
        }
    }
}

#[derive(Debug)]
pub enum ParseError {
    InvalidRequestLine,
    InvalidMethod(String),
    InvalidHeader,
    MalformedRequest,
    IoError(std::io::Error),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::InvalidRequestLine => write!(f, "Invalid request line"),
            ParseError::InvalidMethod(method) => write!(f, "Invalid method: {}", method),
            ParseError::InvalidHeader => write!(f, "Invalid header format"),
            ParseError::MalformedRequest => write!(f, "Malformed Http request"),
            ParseError::IoError(err) => write!(f, "IO error: {}", err),
        }
    }
}

impl From<std::io::Error> for ParseError {
    fn from(err: std::io::Error) -> Self {
        ParseError::IoError(err)
    }
}

// HTTP Request Structure
//
pub struct HttpRequest {
    pub method: HttpMethod,
    pub path: String,
    pub query_params: HashMap<String, String>,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    /// Parse an Http request from a TcpStream
    pub fn parse(stream: &mut TcpStream) -> Result<Self, ParseError> {
        let mut reader = BufReader::new(stream);

        // Read request line( e.g. "GET /path HTTP/1.1")
        let mut request_line = String::new();
        reader.read_line(&mut request_line)?;

        let (method, path, query_params, version) = Self::parse_request_line(&request_line)?;

        // Read headers until empty line
        let headers = Self::parse_headers(&mut reader)?;

        // Read body if Content-Length is present
        let body = Self::parse_body(&mut reader, &headers)?;

        Ok(HttpRequest {
            method,
            path,
            query_params,
            version,
            headers,
            body,
        })
    }

    fn parse_request_line(
        line: &str,
    ) -> Result<(HttpMethod, String, HashMap<String, String>, String), ParseError> {
        let parts: Vec<&str> = line.trim().split_whitespace().collect();

        if parts.len() != 3 {
            return Err(ParseError::InvalidRequestLine);
        }

        let method = HttpMethod::from_str(parts[0])?;
        let version = parts[2].to_string();

        // Split path and query string
        let (path, query_params) = Self::parse_path_and_query(parts[1]);

        Ok((method, path, query_params, version))
    }

    /// Parse path and query parameters from URI
    pub fn parse_path_and_query(uri: &str) -> (String, HashMap<String, String>) {
        let mut query_params = HashMap::new();

        if let Some(query_start) = uri.find('?') {
            let path = uri[..query_start].to_string();
            let query_string = &uri[query_start + 1..];

            // parse query parameters ( key=value&key2=value2)
            for param in query_string.split('&') {
                if let Some(eq_pos) = param.find('=') {
                    let key = param[..eq_pos].to_string();
                    let value = param[eq_pos + 1..].to_string();
                    query_params.insert(key, value);
                }
            }
            (path, query_params)
        } else {
            (uri.to_string(), query_params)
        }
    }

    /// Parse HTTP headers
    fn parse_headers(
        reader: &mut BufReader<&mut TcpStream>,
    ) -> Result<HashMap<String, String>, ParseError> {
        let mut headers = HashMap::new();

        loop {
            let mut line = String::new();
            reader.read_line(&mut line)?;

            // Empty line signals end of headers
            if line.trim().is_empty() {
                break;
            }

            // parse "key: Value" format
            if let Some(colon_pos) = line.find(':') {
                let key = line[..colon_pos].trim().to_lowercase();
                let value = line[colon_pos + 1..].trim().to_string();
                headers.insert(key, value);
            } else {
                return Err(ParseError::InvalidHeader);
            }
        }
        Ok(headers)
    }

    /// Parse request body based on Content-Length header
    fn parse_body(
        reader: &mut BufReader<&mut TcpStream>,
        headers: &HashMap<String, String>,
    ) -> Result<Vec<u8>, ParseError> {
        if let Some(content_length_str) = headers.get("content-length") {
            if let Ok(content_length) = content_length_str.parse::<usize>() {
                // limit body size to prevent Dos attacks and memory exhaustion
                const MAX_BODY_SIZE: usize = 10 * 1024 * 1024; // 10MB

                if content_length > MAX_BODY_SIZE {
                    return Err(ParseError::MalformedRequest);
                }

                let mut body = vec![0u8; content_length];
                reader.read_exact(&mut body)?;
                return Ok(body);
            }
        }
        Ok(Vec::new())
    }
}

// HTTP RESPONSE STRUCTURE
//
#[derive(Debug)]
pub struct HttpResponse {
    pub status: StatusCode,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Create a new response with given status
    pub fn new(status: StatusCode) -> Self {
        let mut headers = HashMap::new();
        headers.insert("Server".to_string(), "RustHTTP/0.1".to_string());
        headers.insert("Connection".to_string(), "close".to_string());

        HttpResponse {
            status,
            headers,
            body: Vec::new(),
        }
    }

    // Set response body (automatically sets Content-Length)
    pub fn with_body(mut self, body: impl Into<Vec<u8>>) -> Self {
        self.body = body.into();
        self.headers
            .insert("Content-Length".to_string(), self.body.len().to_string());
        self
    }

    /// Set Content-Type header
    pub fn with_content_type(mut self, content_type: &str) -> Self {
        self.headers
            .insert("Content-Type".to_string(), content_type.to_string());
        self
    }

    /// Serialize response to bytes for sending over TCP
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut response = Vec::new();

        // Status line : "HTTP/1.1 200 OK\r\n"
        let status_line = format!(
            "HTTP/1.1 {} {}\r\n",
            self.status as u16,
            self.status.reason_phrase()
        );
        response.extend_from_slice(status_line.as_bytes());

        // Headers : "Key: Value\r\n"
        for (key, value) in &self.headers {
            let header_line = format!("{}: {}\r\n", key, value);
            response.extend_from_slice(header_line.as_bytes());
        }

        // Empty line separates headers from body
        response.extend_from_slice(b"\r\n");

        // Body
        response.extend_from_slice(&self.body);

        response
    }

    /// Send response to client
    pub fn send(&self, stream: &mut TcpStream) -> std::io::Result<()> {
        stream.write_all(&self.to_bytes())?;
        stream.flush()?;
        Ok(())
    }
}
