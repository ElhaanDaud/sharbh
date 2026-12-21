# Sharbh Flutter Client (`app/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Draft
* **Standard:** ASD-STE100 Issue 9 (Simplified Technical English)

## Purpose

This package delivers the unified Sharbh client for iOS, iPadOS, Android, Tablet, Web, and TV kiosk surfaces.
It follows `ADR-0001` and uses `BSD-3-Clause` Flutter packages only.

## Architecture

- **Native C-ABI bridge (`lib/ffi/`):** On iOS and Android, `mobile.dart` binds the frozen 8-symbol `srx_mobile.h` interface via `dart:ffi`. On Web, `stub.dart` supplies a safe fallback with zero `dart:ffi` imports.
- **Gateway client (`lib/net/`):** `gateway.dart` connects to `srx-relay gateway` over REST, Server-Sent Events (`SSE`), and RFC 6455 WebSockets.
- **Theme tokens (`lib/theme/tokens.dart`):** Compiles all seven Sharbh themes (`dark`, `light`, `hc-dark`, `hc-light`, `parchment`, `twilight`, `oled`) and `cvdSafe` overrides from `brand/tokens.toml`.
- **Adaptive shell (`lib/main.dart`, `lib/screens/`):** Adapts across Phone (`<600 dp`), Tablet (`600-1199 dp`), Wide Web/Desktop (`>=1200 dp`), and read-only TV kiosk (`SRX_TV_KIOSK=true`).

## Run Commands

1. Build the Rust static or shared library for mobile platforms:

```sh
cargo build --release -p srx-mobile
```

2. Start the local daemon and authenticated gateway:

```sh
srx daemon start --state-dir .srx/daemon
srx-relay gateway --state-dir .srx/daemon --listen 127.0.0.1:7840 --token dev-token
```

3. Install dependencies, verify lints, and run unit tests:

```sh
cd app
flutter pub get
flutter analyze
flutter test
```

4. Launch target surfaces:

```sh
flutter run -d ios --dart-define=SRX_GATEWAY_URL=http://127.0.0.1:7840 --dart-define=SRX_TOKEN=dev-token
flutter run -d android --dart-define=SRX_GATEWAY_URL=http://10.0.2.2:7840 --dart-define=SRX_TOKEN=dev-token
flutter build web --wasm --dart-define=SRX_GATEWAY_URL=http://127.0.0.1:7840
flutter run -d chrome --dart-define=SRX_GATEWAY_URL=http://127.0.0.1:7840 --dart-define=SRX_TV_KIOSK=true
```

## Security Rules

- TV kiosk mode (`SRX_TV_KIOSK=true`) blocks all mutating gateway requests.
- Never embed long-lived secrets inside source files or Web bundles.
- Use short-lived pairing tickets created by `srx pair create` for mobile and tablet access.
