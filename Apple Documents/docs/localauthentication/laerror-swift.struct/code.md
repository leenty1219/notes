---
title: "LAError.Code"
path: /documentation/localauthentication/laerror-swift.struct/code
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct/code
kind: enum
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAError.Code

*Enumeration*

Errors issued by the LocalAuthentication framework.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
enum Code
```

## Topics

### Cancellation

- [`LAError.Code.appCancel`](code/appcancel.md) — The app canceled authentication.
- [`LAError.Code.systemCancel`](code/systemcancel.md) — The system canceled authentication.
- [`LAError.Code.userCancel`](code/usercancel.md) — The user tapped the cancel button in the authentication dialog.

### Biometry failure

- [`LAError.Code.biometryDisconnected`](code/biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](code/biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](code/biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](code/biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`LAError.Code.biometryNotPaired`](code/biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`LAError.Code.touchIDLockout`](code/touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`LAError.Code.touchIDNotAvailable`](code/touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`LAError.Code.touchIDNotEnrolled`](code/touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*

### Other errors

- [`LAError.Code.authenticationFailed`](code/authenticationfailed.md) — The user failed to provide valid credentials.
- [`LAError.Code.invalidContext`](code/invalidcontext.md) — The context was previously invalidated.
- [`LAError.Code.invalidDimensions`](code/invaliddimensions.md)
- [`LAError.Code.notInteractive`](code/notinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`LAError.Code.passcodeNotSet`](code/passcodenotset.md) — A passcode isn’t set on the device.
- [`LAError.Code.userFallback`](code/userfallback.md) — The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.
- [`LAError.Code.watchNotAvailable`](code/watchnotavailable.md) — An attempt to authenticate with Apple Watch failed. *(deprecated)*

### Supporting Constants

- [`kLAErrorDomain`](../klaerrordomain.md) — The error domain used by LocalAuthentication.
- [`kLAErrorAppCancel`](../klaerrorappcancel.md) — The app canceled authentication.
- [`kLAErrorSystemCancel`](../klaerrorsystemcancel.md) — The system canceled authentication.
- [`kLAErrorUserCancel`](../klaerrorusercancel.md) — The user tapped the cancel button in the authentication dialog.
- [`kLAErrorBiometryDisconnected`](../klaerrorbiometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`kLAErrorBiometryLockout`](../klaerrorbiometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`kLAErrorBiometryNotAvailable`](../klaerrorbiometrynotavailable.md) — Biometry is not available on the device.
- [`kLAErrorBiometryNotEnrolled`](../klaerrorbiometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`kLAErrorBiometryNotPaired`](../klaerrorbiometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`kLAErrorTouchIDLockout`](../klaerrortouchidlockout.md) — Touch ID is locked because there were too many failed attempts.
- [`kLAErrorTouchIDNotAvailable`](../klaerrortouchidnotavailable.md) — Touch ID is not available on the device.
- [`kLAErrorTouchIDNotEnrolled`](../klaerrortouchidnotenrolled.md) — The user has no enrolled Touch ID fingers.
- [`kLAErrorAuthenticationFailed`](../klaerrorauthenticationfailed.md) — The user failed to provide valid credentials.
- [`kLAErrorInvalidContext`](../klaerrorinvalidcontext.md) — The context was previously invalidated.
- [`kLAErrorInvalidDimensions`](../klaerrorinvaliddimensions.md)
- [`kLAErrorNotInteractive`](../klaerrornotinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`kLAErrorPasscodeNotSet`](../klaerrorpasscodenotset.md) — A passcode isn’t set on the device.
- [`kLAErrorUserFallback`](../klaerroruserfallback.md) — The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.
- [`kLAErrorWatchNotAvailable`](../klaerrorwatchnotavailable.md) — An attempt to authenticate with Apple Watch failed.

### Enumeration Cases

- [`LAError.Code.companionNotAvailable`](code/companionnotavailable-swift.enum.case.md) — Authentication could not start because there was no paired companion device nearby.

### Initializers

- [`init(rawValue:)`](code/init(rawvalue_)~856649.md)

### Type Properties

- [`companionNotAvailable`](code/companionnotavailable-swift.type.property.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`LAError`](../laerror-swift.struct.md) — Errors issued by the LocalAuthentication framework.
- [`LAErrorDomain`](../laerrordomain.md) — The error domain that the framework uses when issuing errors.
