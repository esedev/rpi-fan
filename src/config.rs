pub const ENV_FILEPATH: &str = "/etc/rpi-fan.env";
pub const CPU_TEMP_FILEPATH: &str = "/sys/devices/virtual/thermal/thermal_zone0/temp";
pub const IPC_SOCK_ADDR: &str = "/tmp/rpi-fan-srv-sock"; // ipc unix socket

pub const GPIO_PIN_FAN: u8 = 18;
pub const GPIO_PWM_FAN: u8 = 0; // PIN 18
pub const GPIO_PWM_FREQ: f64 = 10_000.0;
pub const GPIO_PWM_POWER_MIN: u8 = 70;

pub const MAIN_LOOP_UPDATE_MS: u64 = 40; // ms
pub const SENSOR_TIMEOUT_UPDATE_SEC: u64 = 2; // seconds

pub const SENS_TEMP_THRESHOLD_OFF: i32 = 45_000;
pub const SENS_TEMP_THRESHOLD_ON: i32 = 55_000;
pub const SENS_TEMP_THRESHOLD_CALM: i32 = 50_000;
