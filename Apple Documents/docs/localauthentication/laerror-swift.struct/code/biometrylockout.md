---
title: "biometryLockout"
path: /documentation/localauthentication/laerror-swift.struct/code/biometrylockout
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code/biometrylockout
kind: property
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# biometryLockout

*Type Property*

Biometry is locked because there were too many failed attempts.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```swift
static var biometryLockout: LAError.Code { get }
```

## Discussion

A passcode is now required to unlock biometry. Try the [`LAPolicy.deviceOwnerAuthentication`](../../lapolicy/deviceownerauthentication.md) policy instead to allow use of a passcode.

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
