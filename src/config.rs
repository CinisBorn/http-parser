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
    req_line_max_size: usize,
    max_header_size: usize,
    max_num_header: usize,
    max_body_size: usize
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
    /// Sets a request line max size. By default, the max size is `8kib` .
    /// See [`MAX_REQUEST_LINE_SIZE`].
    pub fn set_request_line_max_size(&mut self, value: usize) {
        self.req_line_max_size = value
    }

    /// Returns  the current request line max size.
    pub fn request_line_max_size(&self) -> usize {
        self.req_line_max_size
    }

    /// Sets the max size of request header. 
    pub fn set_header_max_size(&mut self, value: usize) {
        self.max_header_size = value
    }
    
    /// Returns the current header max size.
    pub fn header_max_size(&self) -> usize {
        self.max_header_size
    }

    pub fn set_max_num_headers(&mut self, value: usize) {
        self.max_num_header = value
    }
    
    /// Returns the max  number of headers.
    pub fn number_of_headers(&self) -> usize {
        self.max_num_header 
    }

    /// Sets the max body size from a request. 
    pub fn set_max_body_size(&mut self, value: usize) {
        self.max_body_size = value
    }
    
    /// Returns the max  number of headers.
    pub fn max_body_size(&self) -> usize {
        self.max_body_size 
    }
}
