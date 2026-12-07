---
title: "biometryNotEnrolled"
path: /documentation/localauthentication/laerror-swift.struct/code/biometrynotenrolled
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/biometrynotenrolled
kind: property
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# biometryNotEnrolled

*Type Property*

The user has no enrolled biometric identities.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
static var biometryNotEnrolled: LAError.Code { get }
```

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`LAError.Code.biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
