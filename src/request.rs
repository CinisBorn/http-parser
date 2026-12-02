//! Provides tools for client request handling

mod body;
mod header_section;

use http_core::request::Request;
use std::collections::HashMap;
use std::io::{BufReader, Read, Write};

use crate::ParserConfig;
use crate::error::ParserErr;
use crate::request::body::decode_chunked_body;

use body::check;
use body::read_body;

use header_section::parse_headers;
use header_section::parse_req_line;

pub struct Parser<T: Read + Write> {
    src: BufReader<T>,
    config: ParserConfig,
}

impl<T: Read + Write> Parser<T> {
    /// Creates a new `Parser` with the given source
    /// and the default parsing configuration.
    pub fn new(src: T) -> Self {
        Self {
            src: BufReader::new(src),
            config: ParserConfig::default(),
        }
    }

    /// Creates a new `Parser` with the given source
    /// and configuration.
    pub fn new_with_config(src: T, config: ParserConfig) -> Self {
        Self { src: BufReader::new(src), config }
    }

    /// Parses a incoming request.
    ///
    /// # Errors
    ///
    /// Returns a [`ParserErr`] if it's not possible to parse the request.
    pub fn request(&mut self) -> Result<Request, ParserErr> {
        let start_line = parse_req_line(&mut self.src, &self.config)?;
        let headers = parse_headers(&mut self.src, &self.config)?;
        let body = self.request_body(headers.as_ref())?;
        
        Ok(Request::build(start_line, headers, body))
    }

    fn request_body(
        &mut self, 
        headers: Option<&HashMap<String, String>>
    ) -> Result<Option<Vec<u8>>, ParserErr> {
        let body_method = check::body_framing_method(headers)?;
        let body = match body_method {
            check::BodyProcessMethod::ContentLength => {
                read_body(
                    &mut self.src, 
                    headers, 
                    &self.config
                )?
            }
            check::BodyProcessMethod::TransferCoding => {
                decode_chunked_body(
                    &mut self.src,
                    headers, 
                    &self.config
                )?
            }
            check::BodyProcessMethod::None => None,
        };

        Ok(body)
    }
}
