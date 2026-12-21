import 'dart:typed_data';

import 'bridge.dart';

/// Web-safe fallback bridge used when `dart:ffi` is unavailable.
class SrxMobileBridge {
  SrxMobileBridge._();

  factory SrxMobileBridge.open() => SrxMobileBridge._();

  bool get isNative => false;

  int abiVersion() => 1;

  Uint8List sendFrame(Uint8List payload) => Uint8List(0);

  Uint8List? pollEvent() => null;

  int setLifecycle(LifecyclePhase phase) => srxMobileOk;

  String lastError() => '';

  void dispose() {}
}
