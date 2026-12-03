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

pub struct Parser();

impl Parser {
    /// Parses a incoming request.
    ///
    /// # Errors
    ///
    /// Returns a [`ParserErr`] if it's not possible to parse the request.
    pub fn request<T: Read + Write>(
        src: &mut T, 
        config: &ParserConfig
    ) -> Result<Request, ParserErr> {
        let mut src = BufReader::new(src);
        
        let start_line = parse_req_line(&mut src, config)?;
        let headers = parse_headers(&mut src, config)?;
        let body = Self::request_body(&mut src, config, headers.as_ref())?;
        
        Ok(Request::build(start_line, headers, body))
    }

    fn request_body<BT: Read>(
        src: &mut BufReader<BT>,
        config: &ParserConfig,
        headers: Option<&HashMap<String, String>>
    ) -> Result<Option<Vec<u8>>, ParserErr> {
        let body_method = check::body_framing_method(headers)?;
        let body = match body_method {
            check::BodyProcessMethod::ContentLength => {
                read_body(
                    src, 
                    headers, 
                    config
                )?
            }
            check::BodyProcessMethod::TransferCoding => {
                decode_chunked_body(
                    src,
                    headers, 
                    config
                )?
            }
            check::BodyProcessMethod::None => None,
        };

        Ok(body)
    }
}
