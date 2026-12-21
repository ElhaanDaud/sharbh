export 'stub.dart' if (dart.library.ffi) 'mobile.dart';

/// Status codes returned by the frozen 8-symbol `srx_mobile.h` C-ABI.
const int srxMobileOk = 0;
const int srxMobileErrInvalidHandle = -1;
const int srxMobileErrInvalidArg = -2;
const int srxMobileErrDecode = -3;
const int srxMobileErrInternal = -4;
const int srxMobileErrPanic = -5;

/// Host lifecycle phases forwarded to `srx_mobile_lifecycle`.
enum LifecyclePhase {
  foreground(0),
  backgroundGrace(1),
  suspendNow(2),
  networkChange(3);

  const LifecyclePhase(this.code);
  final int code;
}
