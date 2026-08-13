use crate::prelude::*;
use rppal::{
    gpio::{Gpio, Level, OutputPin},
    pwm::{Channel, Polarity, Pwm},
};
use std::str::FromStr;

pub trait FanDriver {
    fn power(&self) -> u8;
    fn set_power(&mut self, val: u8);
}

pub struct FanDriverPwm(Pwm);
impl FanDriver for FanDriverPwm {
    fn power(&self) -> u8 {
        match self.0.duty_cycle() {
            Ok(v) => (100.0 * v) as u8,
            _ => 0,
        }
    }
    fn set_power(&mut self, val: u8) {
        self.0.set_duty_cycle(val as f64 / 100.0).ok();
    }
}
pub struct FanDriverGpio(OutputPin);
impl FanDriver for FanDriverGpio {
    fn power(&self) -> u8 {
        match self.0.is_set_high() {
            true => 1,
            _ => 0,
        }
    }
    fn set_power(&mut self, val: u8) {
        self.0.write(Level::from(val))
    }
}

///
/// FanDriverConfig
///
pub struct FanDriverConfig {
    /// fan shutdown temperature threshold
    pub stt_off: i32,
    /// temperature threshold for turning on the fan
    pub stt_on: i32,
    /// temperature threshold of minimum PWM fan mode
    pub stt_calm: i32,
    /// PWM control minimum level (default value is 50%)
    pub pwm_power_min: u8,
    /// PWM frequency
    pub pwm_freq: f64,
    /// fan activation flag at minimum threshold
    /// false value - use stt_off for activation
    /// true value - use stt_on for activation
    pub stt_activate_by_low: bool,
    /// fan control mode via PWM or usual signal (on|off)
    pub mode: FanDriverMode,
}
impl FanDriverConfig {
    pub const GPIO_PWM_POWER_MAX: u8 = 100;

    pub fn new(is_pwm: bool) -> Self {
        Self {
            stt_off: cfg::SENS_TEMP_THRESHOLD_OFF,
            stt_on: cfg::SENS_TEMP_THRESHOLD_ON,
            stt_calm: cfg::SENS_TEMP_THRESHOLD_CALM,
            pwm_power_min: cfg::GPIO_PWM_POWER_MIN,
            pwm_freq: cfg::GPIO_PWM_FREQ,
            stt_activate_by_low: false,
            mode: FanDriverMode::new(is_pwm),
        }
    }
    pub fn build_driver(&self) -> Result<Box<dyn FanDriver>, CommonError> {
        match self.mode {
            FanDriverMode::Pwm(channel) => {
                let channel = Channel::try_from(channel)?;
                let pwm =
                    Pwm::with_frequency(channel, cfg::GPIO_PWM_FREQ, 0.0, Polarity::Normal, true)?;
                Ok(Box::new(FanDriverPwm(pwm)))
            }
            FanDriverMode::Gpio(pin) => {
                let gpio = Gpio::new()?;
                let pin = gpio.get(pin)?.into_output();
                Ok(Box::new(FanDriverGpio(pin)))
            }
        }
    }
    pub fn stt_activate(&self) -> i32 {
        match self.stt_activate_by_low {
            true => self.stt_calm,
            false => self.stt_on,
        }
    }
    pub fn map_power(&self, cpu_temp: i32) -> u8 {
        if cpu_temp <= self.stt_calm {
            return self.pwm_power_min;
        }
        if cpu_temp >= self.stt_on {
            return Self::GPIO_PWM_POWER_MAX;
        }
        let k = (cpu_temp - self.stt_calm) as f32 / (self.stt_on - self.stt_calm) as f32;
        self.pwm_power_min + ((Self::GPIO_PWM_POWER_MAX - self.pwm_power_min) as f32 * k) as u8
    }
}
impl Default for FanDriverConfig {
    fn default() -> Self {
        Self::new(true)
    }
}
impl std::fmt::Display for FanDriverConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Fan driver pin: {}", self.mode)?;
        writeln!(f, "Sensor temp threshold off: {}", self.stt_off)?;
        writeln!(f, "Sensor temp threshold on: {}", self.stt_on)?;
        writeln!(f, "Sensor temp threshold calm: {}", self.stt_calm)?;
        writeln!(f, "Pwm power min: {}", self.pwm_power_min)?;
        writeln!(f, "Pwm frequency: {}", self.pwm_freq)?;
        write!(
            f,
            "Activate fan by low temp threshold: {}",
            self.stt_activate_by_low
        )?;
        Ok(())
    }
}
pub enum FanDriverMode {
    Pwm(u8),
    Gpio(u8),
}
impl FanDriverMode {
    pub fn new(is_pwm: bool) -> Self {
        match is_pwm {
            true => Self::Pwm(cfg::GPIO_PWM_FAN),
            false => Self::Gpio(cfg::GPIO_PIN_FAN),
        }
    }
}
impl Default for FanDriverMode {
    fn default() -> Self {
        Self::new(true)
    }
}
impl FromStr for FanDriverMode {
    type Err = CommonError;

    fn from_str(spin: &str) -> Result<Self, Self::Err> {
        if &spin[0..3] == "pwm"
            && let Ok(channel) = spin[3..].parse::<u8>()
        {
            return Ok(FanDriverMode::Pwm(channel));
        }
        if &spin[0..4] == "gpio"
            && let Ok(pin) = spin[4..].parse::<u8>()
        {
            return Ok(FanDriverMode::Gpio(pin));
        }
        Err(CommonError::Context(format!(
            "parse pin value error: {}",
            spin
        )))
    }
}
impl std::fmt::Display for FanDriverMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pwm(channel) => write!(f, "pwm{}", channel)?,
            Self::Gpio(pin) => write!(f, "gpio{}", pin)?,
        }
        Ok(())
    }
}

pub fn read_driver_config() -> Result<FanDriverConfig, CommonError> {
    let mut dconf = FanDriverConfig::default();
    fn parse_var<T: std::str::FromStr>(var: &str) -> Option<T> {
        match std::env::var(var) {
            Ok(s) => s.parse::<T>().ok(),
            Err(_) => None,
        }
    }
    if let Some(val) = parse_var::<u32>("RPIF_STT_OFF") {
        dconf.stt_off = val as i32;
    }
    if let Some(val) = parse_var::<u32>("RPIF_STT_ON") {
        dconf.stt_on = val as i32;
    }
    if let Some(val) = parse_var::<u32>("RPIF_STT_CALM") {
        dconf.stt_calm = val as i32;
    }
    if let Some(val) = parse_var::<u8>("RPIF_STT_ACTIVATE_BY_LOW") {
        dconf.stt_activate_by_low = val > 0;
    }
    let Ok(fan_pin) = std::env::var("RPIF_PIN") else {
        return Ok(dconf);
    };
    let mode = FanDriverMode::from_str(&fan_pin)?;
    dconf.mode = mode;
    Ok(dconf)
}
