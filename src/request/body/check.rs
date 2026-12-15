use cinis_http_core::headers::Header;

use crate::error::ParserErr;

pub(crate) enum BodyProcessMethod {
    TransferCoding,
    ContentLength,
    None,
}

pub(crate) fn body_framing_method(
    headers: Option<&Header>,
) -> Result<BodyProcessMethod, ParserErr> {
    if let Some(headers) = headers {
        let is_transfer = headers.check_key("transfer-encoding");
        let is_content = headers.check_key("content-length");

        if is_content && is_transfer {
            return Err(ParserErr::ConflictingBodyFraming);
        }

        if is_content {
            return Ok(BodyProcessMethod::ContentLength);
        } else {
            return Ok(BodyProcessMethod::TransferCoding);
        }
    } else {
        return Ok(BodyProcessMethod::None);
    }
}

#[cfg(test)]
mod framing {
    use super::*;

    #[test]
    fn return_correct_framing_method() {
        let mut headers = Header::new();

        headers.insert_header((
            "content-length", 
            "12"
        ));

        match body_framing_method(Some(headers).as_ref()).unwrap() {
            BodyProcessMethod::ContentLength => assert!(true),
            _ => assert!(false),
        }
    }

    #[test]
    #[should_panic]
    fn conflict_is_error() {
        let mut headers = Header::new();

        headers.insert_header((
            "Content-Length", 
            "12"
        ));
        
        headers.insert_header((
            "Transfer-Encoding", 
            "chunked"
        ));

        body_framing_method(Some(headers).as_ref()).unwrap();
    }

    #[test]
    fn header_not_exists() {
        let res = body_framing_method(None).unwrap();

        match res {
            BodyProcessMethod::None => assert!(true),
            _ => assert!(false),
        }
    }
}
