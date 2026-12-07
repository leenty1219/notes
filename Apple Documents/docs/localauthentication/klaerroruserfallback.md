---
title: "kLAErrorUserFallback"
path: /documentation/localauthentication/klaerroruserfallback
url: https://developer.apple.com/documentation/localauthentication/klaerroruserfallback
kind: var
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.10+, visionOS 1.0+, watchOS 9.0+"
---

# kLAErrorUserFallback

*Global Variable*

The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 10.10+, visionOS 1.0+, watchOS 9.0+

```swift
var kLAErrorUserFallback: Int32 { get }
```

## See Also

### Supporting Constants

- [`kLAErrorDomain`](klaerrordomain.md) — The error domain used by LocalAuthentication.
- [`kLAErrorAppCancel`](klaerrorappcancel.md) — The app canceled authentication.
- [`kLAErrorSystemCancel`](klaerrorsystemcancel.md) — The system canceled authentication.
- [`kLAErrorUserCancel`](klaerrorusercancel.md) — The user tapped the cancel button in the authentication dialog.
- [`kLAErrorBiometryDisconnected`](klaerrorbiometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`kLAErrorBiometryLockout`](klaerrorbiometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`kLAErrorBiometryNotAvailable`](klaerrorbiometrynotavailable.md) — Biometry is not available on the device.
- [`kLAErrorBiometryNotEnrolled`](klaerrorbiometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`kLAErrorBiometryNotPaired`](klaerrorbiometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`kLAErrorTouchIDLockout`](klaerrortouchidlockout.md) — Touch ID is locked because there were too many failed attempts.
- [`kLAErrorTouchIDNotAvailable`](klaerrortouchidnotavailable.md) — Touch ID is not available on the device.
- [`kLAErrorTouchIDNotEnrolled`](klaerrortouchidnotenrolled.md) — The user has no enrolled Touch ID fingers.
- [`kLAErrorAuthenticationFailed`](klaerrorauthenticationfailed.md) — The user failed to provide valid credentials.
- [`kLAErrorInvalidContext`](klaerrorinvalidcontext.md) — The context was previously invalidated.
- [`kLAErrorInvalidDimensions`](klaerrorinvaliddimensions.md)
