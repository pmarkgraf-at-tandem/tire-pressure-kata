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

// Sensor module for Tire Pressure Monitoring System
pub struct Sensor;

impl Sensor {
    pub fn new() -> Self {
        Self
    }

    pub fn pop_next_pressure_psi_value(&self) -> f64 {
        // In a real system, this would interface with hardware.
        // Here, we return a dummy value for demonstration.
        18.0
    }
}
