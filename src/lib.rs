pub mod config;
#[macro_use]
mod error;
mod fan_driver;
mod ipc_channel;

use simple_signal::{self, Signal};
use std::{
    fs::File,
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

pub mod prelude {
    pub use super::config as cfg;
    pub use super::error::CommonError;
    pub use super::fan_driver::{
        FanDriver, FanDriverConfig, FanDriverGpio, FanDriverMode, FanDriverPwm, read_driver_config,
    };
    pub use super::ipc_channel::{IPCChannel, IPCClient, WorkMode};
    pub use super::{Running, read_cpu_temp};
}

use self::prelude::*;

#[derive(Clone)]
pub struct Running(pub Arc<AtomicBool>);
impl Default for Running {
    fn default() -> Self {
        Self::new()
    }
}

impl Running {
    pub fn new() -> Self {
        // Ctrl+C handler
        let running = Arc::new(AtomicBool::new(true));
        simple_signal::set_handler(&[Signal::Int, Signal::Term], {
            let running = running.clone();
            move |_| {
                running.store(false, Ordering::SeqCst);
            }
        });
        Self(running)
    }
    pub fn is_enable(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

pub fn read_cpu_temp(filename: &str) -> Result<i32, CommonError> {
    let mut f = File::open(filename).map_err(common_err_io!(filename))?;
    let mut sbuf = String::new();
    f.read_to_string(&mut sbuf)
        .map_err(common_err_io!(filename))?;
    let v = sbuf.trim().parse()?;
    Ok(v)
}
