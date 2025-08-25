// Alarm module for Tire Pressure Monitoring System
pub struct Alarm {
    is_alarm_on: bool,
}

impl Alarm {
    pub fn new() -> Self {
        Self { is_alarm_on: false }
    }

    pub fn is_alarm_on(&self) -> bool {
        self.is_alarm_on
    }

    pub fn check(&mut self, pressure: f64) {
        const LOW_PRESSURE_THRESHOLD: f64 = 17.0;
        const HIGH_PRESSURE_THRESHOLD: f64 = 21.0;
        if pressure < LOW_PRESSURE_THRESHOLD || pressure > HIGH_PRESSURE_THRESHOLD {
            self.is_alarm_on = true;
        }
    }
}

// Sensor interface for Tire Pressure Monitoring System
pub trait Sensor {
    fn pop_next_pressure_psi_value(&self) -> f64;
}

// // Example of an Actual Sensor implementation.
// struct ActualSensor{
//     adc: AdcDriver,
// }
// impl ActualSensor {
//     fn new(adc: AdcDriver) -> Self {
//         Self { adc }
//     }
// }
// impl Sensor for ActualSensor {
//     fn pop_next_pressure_psi_value(&self) -> f64 {
//         let raw = self.adc.read();
//         (raw as f64) * CONVERSION_FACTOR
//     }
// }
// const CONVERSION_FACTOR: f64 = 42.0;

// // Example of a Test Double for Sensor
// // This would normally be in the unit test file
// // The example is a Stub that always returns 12.0
// struct TwelveStub;
// impl Sensor for TwelveStub {
//     fn pop_next_pressure_psi_value(&self) -> f64 {
//         12.0
//     }
// }
