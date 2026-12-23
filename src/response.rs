//! The HTTP Response

use cinis_http_core::headers::Header;
use headers::serialize_headers;

use cinis_http_core::Method;
use cinis_http_core::response::Response;

mod headers;
mod status;

/// Contains shared information across serialization processes.
pub(crate) struct SerializationConfing {
    status: String,
}

pub struct Serializer {
    method: Method,
    response: Response,
}

impl Serializer {
    pub fn new(response: Response, method: Method) -> Self {
        Self { method, response }
    }

    /// Serializes an HTTP [`Response`].
    pub fn serialize(&mut self) -> Vec<u8> {
        let config = SerializationConfing {
            status: self.response.status().code().to_string(),
        };

        let mut headers = Header::new();

        let status_line = status::serialize("HTTP/1.1", &config.status);
        let mut body = Vec::from(b"\r\n");

        if self.response.allows_body(&self.method) {
            body.extend_from_slice(&message_body(self.response.body()));
        }

        if self.response.allows_content_length() {
            headers.insert_header(("content-length", &body.len().to_string()));
        }

        let response_headers = self.response.headers();
        let headers = serialize_headers(&headers, response_headers);
        let mut response = Vec::new();

        response.extend_from_slice(&status_line);
        response.extend_from_slice(&headers);
        response.extend_from_slice(&body);

        response
    }

    /// Serializes an HTTP response with a status code `503` (Service Unavailable).
    pub fn service_unavailable(&self) -> Vec<u8> {
        let mut response = Vec::new();
        let status_line = status::serialize("HTTP/1.1", &self.response.status().code().to_string());

        response.extend_from_slice(&status_line);
        response.extend_from_slice(b"\r\n");

        response
    }

    #[cfg(debug_assertions)]
    #[allow(clippy::missing_panics_doc)]
    /// Serializes a HTTP response and convert into `String`.
    pub fn serialize_to_string(&mut self) -> String {
        String::from_utf8(self.serialize()).unwrap()
    }

    /// Parses [`String`] status code into [`u16`].
    pub fn to_status(&mut self) -> u16 {
        self.response.status().code()
    }
}

fn message_body(body: Option<&[u8]>) -> Vec<u8> {
    let mut result = Vec::new();

    if let Some(body) = body {
        result.extend_from_slice(body);
    }

    result
}

#[cfg(test)]
mod serialization {
    use super::*;

    #[test]
    fn serialize_successfully() {
        let mut res = Response::default();
        let header = res.headers_mut();

        header.insert_header(("Connection", "close"));

        let mut content = Serializer::new(res, Method::GET);
        let content = content.serialize();
        let content = String::from_utf8(content).unwrap();

        assert!(content.starts_with("HTTP/1.1 200"));
        assert!(content.contains("connection: close"));
    }
}
