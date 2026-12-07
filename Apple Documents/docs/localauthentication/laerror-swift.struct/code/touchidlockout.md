---
title: "LAError.Code.touchIDLockout"
path: /documentation/localauthentication/laerror-swift.struct/code/touchidlockout
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/touchidlockout
kind: case
module: Local Authentication
platforms: "iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)"
---

# LAError.Code.touchIDLockout

*Case*

Touch ID is locked because there were too many failed attempts.

**Availability:** iOS 9.0+ (deprecated 11.0), iPadOS 9.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.11+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 3.0+ (deprecated 4.0)

```swift
case touchIDLockout
```

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
