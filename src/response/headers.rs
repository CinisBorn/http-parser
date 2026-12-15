//! Provides tools for headers handling.
//! 
//! This module is design to parse, test, check, format and etc for response 
//! serialization.
//! 
//! check "headers_sections" at request folder for parsing logic.

use cinis_http_core::headers::Header;

use crate::response::{SerializationConfing};

pub(crate) fn serialize_headers(
    headers: &Header,
    response_headers: &Header,
) -> Vec<u8> {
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

/// Inserts and initializates the `Content-Length` header. If the response 
/// doesn't have a message body, a `Content-Length` with value of `0` is 
/// inserted. 
/// 
/// Note that some methods and status code doesn't allow the presence
/// of `Content-Length`. In theses cases, `Content-Length` isn't inserted.
pub(crate) fn content_length(
    length: usize, 
    headers: &mut Header,
    config: &SerializationConfing
) {
    let should_insert = !matches!(config.status.as_str(), "204");
    
    if should_insert {
        headers.insert_header(("content-length", &length.to_string()));
    }
}

#[cfg(test)]
mod serialization {
    use cinis_http_core::Method;
    use cinis_http_core::response::StatusCode;
    use super::*;

    #[test]
    fn insert_correctly() {
        let mut hashmap = Header::new();

        hashmap.insert_header_values((
            "test", 
            vec!["it", "works", "fine"]
        ));
   
        let mut value = hashmap.get("test").unwrap().split(",");

        assert_eq!(value.next().unwrap(), "it");
        assert_eq!(value.next().unwrap(), "works");
        assert_eq!(value.next().unwrap(), "fine");
    }

    #[test]
    fn insert_header_successfully() {
        let mut headers = Header::new();
        headers.insert_header(("content-length", "10"));

        assert_eq!(headers.get("content-length").unwrap(), "10");
    }

    #[test]
    fn headers_match() {
        let mut headers = Header::new();
        let config = &SerializationConfing { 
            method: Method::GET, 
            status: StatusCode::MethodNotAllowed.code() 
        };
        
        content_length(10, &mut headers, config);

        assert!(headers.check_key("content-length"));
    }

    #[test]
    fn header_are_not_inserted() {
        let mut headers = Header::new();
        let config = &SerializationConfing { 
            method: Method::HEAD, 
            status: StatusCode::NoContent.code() 
        };
        
        content_length(0, &mut headers, config);

        assert!(!headers.check_key("Content-Length"));
    }
}