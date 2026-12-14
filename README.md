# Description 

An HTTP parser developed for learning purposes.

It supports common HTTP/1.1 features, including request parsing and response serialization. There are currently no plans to support other HTTP versions.

# HTTP Specification

This project uses RFC 9112 as a reference for implementing HTTP/1.1 features.

Support is limited to the features explicitly implemented by this project. Full compliance with RFC 9112 is not a goal.

# Features

This crate provides minimal HTTP functionality, including request parsing and response serialization.

## Parsing requests

Use the `Parser` type to parse HTTP requests from a byte source.

The `request` method reads bytes from the provided source, which is typically a `TcpStream`, and parses them into a Request type.

```rust
let Request = Parser::request(&mut stream, &config).unwrap();
```
The config argument is a `ParserConfig` instance.

### Parser configuration

ParserConfig allows callers to configure parsing constraints, such as:

- `req_line_max_size`: Maximum request-line size. Default: 8 KiB.
- `max_header_size`: Maximum header size. Default: 16 KiB.
- `max_num_header`: Maximum number of headers. Default: 100.
- `max_body_size`: Maximum request body size. Default: 10 MiB.

## Body parsing

This crate supports two HTTP request body framing mechanisms:

- Content-Length
- Transfer-Encoding: chunked

Requests containing both headers are rejected as an error.

## Response

This crate provides a trait for the `Response` of *http-core* crate that implements the `serialize` method.

This crate provides the `SerializeResponse` trait, which implements response serialization for the `Response` type from the *http-core* crate.

```rust
use http_parser::response::SerializeResponse;
use cinis_http_core::Method;

let mut res = Response::new();

res.serialize(&Method::get);
```

Note: The API is subject to change. The `SerializeResponse` trait may be deprecated in future versions.