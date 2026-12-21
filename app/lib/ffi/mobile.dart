import 'dart:ffi' as ffi;
import 'dart:io' show Platform;
import 'dart:typed_data';

import 'package:ffi/ffi.dart';

import 'bridge.dart';

typedef _AbiVersionNative = ffi.Uint32 Function();
typedef _AbiVersionDart = int Function();

typedef _CreateNative = ffi.Uint64 Function();
typedef _CreateDart = int Function();

typedef _DestroyNative = ffi.Int32 Function(ffi.Uint64 handle);
typedef _DestroyDart = int Function(int handle);

typedef _SendFrameNative = ffi.Int32 Function(
  ffi.Uint64 handle,
  ffi.Pointer<ffi.Uint8> ptr,
  ffi.Size len,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);
typedef _SendFrameDart = int Function(
  int handle,
  ffi.Pointer<ffi.Uint8> ptr,
  int len,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);

typedef _PollEventNative = ffi.Int32 Function(
  ffi.Uint64 handle,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);
typedef _PollEventDart = int Function(
  int handle,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);

typedef _LifecycleNative = ffi.Int32 Function(ffi.Uint64 handle, ffi.Uint8 phase);
typedef _LifecycleDart = int Function(int handle, int phase);

typedef _LastErrorNative = ffi.Int32 Function(
  ffi.Uint64 handle,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);
typedef _LastErrorDart = int Function(
  int handle,
  ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr,
  ffi.Pointer<ffi.Size> outLen,
);

typedef _FreeBufNative = ffi.Void Function(ffi.Pointer<ffi.Uint8> ptr, ffi.Size len);
typedef _FreeBufDart = void Function(ffi.Pointer<ffi.Uint8> ptr, int len);

/// Native `dart:ffi` binding for the frozen 8-symbol `srx_mobile.h` C-ABI.
class SrxMobileBridge {
  SrxMobileBridge._(this._lib)
      : _abiVersion = _lib.lookupFunction<_AbiVersionNative, _AbiVersionDart>('srx_abi_version'),
        _create = _lib.lookupFunction<_CreateNative, _CreateDart>('srx_mobile_create'),
        _destroy = _lib.lookupFunction<_DestroyNative, _DestroyDart>('srx_mobile_destroy'),
        _sendFrame = _lib.lookupFunction<_SendFrameNative, _SendFrameDart>('srx_mobile_send_frame'),
        _pollEvent = _lib.lookupFunction<_PollEventNative, _PollEventDart>('srx_mobile_poll_event'),
        _lifecycle = _lib.lookupFunction<_LifecycleNative, _LifecycleDart>('srx_mobile_lifecycle'),
        _lastError = _lib.lookupFunction<_LastErrorNative, _LastErrorDart>('srx_mobile_last_error'),
        _freeBuf = _lib.lookupFunction<_FreeBufNative, _FreeBufDart>('srx_mobile_free_buf') {
    _handle = _create();
  }

  /// Opens the host `libsrx_mobile` library and creates one opaque session handle.
  factory SrxMobileBridge.open() {
    final ffi.DynamicLibrary lib;
    if (Platform.isIOS || Platform.isMacOS) {
      lib = ffi.DynamicLibrary.process();
    } else if (Platform.isAndroid || Platform.isLinux) {
      lib = ffi.DynamicLibrary.open('libsrx_mobile.so');
    } else {
      lib = ffi.DynamicLibrary.open('srx_mobile.dll');
    }
    return SrxMobileBridge._(lib);
  }

  final ffi.DynamicLibrary _lib;
  final _AbiVersionDart _abiVersion;
  final _CreateDart _create;
  final _DestroyDart _destroy;
  final _SendFrameDart _sendFrame;
  final _PollEventDart _pollEvent;
  final _LifecycleDart _lifecycle;
  final _LastErrorDart _lastError;
  final _FreeBufDart _freeBuf;

  int _handle = 0;

  /// Returns `true` when this bridge is backed by the native C-ABI library.
  bool get isNative => _handle != 0;

  /// Returns the frozen C-ABI version (`1`).
  int abiVersion() => _abiVersion();

  /// Sends one `postcard`-encoded `MobileRequest` and returns the response bytes.
  Uint8List sendFrame(Uint8List payload) {
    if (_handle == 0) {
      throw StateError('srx_mobile handle is closed');
    }
    final ffi.Pointer<ffi.Uint8> inPtr =
        payload.isEmpty ? ffi.nullptr : calloc<ffi.Uint8>(payload.length);
    final ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr = calloc<ffi.Pointer<ffi.Uint8>>();
    final ffi.Pointer<ffi.Size> outLen = calloc<ffi.Size>();
    try {
      if (payload.isNotEmpty) {
        inPtr.asTypedList(payload.length).setAll(0, payload);
      }
      final rc = _sendFrame(_handle, inPtr, payload.length, outPtr, outLen);
      if (rc != srxMobileOk) {
        throw StateError('srx_mobile_send_frame failed (rc=$rc): ${lastError()}');
      }
      final ptr = outPtr.value;
      final len = outLen.value;
      if (ptr == ffi.nullptr || len == 0) {
        return Uint8List(0);
      }
      try {
        return Uint8List.fromList(ptr.asTypedList(len));
      } finally {
        _freeBuf(ptr, len);
      }
    } finally {
      if (inPtr != ffi.nullptr) {
        calloc.free(inPtr);
      }
      calloc.free(outPtr);
      calloc.free(outLen);
    }
  }

  /// Polls one queued native event frame, or returns `null` when empty.
  Uint8List? pollEvent() {
    if (_handle == 0) {
      return null;
    }
    final ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr = calloc<ffi.Pointer<ffi.Uint8>>();
    final ffi.Pointer<ffi.Size> outLen = calloc<ffi.Size>();
    try {
      final rc = _pollEvent(_handle, outPtr, outLen);
      if (rc != srxMobileOk) {
        return null;
      }
      final ptr = outPtr.value;
      final len = outLen.value;
      if (ptr == ffi.nullptr || len == 0) {
        return null;
      }
      try {
        return Uint8List.fromList(ptr.asTypedList(len));
      } finally {
        _freeBuf(ptr, len);
      }
    } finally {
      calloc.free(outPtr);
      calloc.free(outLen);
    }
  }

  /// Forwards a host lifecycle transition to `srx-mobile`.
  int setLifecycle(LifecyclePhase phase) {
    if (_handle == 0) {
      return srxMobileErrInvalidHandle;
    }
    return _lifecycle(_handle, phase.code);
  }

  /// Returns the last native error UTF-8 message, or an empty string.
  String lastError() {
    if (_handle == 0) {
      return '';
    }
    final ffi.Pointer<ffi.Pointer<ffi.Uint8>> outPtr = calloc<ffi.Pointer<ffi.Uint8>>();
    final ffi.Pointer<ffi.Size> outLen = calloc<ffi.Size>();
    try {
      final rc = _lastError(_handle, outPtr, outLen);
      if (rc != srxMobileOk) {
        return '';
      }
      final ptr = outPtr.value;
      final len = outLen.value;
      if (ptr == ffi.nullptr || len == 0) {
        return '';
      }
      try {
        return String.fromCharCodes(ptr.asTypedList(len));
      } finally {
        _freeBuf(ptr, len);
      }
    } finally {
      calloc.free(outPtr);
      calloc.free(outLen);
    }
  }

  /// Destroys the native session handle and releases resources.
  void dispose() {
    if (_handle != 0) {
      _destroy(_handle);
      _handle = 0;
    }
  }
}
