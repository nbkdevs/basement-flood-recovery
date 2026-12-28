/// Basement Flood Recovery Estimator for Dart.
library basement_flood_recovery;

enum FinishLevel {
  unfinished('Unfinished concrete basement', 0.015, 0.002, 3, 1),
  partial('Partially finished basement', 0.045, 0.007, 4, 4),
  finished('Fully finished basement', 0.085, 0.013, 5, 8);

  const FinishLevel(this.label, this.laborFactor, this.debrisFactor, this.baseDays, this.rebuildDays);
  final String label;
  final double laborFactor;
  final double debrisFactor;
  final int baseDays;
  final int rebuildDays;

  static FinishLevel parse(String raw) {
    for (final v in values) {
      if (v.name == raw.toLowerCase()) return v;
    }
    throw ArgumentError('Unsupported finish level "$raw". Use unfinished, partial, or finished.');
  }
}

class RecoveryInput {
  const RecoveryInput({
    required this.areaSqFt,
    required this.depthInches,
    this.finish = FinishLevel.partial,
    this.pumpGpm = 25.0,
    this.sewageInvolved = false,
  });

  final double areaSqFt;
  final double depthInches;
  final FinishLevel finish;
  final double pumpGpm;
  final bool sewageInvolved;
}

class RecoveryEstimate {
  const RecoveryEstimate({
    required this.areaSqFt,
    required this.depthInches,
    required this.finish,
    required this.waterGallons,
    required this.waterWeightLbs,
    required this.pumpOutHours,
    required this.tearOutLaborHours,
    required this.debrisCubicYards,
    required this.airMovers,
    required this.dehumidifierPpd,
    required this.dryingDays,
    required this.totalRecoveryDays,
    required this.notes,
    required this.disclaimer,
  });

  final double areaSqFt;
  final double depthInches;
  final FinishLevel finish;
  final double waterGallons;
  final double waterWeightLbs;
  final double pumpOutHours;
  final double tearOutLaborHours;
  final double debrisCubicYards;
  final int airMovers;
  final int dehumidifierPpd;
  final int dryingDays;
  final int totalRecoveryDays;
  final List<String> notes;
  final String disclaimer;

  Map<String, Object> toJson() => {
        'areaSqFt': areaSqFt,
        'depthInches': depthInches,
        'finish': finish.name,
        'waterGallons': waterGallons,
        'waterWeightLbs': waterWeightLbs,
        'pumpOutHours': pumpOutHours,
        'tearOutLaborHours': tearOutLaborHours,
        'debrisCubicYards': debrisCubicYards,
        'airMovers': airMovers,
        'dehumidifierPpd': dehumidifierPpd,
        'dryingDays': dryingDays,
        'totalRecoveryDays': totalRecoveryDays,
        'notes': notes,
        'disclaimer': disclaimer,
      };
}

const String kDisclaimer =
    'Informational estimate only based on volume conversions and IICRC S500-style drying baselines. '
    'Not a substitute for an on-site professional inspection.';

double _r1(double v) => (v * 10).roundToDouble() / 10.0;
double _r2(double v) => (v * 100).roundToDouble() / 100.0;

RecoveryEstimate estimateBasementRecovery(RecoveryInput input) {
  if (!input.areaSqFt.isFinite || input.areaSqFt <= 0 || input.areaSqFt > 30000) {
    throw RangeError('areaSqFt must be between 0 (exclusive) and 30,000.');
  }
  if (!input.depthInches.isFinite || input.depthInches < 0 || input.depthInches > 96) {
    throw RangeError('depthInches must be between 0 and 96.');
  }
  if (!input.pumpGpm.isFinite || input.pumpGpm <= 0) {
    throw RangeError('pumpGpm must be positive.');
  }

  final gal = _r1(input.areaSqFt * (input.depthInches / 12.0) * 7.48052);
  final weight = (gal * 8.3454).roundToDouble();
  final pumpHrs = _r2(0.4 + gal / (input.pumpGpm * 60.0));
  final sewMult = input.sewageInvolved ? 1.35 : 1.0;
  final labor = _r1((input.areaSqFt * input.finish.laborFactor * sewMult).clamp(1.0, 9999.0));
  final debris = _r1((input.areaSqFt * input.finish.debrisFactor * sewMult).clamp(0.3, 999.0));
  final movers = (input.areaSqFt / 55.0).ceil().clamp(2, 500);
  final dehu = (((input.areaSqFt * 7.5) / 45.0) / 5.0).ceil() * 5;
  final dryingDays = input.finish.baseDays + (input.depthInches >= 6 ? 1 : 0) + (input.sewageInvolved ? 1 : 0);

  return RecoveryEstimate(
    areaSqFt: input.areaSqFt,
    depthInches: input.depthInches,
    finish: input.finish,
    waterGallons: gal,
    waterWeightLbs: weight,
    pumpOutHours: pumpHrs,
    tearOutLaborHours: labor,
    debrisCubicYards: debris,
    airMovers: movers,
    dehumidifierPpd: dehu < 55 ? 55 : dehu,
    dryingDays: dryingDays,
    totalRecoveryDays: dryingDays + input.finish.rebuildDays,
    notes: [
      'Shut off basement electrical breakers from a dry panel before entering standing water.',
      if (input.sewageInvolved) 'Category 3 sewage water: use full PPE and discard saturated porous materials.',
      if (input.finish == FinishLevel.finished) 'Flood-cut wet drywall 12-24 inches above the water line to dry cavities.',
    ],
    disclaimer: kDisclaimer,
  );
}
