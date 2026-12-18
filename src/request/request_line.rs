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
    let mut size: usize = 0;

    loop {
        let buf = src.fill_buf().map_err(ParserErr::Io)?;

        if buf.is_empty() {
            return Err(ParserErr::InvalidInput("Connection Closed".to_owned()));
        }

        if let Some(pos) = find_line(buf) {
            let line = buf[..pos].to_owned();
            let length = line.len() + 2;

            src.consume(length);
            size += length;

            if size > config.req_line_max_size {
                return Err(ParserErr::TooLong(414));
            }

            let mut items = line.split(|byte| *byte == b' ');

            let met = items
                .next()
                .ok_or(ParserErr::InvalidInput("Method not found".into()))?;
            let tar = items
                .next()
                .ok_or(ParserErr::InvalidInput("Target not Found".into()))?;
            let ver = items
                .next()
                .ok_or(ParserErr::InvalidInput("Version not Found".into()))?;

            if items.next().is_some() {
                return Err(ParserErr::TooManyItems(400));
            }

            let method =
                std::str::from_utf8(met).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

            let target =
                std::str::from_utf8(tar).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

            let version =
                std::str::from_utf8(ver).map_err(|err| ParserErr::InvalidInput(err.to_string()))?;

            let met = Method::to_method(method).ok_or_else(|| {
                let message = format!("Unknown method: {}", method.to_owned());
                ParserErr::InvalidInput(message)
            })?;

            let ver = HttpVersion::from(version);

            if let HttpVersion::Unsupported(v) = ver {
                return Err(ParserErr::UnsupportedHttpVersion(v.clone()));
            }

            let req_start_line = RequestLine::build(ver, met, target);

            break Ok(req_start_line);
        }
    }
}

use std::io::Cursor;

#[allow(dead_code)] // clippy issues 
fn mock_reader(inner: &[u8]) -> BufReader<Cursor<Vec<u8>>> {
    let mut src = Cursor::new(inner.to_vec());
    src.set_position(0);

    BufReader::new(src)
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn parse_request_line() {
        let mut src = mock_reader(b"GET / HTTP/1.1\r\n\r\n");
        let config = ParserConfig::new();
        parse_req_line(&mut src, &config).unwrap();
    }

    #[test]
    fn parsed_content_is_correct() {
        let mut src = mock_reader(b"GET / HTTP/1.1\r\n\r\n");
        let config = ParserConfig::new();
        let res = parse_req_line(&mut src, &config).unwrap();

        match res.method() {
            Method::GET => {}
            _ => panic!(),
        }

        match res.version() {
            HttpVersion::V1 => {}
            _ => panic!(),
        }

        assert_eq!(res.target(), "/");
    }

    #[test]
    fn unsupported_http_version_fail() -> Result<(), ()> {
        let mut src = mock_reader(b"GET / HTTP/2.0\r\n\r\n");
        let config = ParserConfig::new();
        let res = parse_req_line(&mut src, &config).err().unwrap();

        match res {
            ParserErr::UnsupportedHttpVersion(_) => Ok(()),
            _ => Err(()),
        }
    }

    #[test]
    fn invalid_input_fail() -> Result<(), ()> {
        let mut src = mock_reader(b"GET HTTP/2.0\r\n\r\n");
        let config = ParserConfig::new();
        let res = parse_req_line(&mut src, &config).err().unwrap();

        match res {
            ParserErr::InvalidInput(_) => Ok(()),
            _ => Err(()),
        }
    }

    #[test]
    fn too_many_items_fail() -> Result<(), ()> {
        let mut src = mock_reader(b"GET / HTTP/2.0 abc\r\n\r\n");
        let config = ParserConfig::new();
        let res = parse_req_line(&mut src, &config).err().unwrap();

        match res {
            ParserErr::TooManyItems(_) => Ok(()),
            _ => Err(()),
        }
    }

    #[test]
    #[should_panic]
    fn fail_if_max_size_is_exceeded() {
        let mut reader = mock_reader(b"GET /test HTTP/1.1\r\n\r\n");
        let mut config = ParserConfig::new();

        config.req_line_max_size = 1;

        let _ = parse_req_line(&mut reader, &config).unwrap();
    }
}
