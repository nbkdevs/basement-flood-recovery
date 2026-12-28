#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FinishLevel { Unfinished, Partial, Finished }

#[derive(Debug, Clone)]
pub struct RecoveryEstimate {
    pub water_gallons: f64,
    pub pump_out_hours: f64,
    pub tear_out_labor_hours: f64,
    pub drying_days: u8,
    pub air_movers: u32,
}

pub fn estimate_recovery(area_sq_ft: f64, depth_inches: f64, finish: FinishLevel) -> Result<RecoveryEstimate, &'static str> {
    if area_sq_ft <= 0.0 || depth_inches < 0.0 {
        return Err("area_sq_ft must be positive and depth_inches non-negative");
    }
    let gallons = (area_sq_ft * (depth_inches / 12.0) * 7.48052 * 10.0).round() / 10.0;
    let pump_hours = ((gallons / 1500.0) + 0.5).max(0.5);
    let (tear_factor, base_days) = match finish {
        FinishLevel::Unfinished => (0.015, 3u8),
        FinishLevel::Partial => (0.04, 4u8),
        FinishLevel::Finished => (0.08, 5u8),
    };
    let tear_hours = ((area_sq_ft * tear_factor) * 10.0).round() / 10.0;
    let depth_extra = if depth_inches >= 6.0 { 2 } else if depth_inches >= 2.0 { 1 } else { 0 };
    Ok(RecoveryEstimate {
        water_gallons: gallons,
        pump_out_hours: (pump_hours * 10.0).round() / 10.0,
        tear_out_labor_hours: tear_hours,
        drying_days: base_days + depth_extra,
        air_movers: ((area_sq_ft / 65.0).ceil() as u32).max(2),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finished_basement_recovery() {
        let r = estimate_recovery(800.0, 4.0, FinishLevel::Finished).unwrap();
        assert!(r.water_gallons > 1900.0);
        assert_eq!(r.drying_days, 6);
        assert!(r.tear_out_labor_hours >= 60.0);
    }
    #[test]
    fn unfinished_basement_faster() {
        let u = estimate_recovery(600.0, 1.5, FinishLevel::Unfinished).unwrap();
        let f = estimate_recovery(600.0, 1.5, FinishLevel::Finished).unwrap();
        assert!(u.drying_days < f.drying_days);
        assert!(u.tear_out_labor_hours < f.tear_out_labor_hours);
    }
}
