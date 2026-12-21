import 'package:flutter/services.dart';

/// Platform channel for Apple Secure Enclave and Android StrongBox keystore ops.
///
/// Falls back to an in-memory map on Web and headless test environments where
/// native plugins are absent.
class SrxKeystoreChannel {
  SrxKeystoreChannel({MethodChannel? channel})
      : _channel = channel ?? const MethodChannel(channelName);

  static const String channelName = 'srx.sharbh.dev/keystore';

  final MethodChannel _channel;
  final Map<String, String> _memoryFallback = {};

  /// Stores a gateway token under [key] in hardware-backed storage when available.
  Future<void> storeToken(String key, String value) async {
    try {
      await _channel.invokeMethod<void>('storeToken', {
        'key': key,
        'value': value,
      });
    } on MissingPluginException {
      _memoryFallback[key] = value;
    }
  }

  /// Reads a gateway token under [key], or returns null when absent.
  Future<String?> readToken(String key) async {
    try {
      return await _channel.invokeMethod<String>('readToken', {'key': key});
    } on MissingPluginException {
      return _memoryFallback[key];
    }
  }

  /// Deletes the stored gateway token under [key].
  Future<void> deleteToken(String key) async {
    try {
      await _channel.invokeMethod<void>('deleteToken', {'key': key});
    } on MissingPluginException {
      _memoryFallback.remove(key);
    }
  }

  /// Signs a pairing challenge using the device hardware key when supported.
  Future<Uint8List?> signChallenge(Uint8List challenge) async {
    try {
      return await _channel.invokeMethod<Uint8List>('signChallenge', {
        'challenge': challenge,
      });
    } on MissingPluginException {
      return null;
    }
  }

  /// Returns an attestation blob from Secure Enclave or StrongBox when supported.
  Future<Uint8List?> attestDevice(Uint8List nonce) async {
    try {
      return await _channel.invokeMethod<Uint8List>('attestDevice', {
        'nonce': nonce,
      });
    } on MissingPluginException {
      return null;
    }
  }
}

/// Platform channel for APNs and FCM encrypted push notification wake-ups.
class SrxPushChannel {
  SrxPushChannel({MethodChannel? channel})
      : _channel = channel ?? const MethodChannel(channelName);

  static const String channelName = 'srx.sharbh.dev/push';

  final MethodChannel _channel;

  /// Requests and returns the native APNs or FCM device push token.
  Future<String?> registerPushToken() async {
    try {
      return await _channel.invokeMethod<String>('registerPushToken');
    } on MissingPluginException {
      return null;
    }
  }

  /// Decrypts an encrypted push payload box using native platform keys.
  Future<String?> decryptPushPayload(Uint8List sealedPayload) async {
    try {
      return await _channel.invokeMethod<String>('decryptPushPayload', {
        'payload': sealedPayload,
      });
    } on MissingPluginException {
      return null;
    }
  }
}
