---
title: "LAErrorBiometryNotEnrolled"
path: /documentation/localauthentication/laerror-c.enum/laerrorbiometrynotenrolled
url: https://developer.apple.com/documentation/localauthentication/laerror-c.enum/laerrorbiometrynotenrolled
kind: case
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+"
---

# LAErrorBiometryNotEnrolled

*Enumeration Case*

The user has no enrolled biometric identities.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, visionOS 1.0+

```occ
LAErrorBiometryNotEnrolled
```

## See Also

### Biometry failure

- [`LAError.Code.biometryDisconnected`](../laerror-swift.struct/code/biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`LAErrorBiometryLockout`](laerrorbiometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`LAErrorBiometryNotAvailable`](laerrorbiometrynotavailable.md) — Biometry is not available on the device.
- [`LAError.Code.biometryNotPaired`](../laerror-swift.struct/code/biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](../laerror-swift.struct/code/touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](../laerror-swift.struct/code/touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](../laerror-swift.struct/code/touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
