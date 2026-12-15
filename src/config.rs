//! Provides `ParserConfig` type for parsing configuration.
//! 
//! Configuration options includes
//! 
//! - Max request line size
//! - Max body size
//! - Max number of header
//! - Max header fields size
//! 
//! New configuration may be included in future versions.
//! 
//! `CRLF` characteres are considered in the calculation.
//! 
//! For more information see [`ParserConfig`] type documentation.

const MAX_REQUEST_LINE_SIZE: usize = 8 * 1024;
const MAX_BODY_SIZE: usize = 10 * 1024 * 1024;
const MAX_HEADER_SIZE: usize = 16 * 1024;
const MAX_HEADER_COUNT: usize = 100;

/// Configuration options and resource limits for HTTP parsing.
///
/// Default limits:
///
/// - Request line: 8 KiB
/// - Header fields: 16 KiB
/// - Number of header fields: 100
/// - Request body: 10 MiB
///
/// Parsing is aborted when a configured limit is exceeded.
///
/// The resulting error depends on the parsing stage.
/// For example, an oversized request line may produce
/// [`ParseErr::TooLong`], while exceeding the header count
/// may produce [`ParseErr::TooManyItem`].
///
/// These limits help protect the server against excessively
/// large or numerous HTTP request components.
pub struct ParserConfig {
    pub req_line_max_size: usize,
    pub max_header_size: usize,
    pub max_num_header: usize,
    pub max_body_size: usize
}

impl Default for ParserConfig {
    fn default() -> Self {
        Self {
            req_line_max_size: MAX_REQUEST_LINE_SIZE,
            max_header_size: MAX_HEADER_SIZE,
            max_num_header: MAX_HEADER_COUNT,
            max_body_size: MAX_BODY_SIZE
        }
    }
}

impl ParserConfig {
    /// Returns the max size of request line.
    pub fn request_line_max_size(&self) -> usize {
        self.req_line_max_size
    }

    /// Returns the max size of header.
    pub fn header_max_size(&self) -> usize {
        self.max_header_size
    }

    /// Returns the max number of headers.
    pub fn number_of_headers(&self) -> usize {
        self.max_num_header 
    }

    /// Returns the max size of message body
    pub fn max_body_size(&self) -> usize {
        self.max_body_size 
    }
}
