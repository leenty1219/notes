---
title: "userFallback"
path: /documentation/localauthentication/laerror-swift.struct/userfallback
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/userfallback
kind: property
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# userFallback

*Type Property*

The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
static var userFallback: LAError.Code { get }
```

## See Also

### Error Codes

- [`appCancel`](appcancel.md) — The app canceled authentication.
- [`systemCancel`](systemcancel.md) — The system canceled authentication.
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
