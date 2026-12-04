---
title: "LAErrorBiometryLockout"
path: /documentation/localauthentication/laerror-c.enum/laerrorbiometrylockout
url: https://developer.apple.com/documentation/localauthentication/laerror-c.enum/laerrorbiometrylockout
kind: case
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# LAErrorBiometryLockout

*Enumeration Case*

Biometry is locked because there were too many failed attempts.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```occ
LAErrorBiometryLockout
```

## Discussion

A passcode is now required to unlock biometry. Try the [`LAPolicy.deviceOwnerAuthentication`](../lapolicy/deviceownerauthentication.md) policy instead to allow use of a passcode.

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](../laerror-swift.struct/code/biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`LAErrorBiometryNotAvailable`](laerrorbiometrynotavailable.md) — Biometry is not available on the device.
- [`LAErrorBiometryNotEnrolled`](laerrorbiometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](../laerror-swift.struct/code/biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](../laerror-swift.struct/code/touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](../laerror-swift.struct/code/touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](../laerror-swift.struct/code/touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
