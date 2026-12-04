---
title: "biometryDisconnected"
path: /documentation/localauthentication/laerror-swift.struct/biometrydisconnected
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/biometrydisconnected
kind: property
module: Local Authentication
platforms: "macOS 11.2+"
---

# biometryDisconnected

*Type Property*

The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.

**Availability:** macOS 11.2+

```swift
static var biometryDisconnected: LAError.Code { get }
```

## See Also

### Error Codes

- [`appCancel`](appcancel.md) — The app canceled authentication.
- [`systemCancel`](systemcancel.md) — The system canceled authentication.
- [`userCancel`](usercancel.md) — The user tapped the cancel button in the authentication dialog.
- [`biometryLockout`](biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`biometryNotPaired`](biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`touchIDLockout`](touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`touchIDNotAvailable`](touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
- [`authenticationFailed`](authenticationfailed.md) — The user failed to provide valid credentials.
- [`invalidContext`](invalidcontext.md) — The context was previously invalidated.
- [`invalidDimensions`](invaliddimensions.md)
- [`notInteractive`](notinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`passcodeNotSet`](passcodenotset.md) — A passcode isn’t set on the device.
