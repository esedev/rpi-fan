use rppal::{gpio, pwm};
use std::{
    io::{self},
    num::ParseIntError,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CommonError {
    #[error("I/O error: '{path}', {source}")]
    WhichIo { source: io::Error, path: String },
    #[error("{0}")]
    Context(String),
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("Parsing error: {0}")]
    Parsing(#[from] ParseIntError),
    #[error("Pwm error: {0}")]
    Pwm(#[from] pwm::Error),
    #[error("Gpio error: {0}")]
    Gpio(#[from] gpio::Error),
}

macro_rules! common_err_io {
    ($p:expr) => {
        |e| CommonError::WhichIo {
            source: e,
            path: $p.to_string(),
        }
    };
}

macro_rules! common_err_cntx {
    ($c:expr) => {
        |e| CommonError::Context(format!("{}, {}", $c, e))
    };
}
