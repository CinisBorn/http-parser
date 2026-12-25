use std::io::{BufRead, BufReader, Read};

use cinis_http_core::Method;
use cinis_http_core::request::{HttpVersion, RequestLine};

use crate::config::ParserConfig;
use crate::error::ParserErr;
use crate::helpers::find_line;

pub(crate) fn parse_req_line<T>(
    src: &mut BufReader<T>,
    config: &ParserConfig,
) -> Result<RequestLine, ParserErr>
where
    T: Read,
{
    let line = read_req_line(src, config.req_line_max_size)?;

    let mut items = line.split(|byte| *byte == b' ');

    let method = items
        .next()
        .ok_or(ParserErr::InvalidInput("Method not found".into()))?;

    let target = items
        .next()
        .ok_or(ParserErr::InvalidInput("Target not found".into()))?;

    let version = items
        .next()
        .ok_or(ParserErr::InvalidInput("Version not found".into()))?;

    if items.next().is_some() {
        return Err(ParserErr::TooManyItems(400));
    }

    let method =
        std::str::from_utf8(method).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

    let target =
        std::str::from_utf8(target).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

    let version =
        std::str::from_utf8(version).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

    let method = Method::to_method(method)
        .ok_or_else(|| ParserErr::InvalidInput(format!("Unknown method: {method}")))?;

    let version = HttpVersion::from_http_version(version);

    if let HttpVersion::Unsupported(v) = &version {
        return Err(ParserErr::UnsupportedHttpVersion(v.clone()));
    }

    Ok(RequestLine::new(version, method, target))
}

fn read_req_line<T>(src: &mut BufReader<T>, max_size: usize) -> Result<Vec<u8>, ParserErr>
where
    T: Read,
{
    let mut line = Vec::new();

    loop {
        let buf = src.fill_buf().map_err(ParserErr::Io)?;

        if buf.is_empty() {
            return Err(ParserErr::InvalidInput("Connection Closed".into()));
        }

        if let Some(pos) = find_line(buf) {
            if line.len() + pos + 2 > max_size {
                return Err(ParserErr::TooLong(414));
            }

            line.extend_from_slice(&buf[..pos]);

            src.consume(pos + 2);

            return Ok(line);
        }

        let length = buf.len();

        if line.len() + length > max_size {
            return Err(ParserErr::TooLong(414));
        }

        line.extend_from_slice(buf);

        src.consume(length);
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::io::Cursor;

    fn mock_reader(inner: &[u8]) -> BufReader<Cursor<Vec<u8>>> {
        BufReader::new(Cursor::new(inner.to_vec()))
    }

    #[test]
    fn parsed_content_is_correct() {
        let mut src = mock_reader(b"GET / HTTP/1.1\r\n\r\n");
        let config = ParserConfig::new();

        let res = parse_req_line(&mut src, &config).unwrap();

        assert_eq!(res.method(), Method::GET);
        assert_eq!(res.target(), "/");
        assert!(matches!(res.version(), HttpVersion::V1_1));
    }

    #[test]
    fn unsupported_http_version_fail() {
        let mut src = mock_reader(b"GET / HTTP/2.0\r\n\r\n");
        let config = ParserConfig::new();

        let err = parse_req_line(&mut src, &config).unwrap_err();

        assert!(matches!(err, ParserErr::UnsupportedHttpVersion(_)));
    }

    #[test]
    fn invalid_input_fail() {
        let mut src = mock_reader(b"GET HTTP/2.0\r\n\r\n");
        let config = ParserConfig::new();

        let err = parse_req_line(&mut src, &config).unwrap_err();

        assert!(matches!(err, ParserErr::InvalidInput(_)));
    }

    #[test]
    fn too_many_items_fail() {
        let mut src = mock_reader(b"GET / HTTP/2.0 abc\r\n\r\n");
        let config = ParserConfig::new();

        let err = parse_req_line(&mut src, &config).unwrap_err();

        assert!(matches!(err, ParserErr::TooManyItems(_)));
    }

    #[test]
    fn fail_if_max_size_is_exceeded() {
        let mut reader = mock_reader(b"GET /test HTTP/1.1\r\n\r\n");
        let mut config = ParserConfig::new();

        config.req_line_max_size = 1;

        let err = parse_req_line(&mut reader, &config).unwrap_err();

        assert!(matches!(err, ParserErr::TooLong(_)));
    }
}
