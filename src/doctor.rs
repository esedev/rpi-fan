use rpi_fan::prelude::*;
use rppal::{
    gpio::Gpio,
    pwm::{Channel, Polarity, Pwm},
};
use std::os::unix::net::{UnixListener, UnixStream};
use std::{thread, time::Duration};

pub fn main_doctor() -> anyhow::Result<()> {
    const CHK: &str = "[\x1b[33mCHECK\x1b[0m]";
    const OK: &str = "[\x1b[32mOK\x1b[0m]";
    const ERR: &str = "[\x1b[31mErr\x1b[0m]";

    println!("{CHK} config '{}' ...", cfg::ENV_FILEPATH);
    let dconf = match std::fs::exists(cfg::ENV_FILEPATH) {
        Ok(true) => match read_driver_config() {
            Ok(dconf) => {
                println!("{OK} loaded");
                dconf
            }
            Err(e) => {
                println!("{ERR} {e}");
                FanDriverConfig::default()
            }
        },
        _ => {
            println!("{OK} config not found, using default values");
            FanDriverConfig::default()
        }
    };
    println!("{dconf}");

    // #[cfg(any(target_arch = "arm", target_arch = "aarch64"))]
    {
        use rppal::system::DeviceInfo;
        println!("[{CHK}] Device info ...");
        match DeviceInfo::new() {
            Ok(info) => println!("{OK} {} ( {} )", info.model(), info.soc()),
            Err(e) => eprintln!("{ERR} {e}"),
        }
    }

    println!("{CHK} thermal sensor {} ...", cfg::CPU_TEMP_FILEPATH);
    match read_cpu_temp(cfg::CPU_TEMP_FILEPATH) {
        Ok(v) => println!("{OK} temp = {v}"),
        Err(e) => eprintln!("{ERR} {e}"),
    }

    println!("{CHK} IPC subsystem, socket: {} ...", cfg::IPC_SOCK_ADDR);
    if IPCChannel::is_exist(cfg::IPC_SOCK_ADDR) {
        println!("{OK} IPC channel is exist");
        match UnixStream::connect(cfg::IPC_SOCK_ADDR) {
            Ok(_) => println!("{OK} connect"),
            Err(e) => eprintln!("{ERR} {e}"),
        }
    } else {
        let mut _sock = None;
        match UnixListener::bind(cfg::IPC_SOCK_ADDR) {
            Ok(v) => {
                println!("{OK} bind");
                _sock = Some(v);
            }
            Err(e) => eprintln!("{ERR} {e}"),
        }
        match UnixStream::connect(cfg::IPC_SOCK_ADDR) {
            Ok(_) => println!("{OK} connect"),
            Err(e) => eprintln!("{ERR} {e}"),
        }
        match IPCChannel::cleanup(cfg::IPC_SOCK_ADDR) {
            Ok(true) => println!("{OK} cleanup"),
            Err(e) => eprintln!("{ERR} {e}"),
            _ => {}
        }
    }

    println!("{CHK} Fan pin {} ...", dconf.mode);
    match dconf.mode {
        FanDriverMode::Pwm(channel) => match Channel::try_from(channel) {
            Ok(pwm_channel) => {
                println!("{OK} Channel::{}", pwm_channel);
                match Pwm::with_frequency(
                    pwm_channel,
                    cfg::GPIO_PWM_FREQ,
                    0.0,
                    Polarity::Normal,
                    true,
                ) {
                    Ok(pwm_pin) => {
                        println!("{OK} PWM: {:?}", pwm_pin);
                        for v in [1.0, 0.5, 0.0] {
                            match pwm_pin.set_duty_cycle(v) {
                                Ok(_) => println!("{OK} PWM set value {:.2}", v),
                                Err(e) => eprintln!("{ERR} PWM set value {:.2}, {e}", v),
                            }
                            thread::sleep(Duration::from_millis(1000));
                        }
                    }
                    Err(e) => eprintln!("{ERR} PWM: {e}"),
                }
            }
            Err(e) => eprintln!("{ERR} Channel: {e}"),
        },
        FanDriverMode::Gpio(gpio_pin) => match Gpio::new() {
            Ok(gpio) => {
                println!("{OK} GPIO");
                match gpio.get(gpio_pin) {
                    Ok(pin) => {
                        let mut pin = pin.into_output();
                        pin.set_high();
                        thread::sleep(Duration::from_millis(1000));
                        pin.set_low();
                        println!("{OK} pin {} output", gpio_pin);
                    }
                    Err(e) => eprintln!("{ERR} {e}"),
                }
            }
            Err(e) => eprintln!("{ERR} {e}"),
        },
    }

    Ok(())
}
