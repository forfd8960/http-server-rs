use std::collections::HashMap;

use crate::errors::HttpError;

#[derive(Debug, PartialEq)]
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

pub fn parse_request(raw_request: &[u8]) -> Result<Request, HttpError> {
    // use httparse to parse the raw HTTP request bytes and construct a Request object
    let mut headers = [httparse::EMPTY_HEADER; 16];
    let mut req = httparse::Request::new(&mut headers);

    let body_offset = match req.parse(raw_request) {
        Ok(httparse::Status::Complete(body_offset)) => body_offset,
        Ok(httparse::Status::Partial) => {
            return Err(HttpError::ParseError("Incomplete HTTP request".to_string()));
        }
        Err(e) => return Err(HttpError::ParseError(e.to_string())),
    };

    let method = req.method.ok_or_else(|| {
        HttpError::ParseError("HTTP method is missing in the request".to_string())
    })?;

    let full_path = req
        .path
        .ok_or_else(|| HttpError::ParseError("HTTP path is missing in the request".to_string()))?;

    let parsed_headers = req
        .headers
        .iter()
        .map(|h| {
            (
                h.name.to_string(),
                String::from_utf8_lossy(h.value).to_string(),
            )
        })
        .collect();

    let (path, query) = parse_path_and_query(full_path);

    let body = raw_request[body_offset..].to_vec();

    Ok(Request::new(
        method.to_string(),
        path,
        query,
        parsed_headers,
        body,
    ))
}

/// Splits a request target like `/search?q=rust&page=1` into:
/// - path:  `/search`
/// - query: `{"q": "rust", "page": "1"}`
fn parse_path_and_query(full_path: &str) -> (String, HashMap<String, String>) {
    let mut parts = full_path.splitn(2, '?');
    let path = parts.next().unwrap_or("").to_string();
    let query_str = parts.next().unwrap_or("");

    let query = query_str
        .split('&')
        .filter_map(|pair| {
            let mut kv = pair.splitn(2, '=');
            if let (Some(key), Some(value)) = (kv.next(), kv.next()) {
                Some((key.to_string(), value.to_string()))
            } else {
                None
            }
        })
        .collect();

    (path, query)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_request_no_method() {
        let raw_request = b"/search?q=rust HTTP/1.1\r\nHost: example.com\r\n\r\n";
        let err = parse_request(raw_request);
        assert_eq!(
            err,
            Err(HttpError::ParseError(
                "invalid token".to_string()
            ))
        );
    }

    #[test]
    fn test_parse_request_no_path() {
        let raw_request = b"GET HTTP/1.1\r\nHost: example.com\r\n\r\n";
        let err = parse_request(raw_request);
        assert_eq!(err, Err(HttpError::ParseError("invalid token".to_string())));
    }

    #[test]
    fn test_parse_request() {
        let raw_request = b"GET /search?q=rust&page=1 HTTP/1.1\r\nHost: example.com\r\n\r\n";
        let request = parse_request(raw_request).unwrap();

        assert_eq!(request.method, "GET");
        assert_eq!(request.path, "/search");
        assert_eq!(request.query.get("q").unwrap(), "rust");
        assert_eq!(request.query.get("page").unwrap(), "1");
        assert_eq!(request.headers.len(), 1);
        assert_eq!(request.headers[0].0, "Host");
        assert_eq!(request.headers[0].1, "example.com");
        assert!(request.body.is_empty());
    }

    #[test]
    fn test_parse_request_with_body() {
        let raw_request =
            b"POST /submit HTTP/1.1\r\nHost: example.com\r\nContent-Length: 11\r\n\r\nHello World";
        let request = parse_request(raw_request).unwrap();

        assert_eq!(request.method, "POST");
        assert_eq!(request.path, "/submit");
        assert!(request.query.is_empty());
        assert_eq!(request.headers.len(), 2);
        assert_eq!(request.headers[0].0, "Host");
        assert_eq!(request.headers[0].1, "example.com");
        assert_eq!(request.headers[1].0, "Content-Length");
        assert_eq!(request.headers[1].1, "11");
        assert_eq!(request.body, b"Hello World".to_vec());
    }
}
