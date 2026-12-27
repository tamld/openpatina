//! Errors with a fixed code, so that a program can react to them.

use std::fmt;

use serde_json::{Value, json};

#[derive(Debug)]
pub struct Fault {
    pub code: &'static str,
    pub message: String,
}

impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Fault {}

pub fn fault(code: &'static str, message: impl Into<String>) -> crate::Error {
    Box::new(Fault { code, message: message.into() })
}

pub fn not_found(id: &str) -> crate::Error {
    fault("not_found", format!("no record: {id}; find the id with `recall ask` or memory_ask"))
}

pub fn json(e: &crate::Error) -> Value {
    let code = e.downcast_ref::<Fault>().map_or("failed", |f| f.code);
    json!({"error": {"code": code, "message": e.to_string()}})
}
