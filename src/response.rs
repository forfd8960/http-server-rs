use crate::common::StatusCode;

pub struct Response {
    pub status_code: StatusCode,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}
