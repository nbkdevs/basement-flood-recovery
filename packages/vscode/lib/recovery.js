"use strict";
const FINISH = {
  unfinished: { label: "Unfinished concrete", labor: 0.015, debris: 0.002, days: 3, rebuild: 1 },
  partial: { label: "Partially finished", labor: 0.045, debris: 0.007, days: 4, rebuild: 4 },
  finished: { label: "Fully finished", labor: 0.085, debris: 0.013, days: 5, rebuild: 8 }
};
function estimateRecovery({ areaSqFt, depthInches, finish = "partial", pumpGpm = 25, sewage = false }) {
  if (!(areaSqFt > 0) || areaSqFt > 30000) throw new RangeError("areaSqFt must be 1..30000");
  if (!(depthInches >= 0) || depthInches > 96) throw new RangeError("depthInches must be 0..96");
  const f = FINISH[finish];
  if (!f) throw new RangeError("Unsupported finish level");
  const gal = Number((areaSqFt * (depthInches / 12) * 7.48052).toFixed(1));
  const mult = sewage ? 1.35 : 1.0;
  const dryingDays = f.days + (depthInches >= 6 ? 1 : 0) + (sewage ? 1 : 0);
  return {
    areaSqFt, depthInches, finishLabel: f.label, waterGallons: gal, waterWeightLbs: Math.round(gal * 8.3454),
    pumpOutHours: Number((0.4 + gal / (Math.max(1, pumpGpm) * 60)).toFixed(2)),
    tearOutLaborHours: Number(Math.max(1, areaSqFt * f.labor * mult).toFixed(1)),
    debrisCubicYards: Number(Math.max(0.3, areaSqFt * f.debris * mult).toFixed(1)),
    airMovers: Math.max(2, Math.ceil(areaSqFt / 55)),
    dehumidifierPpd: Math.max(55, Math.ceil(((areaSqFt * 7.5) / 45) / 5) * 5),
    dryingDays, totalRecoveryDays: dryingDays + f.rebuild
  };
}
function formatMarkdown(r) {
  return [
    `### Basement Flood Recovery Estimate (${r.areaSqFt} sq ft, ${r.depthInches} in — ${r.finishLabel})`,
    "",
    "| Metric | Estimate |",
    "|---|---|",
    `| Standing Water | ${r.waterGallons.toLocaleString()} gal (${r.waterWeightLbs.toLocaleString()} lb) |`,
    `| Pump-Out Time | ~${r.pumpOutHours} hrs |`,
    `| Tear-Out Labor | ~${r.tearOutLaborHours} hrs (~${r.debrisCubicYards} cu yd debris) |`,
    `| Drying Equipment | ${r.airMovers} air movers, ${r.dehumidifierPpd} PPD dehumidifier |`,
    `| Drying / Total Recovery | ${r.dryingDays} drying days / ~${r.totalRecoveryDays} total days |`,
    "",
    "*Informational estimate only; not a substitute for an on-site professional inspection.*"
  ].join("\n");
}
module.exports = { estimateRecovery, formatMarkdown };
