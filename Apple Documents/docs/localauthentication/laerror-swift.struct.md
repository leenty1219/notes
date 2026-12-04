---
title: "LAError"
path: /documentation/localauthentication/laerror-swift.struct
url: https://developer.apple.com/documentation/localauthentication/laerror-swift.struct
kind: struct
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAError

*Structure*

Errors issued by the LocalAuthentication framework.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
struct LAError
```

## Topics

### Error Characteristics

- [`errorDomain`](laerror-swift.struct/errordomain.md)
- [`LAErrorDomain`](laerrordomain.md) — The error domain that the framework uses when issuing errors.

### Error Codes

- [`appCancel`](laerror-swift.struct/appcancel.md) — The app canceled authentication.
- [`systemCancel`](laerror-swift.struct/systemcancel.md) — The system canceled authentication.
- [`userCancel`](laerror-swift.struct/usercancel.md) — The user tapped the cancel button in the authentication dialog.
- [`biometryDisconnected`](laerror-swift.struct/biometrydisconnected.md) — The device supports biometry only using a removable accessory, but the paired accessory isn’t connected.
- [`biometryLockout`](laerror-swift.struct/biometrylockout.md) — Biometry is locked because there were too many failed attempts.
- [`biometryNotAvailable`](laerror-swift.struct/biometrynotavailable.md) — Biometry is not available on the device.
- [`biometryNotEnrolled`](laerror-swift.struct/biometrynotenrolled.md) — The user has no enrolled biometric identities.
- [`biometryNotPaired`](laerror-swift.struct/biometrynotpaired.md) — The device supports biometry only using a removable accessory, but no accessory is paired.
- [`touchIDLockout`](laerror-swift.struct/touchidlockout.md) — Touch ID is locked because there were too many failed attempts. *(deprecated)*
- [`touchIDNotAvailable`](laerror-swift.struct/touchidnotavailable.md) — Touch ID is not available on the device. *(deprecated)*
- [`touchIDNotEnrolled`](laerror-swift.struct/touchidnotenrolled.md) — The user has no enrolled Touch ID fingers. *(deprecated)*
- [`authenticationFailed`](laerror-swift.struct/authenticationfailed.md) — The user failed to provide valid credentials.
- [`invalidContext`](laerror-swift.struct/invalidcontext.md) — The context was previously invalidated.
- [`invalidDimensions`](laerror-swift.struct/invaliddimensions.md)
- [`notInteractive`](laerror-swift.struct/notinteractive.md) — Displaying the required authentication user interface is forbidden.
- [`passcodeNotSet`](laerror-swift.struct/passcodenotset.md) — A passcode isn’t set on the device.
- [`userFallback`](laerror-swift.struct/userfallback.md) — The user tapped the fallback button in the authentication dialog, but no fallback is available for the authentication policy.
- [`watchNotAvailable`](laerror-swift.struct/watchnotavailable.md) — An attempt to authenticate with Apple Watch failed. *(deprecated)*
- [`LAError.Code`](laerror-swift.struct/code.md) — Errors issued by the LocalAuthentication framework.

### Type Properties

- [`companionNotAvailable`](laerror-swift.struct/companionnotavailable.md)

## Relationships

### Conforms To

- [`CustomNSError`](../foundation/customnserror.md) — A specialized error that provides a domain, error code, and user-info dictionary.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Error`](../swift/error.md) — A type representing an error value that can be thrown.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Errors

- [`LAError.Code`](laerror-swift.struct/code.md) — Errors issued by the LocalAuthentication framework.
- [`LAErrorDomain`](laerrordomain.md) — The error domain that the framework uses when issuing errors.
