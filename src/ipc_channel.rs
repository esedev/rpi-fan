use std::{
    io::{self, Read, Write},
    os::unix::{
        net::{UnixListener, UnixStream},
        prelude::PermissionsExt,
    },
    fmt,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

use crate::prelude::*;

#[derive(Copy, Clone)]
pub enum WorkMode {
    Auto,
    Manual(u8),
    Force(u8)
}
impl fmt::Display for WorkMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        match self {
            Self::Auto => write!(f, "auto"),
            Self::Manual(pwr) => write!(f, "manual({})", pwr),
            Self::Force(pwr) => write!(f, "force({})", pwr),
        }
    }
}
#[derive(Copy, Clone, Default)]
pub struct WorkStatus {
    pub temp: i32,
    pub power: i32,
}

#[repr(u8)]
#[derive(Default, Copy, Clone)]
enum IPCCommand {
    #[default]
    Unknown = 0x00,
    Status = 0x01,
    ModeAuto = 0x10,
    ModeManual = 0x11,
    ModeForce = 0x12,
}
impl From<u8> for IPCCommand {
    fn from(v: u8) -> Self {
        match v {
            0x01 => Self::Status,
            0x10 => Self::ModeAuto,
            0x11 => Self::ModeManual,
            0x12 => Self::ModeForce,
            _ => Self::Unknown,
        }
    }
}

pub struct IPCChannel {
    mode: Arc<Mutex<WorkMode>>,
    status: Arc<Mutex<WorkStatus>>,
}
impl IPCChannel {
    pub fn new(addr: &str, running: Running) -> Result<Self, CommonError> {
        Self::cleanup(addr)?;
        let mode = Arc::new(Mutex::new(WorkMode::Auto));
        let status = Arc::new(Mutex::new(WorkStatus::default()));
        let (m, s) = (mode.clone(), status.clone());
        let addr = addr.to_string();

        thread::spawn(move || {
            match Self::start_ipc_server(&addr, running, m, s) {
                Err(e) => eprintln!("{}", e),
                _ => {}
            }
            match Self::cleanup(&addr) {
                Err(e) => eprintln!("{}", e),
                _ => {}
            }
        });
        Ok(Self { mode, status })
    }
    pub fn cleanup(addr: &str) -> Result<bool, CommonError> {
        if !Self::is_exist(addr) {
            return Ok(false);
        }
        std::fs::remove_file(addr).map_err(common_err_io!(addr))?;
        Ok(true)
    }
    pub fn is_exist(addr: &str) -> bool {
        std::fs::metadata(addr).is_ok()
    }
    pub fn get_mode(&self) -> WorkMode {
        *self.mode.lock().unwrap()
    }
    pub fn set_status(&self, temp: i32, _mid: i32, pwr: i32) -> Result<(), CommonError> {
        {
            let mut status = self.status.lock().unwrap();
            status.temp = temp;
            status.power = pwr;
        }
        Ok(())
    }

    fn start_ipc_server(
        addr: &str,
        running: Running,
        mode: Arc<Mutex<WorkMode>>,
        status: Arc<Mutex<WorkStatus>>,
    ) -> Result<(), CommonError> {
        println!("START IPC_SERVER!!!");
        let listener = UnixListener::bind(addr).map_err(common_err_io!(addr))?;
        {
            let path = listener.local_addr()?;
            let path = path.as_pathname().unwrap();
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o777))?;
        }

        listener.set_nonblocking(true).map_err(common_err_cntx!(
            "Could not set non blocking mode for socket"
        ))?;

        let t_delay = Duration::from_millis(cfg::MAIN_LOOP_UPDATE_MS);
        for stream in listener.incoming() {
            if !running.is_enable() {
                break;
            }
            match stream {
                Ok(stream) => {
                    let (r, m, s) = (running.clone(), mode.clone(), status.clone());
                    println!("INCOM: ");
                    thread::spawn(|| Self::handle_ipc_client(r, m, s, stream));
                }
                Err(err) => {
                    if err.kind() != io::ErrorKind::WouldBlock {
                        dbg!(err);
                        break;
                    }
                }
            }
            thread::sleep(t_delay);
        }
        Ok(())
    }

    fn handle_ipc_client(
        running: Running,
        mode: Arc<Mutex<WorkMode>>,
        status: Arc<Mutex<WorkStatus>>,
        mut stream: UnixStream,
    ) -> anyhow::Result<()> {
        let mut buf: Vec<u8> = Vec::with_capacity(2);
        stream
            .read_to_end(&mut buf)
            .map_err(common_err_cntx!("Failed at reading the unix stream"))?;
        stream
            .shutdown(std::net::Shutdown::Read)
            .map_err(common_err_cntx!("Could not shutdown reading on the stream"))?;

        match IPCCommand::from(buf[0]) {
            // set work-mode Auto
            IPCCommand::ModeAuto => {
                let mut mode = mode.lock().unwrap();
                *mode = WorkMode::Auto;
                println!("SET MODE: {}", *mode);
            }
            // set work-mode Manual with power 0..100
            IPCCommand::ModeManual => {
                let power = std::cmp::min(buf[1], 100);
                let mut mode = mode.lock().unwrap();
                *mode = WorkMode::Manual(power);
                println!("SET MODE: {}", *mode);
            }
            IPCCommand::ModeForce => {
                let power = std::cmp::min(buf[1], 100);
                let mut mode = mode.lock().unwrap();
                *mode = WorkMode::Force(power);
                println!("SET MODE: {}", *mode);
            }
            // send output current service status
            IPCCommand::Status => {
                // send status
                let mut timer = Duration::default();

                while running.is_enable() {
                    let t_delay = Duration::from_millis(cfg::MAIN_LOOP_UPDATE_MS);
                    timer += t_delay;
                    if timer >= Duration::from_secs(cfg::SENSOR_TIMEOUT_UPDATE_SEC) {
                        timer = Duration::default();
                        let ws = { *status.lock().unwrap() };
                        let sm = match *mode.lock().unwrap() {
                            WorkMode::Auto => 'A',
                            WorkMode::Manual(_) => 'M',
                            WorkMode::Force(_) => 'F',
                        };
                        let msg = format!("temp: {}, power: {}, mode: {}\0", ws.temp, ws.power, sm);
                        stream
                            .write(msg.as_bytes())
                            .map_err(common_err_cntx!("Failed at writing onto the unix stream"))?;
                        stream.flush()?;
                    }
                    thread::sleep(t_delay);
                }
            }
            _ => {
                // nothing
            }
        }
        Ok(())
    }
}

pub struct IPCClient(pub UnixStream);

impl IPCClient {
    pub fn connect(addr: &str) -> Result<Self, CommonError> {
        let stream = UnixStream::connect(addr)?;
        Ok(Self(stream))
    }
    pub fn send_command_work_mode(&mut self, mode: WorkMode) -> Result<(), CommonError> {
        match mode {
            WorkMode::Auto => self.one_shot(&[IPCCommand::ModeAuto as u8, 0x00]),
            WorkMode::Manual(pwr) => self.one_shot(&[IPCCommand::ModeManual as u8, pwr]),
            WorkMode::Force(pwr) => self.one_shot(&[IPCCommand::ModeForce as u8, pwr]),
        }
    }
    pub fn send_command_status(&mut self) -> Result<(), CommonError> {
        self.one_shot(&[IPCCommand::Status as u8, 0x00])
    }
    fn one_shot(&mut self, data: &[u8]) -> Result<(), CommonError> {
        self.0.write_all(data)?;
        self.0.shutdown(std::net::Shutdown::Write)?;
        Ok(())
    }
}
