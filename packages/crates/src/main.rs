use basement_flood_recovery::{estimate_recovery, FinishLevel, RecoveryInput};
use std::{env, process};

const HELP: &str = "basement-flood-recovery — Estimate basement flood water volume, pump-out hours, tear-out labor, and drying days.

Usage:
  basement-flood-recovery --area <sqft> --depth <in> [options]

Options:
  --area <sqft>     Basement area in sq ft (required, > 0)
  --depth <in>      Average water depth in inches (required, >= 0)
  --finish <level>  unfinished | partial | finished (default: partial)
  --pump-gpm <num>  Pump flow rate in GPM (default: 25)
  --sewage          Flag Category 3 sewage involvement
  --json            Output JSON
  -h, --help        Show this help message
";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "-h" || a == "--help") {
        println!("{HELP}");
        return;
    }
    let (mut area, mut depth, mut finish_s, mut gpm, mut sewage, mut as_json) = (None, None, "partial".to_string(), 25.0, false, false);
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--area" => { i += 1; area = args.get(i).and_then(|v| v.parse().ok()); }
            "--depth" => { i += 1; depth = args.get(i).and_then(|v| v.parse().ok()); }
            "--finish" => { i += 1; if let Some(v) = args.get(i) { finish_s = v.clone(); } }
            "--pump-gpm" => { i += 1; if let Some(v) = args.get(i).and_then(|x| x.parse().ok()) { gpm = v; } }
            "--sewage" => sewage = true,
            "--json" => as_json = true,
            other => { eprintln!("Unknown argument: {other}"); process::exit(2); }
        }
        i += 1;
    }
    let (Some(area_sq_ft), Some(depth_inches)) = (area, depth) else {
        eprintln!("Error: --area and --depth are required.");
        process::exit(2);
    };
    let finish = FinishLevel::from_str(&finish_s).unwrap_or_else(|e| { eprintln!("Error: {e}"); process::exit(2); });
    let r = estimate_recovery(&RecoveryInput { area_sq_ft, depth_inches, finish, pump_gpm: gpm, sewage_involved: sewage })
        .unwrap_or_else(|e| { eprintln!("Error: {e}"); process::exit(2); });
    if as_json {
        println!(r#"{{"area_sq_ft":{},"depth_inches":{},"water_gallons":{},"pump_out_hours":{},"tear_out_labor_hours":{},"debris_cubic_yards":{},"air_movers":{},"dehumidifier_ppd":{},"drying_days":{},"total_recovery_days":{}}}"#,
            r.area_sq_ft, r.depth_inches, r.water_gallons, r.pump_out_hours, r.tear_out_labor_hours, r.debris_cubic_yards, r.air_movers, r.dehumidifier_ppd, r.drying_days, r.total_recovery_days);
    } else {
        println!("{r}");
    }
}
