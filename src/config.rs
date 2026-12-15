/// Max request line size for a request. By default the size is `8kib`. 
const MAX_REQUEST_LINE_SIZE: usize = 8 * 1024;
/// Default header max size. 
const MAX_HEADER_SIZE: usize = 16 * 1024;
/// Default number of headers.
const MAX_HEADER_COUNT: usize = 100;
/// Default max body size value.
const MAX_BODY_SIZE: usize = 10 * 1024 * 1024;

/// Configurations for the parsing process.
///
/// You can change the parsing behavior process setting configurations.
/// It includes, but it's not limited to: Policy of max size.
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
    /// Returns  the current request line max size.
    pub fn request_line_max_size(&self) -> usize {
        self.req_line_max_size
    }

    /// Returns the current header max size.
    pub fn header_max_size(&self) -> usize {
        self.max_header_size
    }

    /// Returns the max  number of headers.
    pub fn number_of_headers(&self) -> usize {
        self.max_num_header 
    }

    /// Returns the max  number of headers.
    pub fn max_body_size(&self) -> usize {
        self.max_body_size 
    }
}
