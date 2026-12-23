//! Provides tools for headers handling.
//!
//! This module is design to parse, test, check, format and etc for response
//! serialization.
//!
//! check "headers_sections" at request folder for parsing logic.

use cinis_http_core::headers::Header;

pub(crate) fn serialize_headers(headers: &Header, response_headers: &Header) -> Vec<u8> {
    let mut response = Vec::new();

    for (key, value) in headers.into_iter() {
        response.extend_from_slice(key.as_bytes());
        response.extend_from_slice(b": ");
        response.extend_from_slice(value.as_bytes());
        response.extend_from_slice(b"\r\n");
    }

    if !response_headers.is_empty() {
        for (key, value) in response_headers {
            response.extend_from_slice(key.as_bytes());
            response.extend_from_slice(b": ");
            response.extend_from_slice(value.as_bytes());
            response.extend_from_slice(b"\r\n");
        }
    }

    response
}
