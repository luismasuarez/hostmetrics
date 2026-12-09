//! Parser for Linux `/sys/class/power_supply/*/uevent`.
//!
//! The kernel reports energy in microwatt-hours, charge in microamp-hours,
//! power in microwatts and voltage in microvolts. Optional values are left as
//! `None` instead of being invented.

use std::collections::BTreeMap;

use hostmetrics_model::BatterySnapshot;

const MICRO: f64 = 1_000_000.0;
const MICRO_VOLT_AMP_HOURS: f64 = 1_000_000_000_000.0;
const SECONDS_PER_HOUR: f64 = 3600.0;

/// Parsed contents of one battery `uevent` file.
#[derive(Debug, Clone, PartialEq)]
pub struct BatteryUevent {
    /// Stable identifier, for example `BAT0`.
    pub id: String,
    /// Power supply type reported by the kernel.
    pub kind: Option<String>,
    state: Option<String>,
    percentage: Option<f32>,
    energy_now_wh: Option<f64>,
    energy_full_wh: Option<f64>,
    power_watts: Option<f64>,
    voltage_volts: Option<f32>,
}

impl BatteryUevent {
    /// Parses a `uevent` file. Returns `None` when the name is missing.
    pub fn parse(contents: &str) -> Option<Self> {
        let mut values: BTreeMap<&str, f64> = BTreeMap::new();
        let mut id = None;
        let mut kind = None;
        let mut state = None;

        for line in contents.lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "POWER_SUPPLY_NAME" => id = Some(value.to_owned()),
                "POWER_SUPPLY_TYPE" => kind = Some(value.to_owned()),
                "POWER_SUPPLY_STATUS" => state = normalize_state(value),
                _ => {
                    if let Ok(parsed) = value.parse::<f64>() {
                        values.insert(key, parsed);
                    }
                }
            }
        }

        let id = id?;
        let voltage_uv = values.get("POWER_SUPPLY_VOLTAGE_NOW").copied();
        let voltage_volts = voltage_uv.map(|value| (value / MICRO) as f32);

        let energy_now_wh = energy_wh(&values, "POWER_SUPPLY_ENERGY_NOW")
            .or_else(|| charge_wh(&values, "POWER_SUPPLY_CHARGE_NOW", voltage_uv));
        let energy_full_wh = energy_wh(&values, "POWER_SUPPLY_ENERGY_FULL")
            .or_else(|| charge_wh(&values, "POWER_SUPPLY_CHARGE_FULL", voltage_uv))
            .or_else(|| energy_wh(&values, "POWER_SUPPLY_ENERGY_FULL_DESIGN"));
        let power_watts = power_watts(&values, voltage_uv);
        let percentage = values
            .get("POWER_SUPPLY_CAPACITY")
            .copied()
            .filter(|value| value.is_finite())
            .map(|value| value.clamp(0.0, 100.0) as f32);

        Some(Self {
            id,
            kind,
            state,
            percentage,
            energy_now_wh,
            energy_full_wh,
            power_watts,
            voltage_volts,
        })
    }

    /// Returns whether the device looks like a battery.
    pub fn is_battery(&self) -> bool {
        match &self.kind {
            Some(kind) => kind.eq_ignore_ascii_case("battery"),
            None => self.id.to_ascii_uppercase().starts_with("BAT"),
        }
    }

    /// Builds the public battery section.
    pub fn to_snapshot(&self) -> BatterySnapshot {
        let time_to_empty_secs = estimate_seconds(
            self.state.as_deref(),
            "discharging",
            self.energy_now_wh,
            self.power_watts,
        );
        let remaining = match (self.energy_full_wh, self.energy_now_wh) {
            (Some(full), Some(now)) if full > now => Some(full - now),
            _ => None,
        };
        let time_to_full_secs = estimate_seconds(
            self.state.as_deref(),
            "charging",
            remaining,
            self.power_watts,
        );

        BatterySnapshot {
            id: self.id.clone(),
            state: self.state.clone(),
            percentage: self.percentage,
            energy_now_wh: self.energy_now_wh.map(|value| value as f32),
            energy_full_wh: self.energy_full_wh.map(|value| value as f32),
            power_watts: self.power_watts.map(|value| value as f32),
            voltage_volts: self.voltage_volts,
            time_to_empty_secs,
            time_to_full_secs,
        }
    }
}

fn energy_wh(values: &BTreeMap<&str, f64>, key: &str) -> Option<f64> {
    values
        .get(key)
        .copied()
        .filter(|value| value.is_finite() && *value >= 0.0)
        .map(|value| value / MICRO)
}

fn charge_wh(values: &BTreeMap<&str, f64>, key: &str, voltage_uv: Option<f64>) -> Option<f64> {
    let charge_uah = values.get(key).copied()?;
    let voltage_uv = voltage_uv?;
    if !charge_uah.is_finite() || charge_uah < 0.0 || !voltage_uv.is_finite() {
        return None;
    }
    Some(charge_uah * voltage_uv / MICRO_VOLT_AMP_HOURS)
}

fn power_watts(values: &BTreeMap<&str, f64>, voltage_uv: Option<f64>) -> Option<f64> {
    if let Some(power) = values.get("POWER_SUPPLY_POWER_NOW").copied() {
        return Some(power / MICRO).filter(|value| value.is_finite() && *value >= 0.0);
    }
    let current_ua = values.get("POWER_SUPPLY_CURRENT_NOW").copied()?;
    let voltage_uv = voltage_uv?;
    let watts = current_ua * voltage_uv / MICRO_VOLT_AMP_HOURS;
    Some(watts).filter(|value| value.is_finite() && *value >= 0.0)
}

fn estimate_seconds(
    state: Option<&str>,
    expected_state: &str,
    energy_wh: Option<f64>,
    power_watts: Option<f64>,
) -> Option<u64> {
    if state != Some(expected_state) {
        return None;
    }
    let energy = energy_wh?;
    let power = power_watts?;
    if !energy.is_finite() || energy <= 0.0 || !power.is_finite() || power <= 0.0 {
        return None;
    }
    let seconds = energy / power * SECONDS_PER_HOUR;
    if !seconds.is_finite() || seconds < 0.0 {
        return None;
    }
    u64::try_from(seconds.round() as i64).ok()
}

fn normalize_state(value: &str) -> Option<String> {
    let normalized = match value {
        "Charging" => "charging",
        "Discharging" => "discharging",
        "Full" => "full",
        "Not charging" => "not_charging",
        "Unknown" => "unknown",
        _ => return None,
    };
    Some(normalized.to_owned())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use hostmetrics_test_support::fixtures;

    use super::*;

    #[test]
    fn parses_the_real_uevent_fixture() {
        let battery = BatteryUevent::parse(fixtures::BATTERY_UEVENT).unwrap();
        assert_eq!(battery.id, "BAT0");
        assert!(battery.is_battery());
        assert_eq!(battery.state.as_deref(), Some("discharging"));

        let snapshot = battery.to_snapshot();
        assert_eq!(snapshot.percentage, Some(73.0));
        assert!((snapshot.energy_now_wh.unwrap() - 45.0).abs() < 0.001);
        assert!((snapshot.energy_full_wh.unwrap() - 60.0).abs() < 0.001);
        assert!((snapshot.power_watts.unwrap() - 8.0).abs() < 0.001);
        assert!((snapshot.voltage_volts.unwrap() - 12.0).abs() < 0.001);
        assert_eq!(snapshot.time_to_empty_secs, Some(20_250));
        assert_eq!(snapshot.time_to_full_secs, None);
    }

    #[test]
    fn computes_energy_from_charge_and_voltage() {
        let contents = "POWER_SUPPLY_NAME=BAT1\n\
            POWER_SUPPLY_TYPE=Battery\n\
            POWER_SUPPLY_STATUS=Charging\n\
            POWER_SUPPLY_CHARGE_NOW=4500000\n\
            POWER_SUPPLY_CHARGE_FULL=6000000\n\
            POWER_SUPPLY_CURRENT_NOW=500000\n\
            POWER_SUPPLY_VOLTAGE_NOW=12000000\n";
        let battery = BatteryUevent::parse(contents).unwrap();
        let snapshot = battery.to_snapshot();
        assert!((snapshot.energy_now_wh.unwrap() - 54.0).abs() < 0.001);
        assert!((snapshot.energy_full_wh.unwrap() - 72.0).abs() < 0.001);
        assert!((snapshot.power_watts.unwrap() - 6.0).abs() < 0.001);
        assert_eq!(snapshot.time_to_full_secs, Some(10_800));
    }

    #[test]
    fn leaves_unknown_estimates_empty() {
        let contents = "POWER_SUPPLY_NAME=BAT0\nPOWER_SUPPLY_STATUS=Full\n";
        let battery = BatteryUevent::parse(contents).unwrap();
        let snapshot = battery.to_snapshot();
        assert_eq!(snapshot.state.as_deref(), Some("full"));
        assert_eq!(snapshot.percentage, None);
        assert_eq!(snapshot.energy_now_wh, None);
        assert_eq!(snapshot.time_to_empty_secs, None);
        assert_eq!(snapshot.time_to_full_secs, None);
    }

    #[test]
    fn handles_unknown_state_and_missing_name() {
        let contents = "POWER_SUPPLY_NAME=BAT0\nPOWER_SUPPLY_STATUS=Calibrating\n";
        let battery = BatteryUevent::parse(contents).unwrap();
        assert_eq!(battery.state, None);
        assert!(BatteryUevent::parse("POWER_SUPPLY_STATUS=Full\n").is_none());
    }

    #[test]
    fn rejects_non_battery_power_supplies() {
        let contents = "POWER_SUPPLY_NAME=AC\nPOWER_SUPPLY_TYPE=Mains\n";
        let supply = BatteryUevent::parse(contents).unwrap();
        assert!(!supply.is_battery());
    }
}
