//! Provides tools for client request handling

mod body;
mod header_section;
mod request_line;

use cinis_http_core::headers::Header;
use cinis_http_core::request::Request;
use std::io::{BufReader, Read, Write};

use crate::config::ParserConfig;
use crate::error::ParserErr;
use crate::request::body::decode_body_by_transfer_encoding;

use body::decode_body_by_content_length;
use body::framing;

use header_section::parse_headers;
use request_line::parse_req_line;

pub struct Parser();

impl Parser {
    /// Parses a incoming request.
    ///
    /// # Errors
    ///
    /// Returns a [`ParserErr`] if it's not possible to parse the request.
    pub fn request<T: Read + Write>(
        src: &mut T,
        config: &ParserConfig,
    ) -> Result<Request, ParserErr> {
        let mut src = BufReader::new(src);

        let start_line = parse_req_line(&mut src, config)?;
        let headers = parse_headers(&mut src, config)?;
        let body = Self::request_body(&mut src, config, &headers)?;

        Ok(Request::build(
            start_line,
            headers,
            body.unwrap_or_default(),
        ))
    }

    fn request_body<BT: Read>(
        src: &mut BufReader<BT>,
        config: &ParserConfig,
        headers: &Header,
    ) -> Result<Option<Vec<u8>>, ParserErr> {
        let body_method = framing::body_framing_method(headers)?;
        let body = match body_method {
            framing::BodyProcessMethod::ContentLength => {
                decode_body_by_content_length(src, headers, config)?
            }
            framing::BodyProcessMethod::TransferCoding => {
                decode_body_by_transfer_encoding(src, headers, config)?
            }
            framing::BodyProcessMethod::None => None,
        };

        Ok(body)
    }
}

#[cfg(test)]
mod parsing {
    use cinis_http_core::Method;
    use std::io::Cursor;

    use super::*;

    #[test]
    fn parse_request() {
        let mut source = Cursor::new(b"GET / HTTP/1.1\r\n\r\n".to_vec());
        let parser = Parser::request(&mut source, &ParserConfig::new());
        let request = parser.unwrap();

        assert_eq!(request.request_line().method(), Method::GET);
    }

    #[test]
    fn parser_request_with_body() {
        let mut source = Cursor::new(
            b"GET / HTTP/1.1\r\n\
            Content-length: 5\r\n\r\n\
            Hello"
                .to_vec(),
        );
        let parser = Parser::request(&mut source, &ParserConfig::new());

        let request = parser.unwrap();
        let request = request.body().to_vec();
        let request = String::from_utf8(request).unwrap();

        assert_eq!(request, "Hello");
    }
}
