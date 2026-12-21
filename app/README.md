# Sharbh Unified Flutter Client (`app/`)

* **Author:** Sarvex (`sarvex.jatasra@gmail.com`)
* **Version:** `0.1.0-alpha.2`
* **Status:** Active
* **Standard:** ASD-STE100 Issue 9

## Overview

This package delivers the adaptive Sharbh client for iOS, iPadOS, Android Phone, Android Tablet, Web, and TV kiosk (`ADR-0001`).

- **Native mobile and tablet:** Binds all 8 frozen `srx_mobile.h` C-ABI symbols through `dart:ffi`.
- **Platform channels:** Uses `srx.sharbh.dev/keystore` (Secure Enclave or StrongBox) and `srx.sharbh.dev/push` (APNs or FCM).
- **Web and TV kiosk:** Connects to `srx-relay gateway` through authenticated REST, SSE, and WebSocket streams.
- **Theme parity:** Implements all 22 canonical schema v2 theme slugs with CVD-safe mode and legacy aliases.

## Build and Verify Commands

Install Flutter `>= 3.27.0` and run these commands from `app/`:

```text
flutter pub get
flutter analyze --fatal-infos
flutter test
flutter build web --release
```

Build native Rust libraries from the repository root:

```text
cargo xtask package --target mobile --dry-run
cargo xtask package --target tv --dry-run
cargo build --release --target aarch64-apple-ios -p srx-mobile
cargo build --release --target aarch64-apple-ios-sim -p srx-mobile
cargo ndk -P 26 -t arm64-v8a -t x86_64 -o app/android/app/src/main/jniLibs build --release -p srx-mobile
```

Android packaging enforces `minSdk = 26`, `arm64-v8a` and `x86_64` ABIs, and `useLegacyPackaging = false` for 16 KB ELF page-size alignment.
