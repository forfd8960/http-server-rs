use std::collections::HashMap;

pub struct Request {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn new(
        method: String,
        path: String,
        query: HashMap<String, String>,
        headers: Vec<(String, String)>,
        body: Vec<u8>,
    ) -> Self {
        Self {
            method,
            path,
            query,
            headers,
            body,
        }
    }
}

pub fn parse_request(raw_request: &[u8]) -> Option<Request> {
    // use httparse to parse the raw HTTP request bytes and construct a Request object
    None
}
