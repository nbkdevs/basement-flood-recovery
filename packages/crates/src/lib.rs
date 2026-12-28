//! Basement Flood Recovery Estimator
//!
//! Estimates standing water volume, pump-out hours, tear-out labor hours, debris volume,
//! structural drying equipment, and recovery days from basement area, water depth, and finish level.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishLevel { Unfinished, Partial, Finished }

impl FinishLevel {
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_ascii_lowercase().as_str() {
            "unfinished" => Ok(Self::Unfinished),
            "partial" => Ok(Self::Partial),
            "finished" => Ok(Self::Finished),
            _ => Err(format!("Unsupported finish level '{s}'. Use unfinished, partial, or finished.")),
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Unfinished => "Unfinished concrete basement",
            Self::Partial => "Partially finished basement",
            Self::Finished => "Fully finished basement",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecoveryInput {
    pub area_sq_ft: f64,
    pub depth_inches: f64,
    pub finish: FinishLevel,
    pub pump_gpm: f64,
    pub sewage_involved: bool,
}

impl Default for RecoveryInput {
    fn default() -> Self {
        Self { area_sq_ft: 600.0, depth_inches: 3.0, finish: FinishLevel::Partial, pump_gpm: 25.0, sewage_involved: false }
    }
}

#[derive(Debug, Clone)]
pub struct RecoveryEstimate {
    pub area_sq_ft: f64,
    pub depth_inches: f64,
    pub finish: FinishLevel,
    pub water_gallons: f64,
    pub water_weight_lbs: f64,
    pub pump_out_hours: f64,
    pub tear_out_labor_hours: f64,
    pub debris_cubic_yards: f64,
    pub air_movers: u32,
    pub dehumidifier_ppd: u32,
    pub drying_days: u8,
    pub total_recovery_days: u8,
    pub notes: Vec<&'static str>,
    pub disclaimer: &'static str,
}

impl fmt::Display for RecoveryEstimate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Basement Flood Recovery Estimate ({:.0} sq ft, {:.1} in, {})", self.area_sq_ft, self.depth_inches, self.finish.label())?;
        writeln!(f, "  Standing Water : {:.1} gal ({:.0} lb)", self.water_gallons, self.water_weight_lbs)?;
        writeln!(f, "  Pump-Out Time  : {:.2} hrs | Tear-Out Labor: {:.1} hrs", self.pump_out_hours, self.tear_out_labor_hours)?;
        writeln!(f, "  Debris Volume  : {:.1} cu yd", self.debris_cubic_yards)?;
        writeln!(f, "  Drying Gear    : {} air movers, {} PPD dehumidifier", self.air_movers, self.dehumidifier_ppd)?;
        writeln!(f, "  Timeline       : {} drying days (~{} total recovery days)", self.drying_days, self.total_recovery_days)?;
        write!(f, "  Note: {}", self.disclaimer)
    }
}

pub const DISCLAIMER: &str = "Informational estimate only based on volume conversions and IICRC S500-style drying baselines. Not a substitute for an on-site professional inspection.";

pub fn estimate_recovery(input: &RecoveryInput) -> Result<RecoveryEstimate, String> {
    if !input.area_sq_ft.is_finite() || input.area_sq_ft <= 0.0 || input.area_sq_ft > 30_000.0 {
        return Err("area_sq_ft must be between 0 (exclusive) and 30,000.".to_string());
    }
    if !input.depth_inches.is_finite() || input.depth_inches < 0.0 || input.depth_inches > 96.0 {
        return Err("depth_inches must be between 0 and 96.".to_string());
    }
    if !input.pump_gpm.is_finite() || input.pump_gpm <= 0.0 {
        return Err("pump_gpm must be positive.".to_string());
    }

    let gallons = ((input.area_sq_ft * (input.depth_inches / 12.0) * 7.48052) * 10.0).round() / 10.0;
    let weight = (gallons * 8.3454).round();
    let pump_out_hours = ((0.4 + gallons / (input.pump_gpm * 60.0)) * 100.0).round() / 100.0;

    let (labor_factor, debris_factor, base_days, rebuild_days) = match input.finish {
        FinishLevel::Unfinished => (0.015, 0.002, 3u8, 1u8),
        FinishLevel::Partial => (0.045, 0.007, 4u8, 4u8),
        FinishLevel::Finished => (0.085, 0.013, 5u8, 8u8),
    };
    let sewage_mult = if input.sewage_involved { 1.35 } else { 1.0 };
    let tear_out_labor_hours = ((input.area_sq_ft * labor_factor * sewage_mult).max(1.0) * 10.0).round() / 10.0;
    let debris_cubic_yards = ((input.area_sq_ft * debris_factor * sewage_mult).max(0.3) * 10.0).round() / 10.0;

    let air_movers = ((input.area_sq_ft / 55.0).ceil() as u32).max(2);
    let dehumidifier_ppd = ((((input.area_sq_ft * 7.5) / 45.0) / 5.0).ceil() as u32 * 5).max(55);
    let drying_days = base_days + if input.depth_inches >= 6.0 { 1 } else { 0 } + if input.sewage_involved { 1 } else { 0 };
    let total_recovery_days = drying_days + rebuild_days;

    let mut notes = vec!["Disconnect basement electrical circuits from a dry panel before entering standing water."];
    if input.sewage_involved {
        notes.push("Sewage / Category 3 water: wear full PPE, isolate HVAC returns, and discard saturated porous materials.");
    }
    if input.finish == FinishLevel::Finished {
        notes.push("Finished drywall typically requires flood-cutting 12-24 inches above the water line to dry wall cavities.");
    }

    Ok(RecoveryEstimate {
        area_sq_ft: input.area_sq_ft,
        depth_inches: input.depth_inches,
        finish: input.finish,
        water_gallons: gallons,
        water_weight_lbs: weight,
        pump_out_hours,
        tear_out_labor_hours,
        debris_cubic_yards,
        air_movers,
        dehumidifier_ppd,
        drying_days,
        total_recovery_days,
        notes,
        disclaimer: DISCLAIMER,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finished_sewage_flood_scales_correctly() {
        let r = estimate_recovery(&RecoveryInput { area_sq_ft: 800.0, depth_inches: 6.0, finish: FinishLevel::Finished, pump_gpm: 30.0, sewage_involved: true }).unwrap();
        assert!(r.water_gallons > 2900.0);
        assert_eq!(r.drying_days, 7);
        assert!(r.air_movers >= 15);
    }
    #[test]
    fn rejects_invalid_inputs() {
        assert!(estimate_recovery(&RecoveryInput { area_sq_ft: 0.0, ..Default::default() }).is_err());
        assert!(estimate_recovery(&RecoveryInput { depth_inches: -2.0, ..Default::default() }).is_err());
        assert!(FinishLevel::from_str("attic").is_err());
    }
}
