import 'dart:convert';
import 'dart:io';
import 'package:basement_flood_recovery/basement_flood_recovery.dart';

const _help = '''
basement_flood_recovery — Estimate basement flood pump-out hours, tear-out labor, and drying days.

Usage:
  dart run basement_flood_recovery --area <sqft> --depth <in> [options]

Options:
  --area <sqft>     Basement area in sq ft (required, > 0)
  --depth <in>      Average water depth in inches (required, >= 0)
  --finish <level>  unfinished | partial | finished (default: partial)
  --pump-gpm <num>  Pump flow rate in GPM (default: 25)
  --sewage          Flag sewage involvement
  --json            Output JSON
  -h, --help        Show this help message
''';

void main(List<String> args) {
  if (args.isEmpty || args.contains('-h') || args.contains('--help')) { stdout.write(_help); return; }
  double? area, depth;
  var finish = 'partial';
  var gpm = 25.0;
  var sewage = false;
  var asJson = false;
  for (var i = 0; i < args.length; i++) {
    switch (args[i]) {
      case '--area': area = i + 1 < args.length ? double.tryParse(args[++i]) : null;
      case '--depth': depth = i + 1 < args.length ? double.tryParse(args[++i]) : null;
      case '--finish': finish = i + 1 < args.length ? args[++i] : '';
      case '--pump-gpm': gpm = i + 1 < args.length ? (double.tryParse(args[++i]) ?? 0) : 0;
      case '--sewage': sewage = true;
      case '--json': asJson = true;
      default: stderr.writeln('Unknown option: ${args[i]}'); exitCode = 2; return;
    }
  }
  if (area == null || depth == null) { stderr.writeln('Error: --area and --depth are required.'); exitCode = 2; return; }
  try {
    final r = estimateBasementRecovery(RecoveryInput(areaSqFt: area, depthInches: depth, finish: FinishLevel.parse(finish), pumpGpm: gpm, sewageInvolved: sewage));
    if (asJson) {
      stdout.writeln(const JsonEncoder.withIndent('  ').convert(r.toJson()));
    } else {
      stdout.writeln('Basement Flood Recovery (${r.areaSqFt.toStringAsFixed(0)} sq ft, ${r.depthInches} in, ${r.finish.label})');
      stdout.writeln('  Water Volume   : ${r.waterGallons} gal (${r.waterWeightLbs.toStringAsFixed(0)} lb)');
      stdout.writeln('  Pump / TearOut : ${r.pumpOutHours} hrs pump-out | ${r.tearOutLaborHours} hrs tear-out (${r.debrisCubicYards} cu yd)');
      stdout.writeln('  Drying Gear    : ${r.airMovers} air movers, ${r.dehumidifierPpd} PPD dehu');
      stdout.writeln('  Timeline       : ${r.dryingDays} drying days (~${r.totalRecoveryDays} total days)');
    }
  } catch (e) { stderr.writeln('Error: $e'); exitCode = 2; }
}
