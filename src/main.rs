extern crate rpi_fan;
mod doctor;

use rpi_fan::prelude::*;
use std::{thread, time::Duration};

const APPNAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");

const HELP: &str = r#"rpi-fan
    doctor     - check setting and environment
    print-temp - print temperature sensor readings
    ctrl       - run fan controller
    status     - send signal to show server status
    auto       - auto control power over pwm
    manual PWR - set PWR (0..100) power value (auto shutdown)
    force PWR  - set force PWR(0..100) power value
    -V | --version - output version info
"#;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args();
    let _ = args.next();
    let cmd = args.next();

    let Some(cmd) = cmd else {
        println!("{}", HELP);
        return Ok(());
    };

    if let Ok(true) = std::fs::exists(cfg::ENV_FILEPATH) {
        dotenv::from_filename(cfg::ENV_FILEPATH).ok();
    }

    match cmd.as_str() {
        "doctor" => doctor::main_doctor(),
        "print-temp" => main_print_temp(),
        "ctrl" => main_fan_controller(read_driver_config()?),
        "status" => main_status(),
        "auto" => main_work_mode(WorkMode::Auto),
        "power" | "manual" | "p" | "m" => match args.next() {
            Some(arg) => {
                let pwr = arg.parse::<u8>()?;
                main_work_mode(WorkMode::Manual(pwr))
            }
            _ => {
                println!("{}", HELP);
                Ok(())
            }
        },
        "force" | "f" => match args.next() {
            Some(arg) => {
                let pwr = arg.parse::<u8>()?;
                main_work_mode(WorkMode::Force(pwr))
            }
            _ => {
                println!("{}", HELP);
                Ok(())
            }
        },
        "-V" | "--version" => {
            println!("{} v{}", APPNAME, VERSION);
            Ok(())
        }
        _ => {
            println!("{}", HELP);
            Ok(())
        }
    }
}

fn main_print_temp() -> anyhow::Result<()> {
    let t = read_cpu_temp(cfg::CPU_TEMP_FILEPATH)?;
    println!("{}", t);
    Ok(())
}

fn main_status() -> anyhow::Result<()> {
    use std::io::{BufRead, BufReader};

    let running = Running::new(); // Ctrl+C handler
    let mut client = IPCClient::connect(cfg::IPC_SOCK_ADDR)?;
    client.send_command_status()?;

    for message in BufReader::new(client.0).split(0) {
        if !running.is_enable() {
            break;
        }
        let message = message?;
        let response = String::from_utf8(message)?;
        println!("{}", response);
    }
    Ok(())
}

fn main_work_mode(mode: WorkMode) -> anyhow::Result<()> {
    let mut client = IPCClient::connect(cfg::IPC_SOCK_ADDR)?;
    client.send_command_work_mode(mode)?;
    Ok(())
}

fn main_fan_controller(dconf: FanDriverConfig) -> anyhow::Result<()> {
    let running = Running::new(); // Ctrl+C handler
    let ipc = IPCChannel::new(cfg::IPC_SOCK_ADDR, running.clone())?;
    let t_delay = Duration::from_millis(cfg::MAIN_LOOP_UPDATE_MS);
    let mut timer = Duration::default();
    let mut fan = dconf.build_driver()?;
    let mut fan_enable = false;

    while running.is_enable() {
        timer += t_delay;
        if timer >= Duration::from_secs(cfg::SENSOR_TIMEOUT_UPDATE_SEC) {
            timer = Duration::default();
            let cpu_temp = read_cpu_temp(cfg::CPU_TEMP_FILEPATH).unwrap_or(0);

            if cpu_temp <= dconf.stt_off {
                fan_enable = false;
                fan.set_power(0);
            }
            if cpu_temp >= dconf.stt_activate() {
                fan_enable = true;
            }
            match ipc.get_mode() {
                WorkMode::Auto =>{
                    if fan_enable {
                        fan.set_power(dconf.map_power(cpu_temp));
                    }
                }
                WorkMode::Manual(pwr) => {
                    if fan_enable {
                        fan.set_power(pwr);
                    }
                }
                WorkMode::Force(pwr) => fan.set_power(pwr),
            };
            println!("FAN CTRL: {}, mode = {}", fan.power() as i32, ipc.get_mode());
            ipc.set_status(cpu_temp, 0, fan.power() as i32)
                .expect("Fail set status by IPC");
        }
        thread::sleep(t_delay);
    }
    Ok(())
}
