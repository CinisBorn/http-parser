//! Contains function for parsing headers and request line sections.

use std::io::{BufRead, BufReader, Read, Write};

use cinis_http_core::headers::Header;

use crate::config::ParserConfig;
use crate::error::ParserErr;
use crate::helpers::find_line;

pub(crate) fn parse_headers<T>(
    src: &mut BufReader<T>,
    config: &ParserConfig,
) -> Result<Option<Header>, ParserErr>
where
    T: Read + Write,
{
    let mut headers = Header::new();
    let mut size: usize = 0;

    loop {
        let buf = src.fill_buf().map_err(ParserErr::Io)?;

        if buf.is_empty() {
            return Err(ParserErr::InvalidInput("Connection closed".to_owned()));
        }

        let Some(pos) = find_line(buf) else {
            continue;
        };

        let line = buf[..pos].to_vec();
        let length = line.len() + 2;

        size += length;
        src.consume(length);

        if size > config.max_header_size {
            return Err(ParserErr::TooLong(431));
        }

        if line.is_empty() {
            return Ok(if headers.is_empty() {
                None
            } else {
                Some(headers)
            });
        }

        if headers.len() >= config.max_num_header {
            return Err(ParserErr::TooManyItems(431));
        }

        parse_header_line(&line, &mut headers)?;
    }
}

fn parse_header_line(line: &[u8], headers: &mut Header) -> Result<(), ParserErr> {
    let Some(colon_position) = line.iter().position(|byte| *byte == b':') else {
        return Err(ParserErr::InvalidInput("No Colon Found".to_owned()));
    };

    let field = &line[..colon_position];

    if field.iter().any(|b| matches!(b, b' ' | b'\t')) {
        return Err(ParserErr::InvalidInput(
            "Whitespace in header field name".to_owned(),
        ));
    }

    let field = std::str::from_utf8(&line[..colon_position])
        .map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

    let value = std::str::from_utf8(&line[colon_position + 1..])
        .map_err(|err| ParserErr::InvalidInput(err.to_string()))?
        .trim_start();

    headers.insert_header((field, value));

    Ok(())
}

use std::io::Cursor;

#[allow(dead_code)] // clippy issues 
fn mock_reader(inner: &[u8]) -> BufReader<Cursor<Vec<u8>>> {
    let mut src = Cursor::new(inner.to_vec());
    src.set_position(0);

    BufReader::new(src)
}

#[cfg(test)]
mod headers_parsing {
    use super::*;

    #[test]
    fn header_is_parsed() {
        let mut src = mock_reader(
            b"Host: 127.0.0.1\r\n\
            \r\n",
        );

        parse_headers(&mut src, &ParserConfig::new()).unwrap();
    }

    #[test]
    fn header_content_is_correct() {
        let mut src = mock_reader(
            b"Host: 127.0.0.1\r\n\
            \r\n",
        );

        let res = parse_headers(&mut src, &ParserConfig::new())
            .unwrap()
            .unwrap();

        assert_eq!(res.get("host").unwrap(), "127.0.0.1");
    }

    #[test]
    fn request_without_headers_pass() -> Result<(), ()> {
        let mut src = mock_reader(b"\r\n");

        let res = parse_headers(&mut src, &ParserConfig::new()).unwrap();

        match res {
            Some(_) => Err(()),
            None => Ok(()),
        }
    }

    #[test]
    fn bad_formatted_headers_fail() -> Result<(), ()> {
        let mut src = mock_reader(b"host 127.0.0.1\r\n\r\n");

        let res = parse_headers(&mut src, &ParserConfig::new()).unwrap_err();

        match res {
            ParserErr::InvalidInput(_) => Ok(()),
            _ => Err(()),
        }
    }

    #[test]
    #[should_panic]
    fn fail_if_max_size_exceed() {
        let mut src = mock_reader(b"Host: localhost\r\n\r\n");
        let mut config = ParserConfig::new();

        config.max_header_size = 1;

        parse_headers(&mut src, &config).unwrap();
    }

    #[test]
    #[should_panic]
    fn fail_if_max_num_of_headers_exceed() {
        let mut src = mock_reader(
            b"Host: Localhost\r\n\
            Test-Header: ops..\r\n\
            \r\n",
        );
        let mut config = ParserConfig::new();

        config.max_num_header = 1;
        parse_headers(&mut src, &config).unwrap();
    }

    #[test]
    fn multiple_headers() {
        let mut src = mock_reader(
            b"Host: Localhost\r\n\
            Connection: close\r\n\
            Content-Length: 10\r\n\
            It: should work\r\n\r\n",
        );

        parse_headers(&mut src, &ParserConfig::new()).unwrap();
    }

    #[test]
    fn invalid_header_field_fails() {
        let mut src = mock_reader(b"Host    :ze lanches\r\n\r\n");
        assert!(parse_headers(&mut src, &ParserConfig::new()).is_err());
    }
}
