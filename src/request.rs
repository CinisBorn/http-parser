//! Provides tools for client request handling

mod body;
mod header_section;

use http_core::request::Request;
use std::io::{BufReader, Read, Write};

use crate::ParserConfig;
use crate::error::ParserErr;
use crate::request::body::decode_chunked_body;

use body::read_body;
use body::check;

use header_section::parse_headers;
use header_section::parse_req_line;

pub struct Parser<T: Read + Write> {
    src: T,
    config: ParserConfig,
}

impl<T: Read + Write> Parser<T> {
    /// Creates a new `Parser` with the given source
    /// and the default parsing configuration.
    pub fn new(src: T) -> Self {
        Self {
            src, 
            config: ParserConfig::default() 
        }
    }

    /// Creates a new `Parser` with the given source 
    /// and configuration.
    pub fn new_with_config(src: T, config: ParserConfig) -> Self {
        Self { src, config }
    }
    
    /// Parses a incoming request.
    ///
    /// # Errors
    ///
    /// Returns a [`ParserErr`] if it's not possible to parse the request.
    pub fn parse_req(&mut self) -> Result<Request, ParserErr> {
        let mut reader = BufReader::new(&mut self.src);
        
        let start_line = parse_req_line(&mut reader, &self.config)?;
        let headers = parse_headers(&mut reader, &self.config)?;
    
        let method = check::body_framing_method(headers.as_ref());
    
        match method {
            Ok(body_method) => match body_method {
                check::BodyProcessMethod::ContentLength => {
                    let body = read_body(&mut reader, headers.as_ref(), &self.config)?;
                    Ok(Request::build(start_line, headers, body,))
                },
                check::BodyProcessMethod::TransferCoding => {
                    let body = decode_chunked_body(&mut reader, headers.as_ref(), &self.config)?;
                    Ok(Request::build(start_line, headers, body,))
                },
                check::BodyProcessMethod::None => {
                    Ok(Request::build(start_line, headers, None))
                }
            },
            Err(e) => Err(e),
        }
    }
}
