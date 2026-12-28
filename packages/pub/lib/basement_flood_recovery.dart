enum FinishLevel { unfinished, partial, finished }

Map<String, num> estimateBasementRecovery(double areaSqFt, double depthInches, FinishLevel finish) {
  if (areaSqFt <= 0 || depthInches < 0) throw ArgumentError('Invalid dimensions');
  final gallons = (areaSqFt * (depthInches / 12.0) * 7.48052);
  final factor = finish == FinishLevel.finished ? 0.08 : finish == FinishLevel.partial ? 0.04 : 0.015;
  final baseDays = finish == FinishLevel.finished ? 5 : finish == FinishLevel.partial ? 4 : 3;
  return {
    'waterGallons': double.parse(gallons.toStringAsFixed(1)),
    'pumpOutHours': double.parse(((gallons / 1500.0) + 0.5).toStringAsFixed(1)),
    'tearOutLaborHours': double.parse((areaSqFt * factor).toStringAsFixed(1)),
    'dryingDays': baseDays + (depthInches >= 6 ? 2 : depthInches >= 2 ? 1 : 0),
  };
}
