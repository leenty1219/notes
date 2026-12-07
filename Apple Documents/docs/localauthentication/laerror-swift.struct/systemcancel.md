---
title: "systemCancel"
path: /documentation/localauthentication/laerror-swift.struct/systemcancel
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/systemcancel
kind: property
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# systemCancel

*Type Property*

The system canceled authentication.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
static var systemCancel: LAError.Code { get }
```

## Discussion

This might happen if another app comes to the foreground while your app displays the authentication dialog.

## See Also

### Error Codes

- [`appCancel`](appcancel.md) — The app canceled authentication.
- [`userCancel`](usercancel.md) — The user tapped the cancel button in the authentication dialog.
- [`biometryDisconnected`](biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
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
