import 'package:basement_flood_recovery/basement_flood_recovery.dart';
void main() {
  final r = estimateBasementRecovery(const RecoveryInput(areaSqFt: 700, depthInches: 4, finish: FinishLevel.finished));
  print('${r.waterGallons} gal | ${r.dryingDays} drying days');
}
