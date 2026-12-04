---
title: "LAError.Code.biometryDisconnected"
path: /documentation/localauthentication/laerror-swift.struct/code/biometrydisconnected
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/biometrydisconnected
kind: case
module: Local Authentication
platforms: "macOS 11.2+"
---

# LAError.Code.biometryDisconnected

*Case*

The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.

**Availability:** macOS 11.2+

```swift
case biometryDisconnected
```

## See Also

### Biometry failure

- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
