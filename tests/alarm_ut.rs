use tire_pressure::Alarm;

#[test]
fn alarm_turns_on_when_pressure_too_low() {
    let mut alarm = Alarm::new();
    alarm.check(16.0);
    assert!(alarm.is_alarm_on());
}

#[test]
fn alarm_turns_on_when_pressure_too_high() {
    let mut alarm = Alarm::new();
    alarm.check(22.0);
    assert!(alarm.is_alarm_on());
}

#[test]
fn alarm_stays_off_when_pressure_normal() {
    let mut alarm = Alarm::new();
    alarm.check(18.0);
    assert!(!alarm.is_alarm_on());
}
