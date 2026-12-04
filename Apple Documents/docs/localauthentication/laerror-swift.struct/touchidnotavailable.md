---
title: "touchIDNotAvailable"
path: /documentation/localauthentication/laerror-swift.struct/touchidnotavailable
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/touchidnotavailable
kind: property
module: Local Authentication
platforms: "iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)"
---

# touchIDNotAvailable

*Type Property*

Touch ID is not available on the device.

**Availability:** iOS 8.0+ (deprecated 11.0), iPadOS 8.0+ (deprecated 11.0), Mac Catalyst 13.1+ (deprecated 13.1), macOS 10.10+ (deprecated 10.13), visionOS 1.0+ (deprecated 1.0), watchOS 2.0+ (deprecated 4.0)

```swift
static var touchIDNotAvailable: LAError.Code { get }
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
- [`touchIDNotEnrolled`](touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
- [`authenticationFailed`](authenticationfailed.md) — The user failed to provide valid credentials.
- [`invalidContext`](invalidcontext.md) — The context was previously invalidated.
- [`invalidDimensions`](invaliddimensions.md)
- [`notInteractive`](notinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`passcodeNotSet`](passcodenotset.md) — A passcode isn’t set on the device.
