//! Tools for parsing HTTP message bodies.
//!
//! # Framing support
//!
//! This crate supports two message framing mechanisms:
//!
//! - `Content-Length`
//! - `Transfer-Encoding: chunked`
//!
//! Additional framing mechanisms may be supported
//! in the future.
//!
//! A request containing both framing mechanisms
//! is considered invalid.
use std::io::{BufRead, BufReader, Read};

use cinis_http_core::headers::Header;

use crate::config::ParserConfig;
use crate::error::ParserErr;
use crate::helpers::find_line;

pub(crate) mod framing;

pub(crate) fn decode_body_by_content_length<T>(
    src: &mut BufReader<T>,
    headers: Option<&Header>,
    config: &ParserConfig,
) -> Result<Option<Vec<u8>>, ParserErr>
where
    T: Read,
{
    let Some(content_length) = headers.and_then(|headers| headers.get("content-length")) else {
        return Ok(None);
    };

    let content_length = content_length
        .parse::<usize>()
        .map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

    if content_length > config.max_body_size {
        return Err(ParserErr::ContentTooLarge(config.max_body_size));
    }

    let mut body = vec![0; content_length];

    let available = src.fill_buf().map_err(ParserErr::Io)?;
    let bytes_to_copy = available.len().min(content_length);

    body[..bytes_to_copy].copy_from_slice(&available[..bytes_to_copy]);
    src.consume(bytes_to_copy);

    if bytes_to_copy < content_length {
        src.read_exact(&mut body[bytes_to_copy..])
            .map_err(ParserErr::Io)?;
    }

    Ok(Some(body))
}

/// Decode and parses a chunked body.
///
/// # Errors
///
/// Returns an error if the `Transfer-Encoding` header from request
/// is not "chunked". It can change in the future.
///
/// If the value of `Transfer-Encoding`  is not UTF-8 or if the value
/// includes  additional characters such as trailing whitespaces an error is returned.
///
///  Returns an *I/O* error if a [`Read`] error is triggered.
pub fn decode_chunked_body<T: Read>(
    src: &mut BufReader<T>,
    headers: Option<&Header>,
    config: &ParserConfig,
) -> Result<Option<Vec<u8>>, ParserErr> {
    let Some(coding) = headers.and_then(|header| header.get("transfer-encoding")) else {
        return Ok(None);
    };

    if coding != "chunked" {
        return Err(ParserErr::InvalidTransferEncoding(coding.to_owned()));
    }

    let mut line = Vec::new();
    let mut chunks = Vec::new();
    let mut length = 0;

    loop {
        let available_content = src.fill_buf().map_err(ParserErr::Io)?;

        let Some(pos) = find_line(available_content) else {
            line.extend_from_slice(available_content);
            src.consume(line.len());

            continue;
        };

        let content = &available_content[..pos].to_owned();
        src.consume(content.len() + 2);

        let size = str::from_utf8(content).map_err(|e| ParserErr::InvalidInput(e.to_string()))?;
        let size = size.split(';').next().unwrap_or_default();

        if size.is_empty() {
            return Err(ParserErr::InvalidInput("Missing chunk size".into()));
        }

        if size.is_empty() {
            return Err(ParserErr::InvalidInput("Missing chunk size".to_owned()));
        }

        let chunk_size = usize::from_str_radix(size, 16).unwrap();

        if chunk_size == 0 {
            return Ok(Some(chunks));
        };

        let mut chunk = vec![0u8; chunk_size];

        src.read_exact(&mut chunk[..chunk_size])
            .map_err(ParserErr::Io)?;

        length += chunk.len() + 2;

        if length > config.max_body_size {
            return Err(ParserErr::ContentTooLarge(config.max_body_size));
        }

        chunks.append(&mut chunk);
        src.consume(2);
    }
}

#[cfg(test)]
mod parse_chunked_body {
    use super::*;
    use std::io::Cursor;

    fn mock_stream(input: &[u8]) -> BufReader<Cursor<&[u8]>> {
        let mut cursor = Cursor::new(input);
        cursor.set_position(0);

        BufReader::new(cursor)
    }

    #[test]
    fn decode_successfully() {
        let input = b"5\r\nHello\r\n6\r\n World\r\n0\r\n\r\n";
        let mut headers = Header::new();

        headers.insert_header(("transfer-encoding", "chunked"));

        let mut stream = mock_stream(input);

        let res = decode_chunked_body(&mut stream, Some(&headers), &ParserConfig::new()).unwrap();

        res.unwrap();
    }

    #[test]
    #[should_panic]
    fn max_size_exceeded() {
        let mut src = mock_stream(b"5\r\nhello\r\n\r\n");
        let mut config = ParserConfig::new();
        let mut headers = Header::new();

        config.max_body_size = 1;

        headers.insert_header(("transfer-encoding", "chunked"));

        decode_chunked_body(&mut src, Some(&headers), &config).unwrap();
    }
}

#[cfg(test)]
mod body_parsing {
    use super::*;
    use std::io::Cursor;

    fn mock_stream(input: &[u8]) -> BufReader<Cursor<&[u8]>> {
        let mut cursor = Cursor::new(input);
        cursor.set_position(0);

        BufReader::new(cursor)
    }

    #[test]
    #[should_panic]
    fn fail_if_max_size_is_exceeded() {
        let mut src = mock_stream(b"lorem ipsom dolor");
        let mut headers = Header::new();
        let mut config = ParserConfig::new();

        config.max_body_size = 5;
        headers.insert_header(("Content-length", "17"));

        decode_body_by_content_length(&mut src, Some(&headers), &config).unwrap();
    }
}
