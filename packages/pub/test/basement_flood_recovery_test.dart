import 'package:basement_flood_recovery/basement_flood_recovery.dart';
import 'package:test/test.dart';

void main() {
  test('estimates finished sewage flood', () {
    final r = estimateBasementRecovery(const RecoveryInput(areaSqFt: 800, depthInches: 6, finish: FinishLevel.finished, pumpGpm: 30, sewageInvolved: true));
    expect(r.waterGallons, greaterThan(2900));
    expect(r.dryingDays, 7);
    expect(r.airMovers, greaterThanOrEqualTo(15));
  });
  test('validates bad inputs', () {
    expect(() => estimateBasementRecovery(const RecoveryInput(areaSqFt: 0, depthInches: 2)), throwsRangeError);
    expect(() => FinishLevel.parse('roof'), throwsArgumentError);
  });
}
