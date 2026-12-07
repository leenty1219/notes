---
title: "LAError.Code.biometryNotPaired"
path: /documentation/localauthentication/laerror-swift.struct/code/biometrynotpaired
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/biometrynotpaired
kind: case
module: Local Authentication
platforms: "macOS 11.2+"
---

# LAError.Code.biometryNotPaired

*Case*

The device supports biometry only using a removable accessory, but no accessory is paired.

**Availability:** macOS 11.2+

```swift
case biometryNotPaired
```

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
