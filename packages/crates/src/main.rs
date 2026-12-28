use basement_flood_recovery::{estimate_recovery, FinishLevel};
fn main() {
    let r = estimate_recovery(800.0, 4.0, FinishLevel::Finished).unwrap();
    println!("Gallons: {:.1} | Pump: {:.1}h | Tear-out: {:.1}h | Drying: {} days | Air movers: {}",
        r.water_gallons, r.pump_out_hours, r.tear_out_labor_hours, r.drying_days, r.air_movers);
}
