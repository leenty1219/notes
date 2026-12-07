---
title: "LAError.Code.touchIDNotAvailable"
path: /documentation/localauthentication/laerror-swift.struct/code/touchidnotavailable
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/touchidnotavailable
kind: case
module: Local Authentication
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# LAError.Code.touchIDNotAvailable

*Case*

Touch ID is not available on the device.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
case touchIDNotAvailable
```

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
