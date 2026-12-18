//! Tools for framing mechanism validation.

use cinis_http_core::headers::Header;

use crate::error::ParserErr;

pub(crate) enum BodyProcessMethod {
    TransferCoding,
    ContentLength,
    None,
}

/// Checks and get the framing mechanism request 
/// by the client.
pub(crate) fn body_framing_method(
    headers: Option<&Header>,
) -> Result<BodyProcessMethod, ParserErr> {
    let Some(headers) = headers else {
        return Ok(BodyProcessMethod::None);
    };

    let is_transfer = headers.check_key("transfer-encoding");
    let is_content = headers.check_key("content-length");

    match (is_content, is_transfer) {
        (true, true) => Err(ParserErr::ConflictingBodyFraming),
        (true, false) => Ok(BodyProcessMethod::ContentLength),
        (false, true) => Ok(BodyProcessMethod::TransferCoding),
        (false, false) => Ok(BodyProcessMethod::None),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use core::panic;

    #[test]
    fn return_correct_framing_method() {
        let mut headers = Header::new();

        headers.insert_header(("content-length", "12"));

        let framing = body_framing_method(Some(headers).as_ref()).unwrap();
        let framing = matches!(framing, BodyProcessMethod::ContentLength);

        if !framing {
            panic!()
        }
    }

    #[test]
    #[should_panic]
    fn conflicting_framing_headers_return_error() {
        let mut headers = Header::new();

        headers.insert_header(("Content-Length", "12"));
        headers.insert_header(("Transfer-Encoding", "chunked"));

        body_framing_method(Some(headers).as_ref()).unwrap();
    }

    #[test]
    fn framing_header_not_exists() {
        let res = body_framing_method(None).unwrap();
        let res = matches!(res, BodyProcessMethod::None);

        if !res {
            panic!()
        }
    }
}
