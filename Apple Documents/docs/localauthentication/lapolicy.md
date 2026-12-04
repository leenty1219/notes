---
title: "LAPolicy"
path: /documentation/localauthentication/lapolicy
url: https://developer.apple.com/documentation/localauthentication/lapolicy
kind: enum
module: Local Authentication
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+"
---

# LAPolicy

*Enumeration*

The set of available local authentication policies.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.1+, macOS 10.10+, visionOS 1.0+, watchOS 3.0+

```swift
enum LAPolicy
```

## Topics

### Policies

- [`LAPolicy.deviceOwnerAuthenticationWithBiometrics`](lapolicy/deviceownerauthenticationwithbiometrics.md) — User authentication with biometry.
- [`deviceOwnerAuthenticationWithWatch`](lapolicy/deviceownerauthenticationwithwatch.md) — User authentication with Apple Watch. *(deprecated)*
- [`deviceOwnerAuthenticationWithBiometricsOrWatch`](lapolicy/deviceownerauthenticationwithbiometricsorwatch.md) — User authentication with either biometry or Apple Watch. *(deprecated)*
- [`LAPolicy.deviceOwnerAuthentication`](lapolicy/deviceownerauthentication.md) — User authentication with biometry, Apple Watch, or the device passcode.
- [`LAPolicy.deviceOwnerAuthenticationWithWristDetection`](lapolicy/deviceownerauthenticationwithwristdetection.md) — User authentication with wrist detection on watchOS.

### Policy Constants

- [`kLAPolicyDeviceOwnerAuthenticationWithBiometrics`](klapolicydeviceownerauthenticationwithbiometrics.md) — User authentication with biometry.
- [`kLAPolicyDeviceOwnerAuthenticationWithWatch`](klapolicydeviceownerauthenticationwithwatch.md) — User authentication with Apple Watch.
- [`kLAPolicyDeviceOwnerAuthenticationWithBiometricsOrWatch`](klapolicydeviceownerauthenticationwithbiometricsorwatch.md) — User authentication with either biometry or Apple Watch.
- [`kLAPolicyDeviceOwnerAuthentication`](klapolicydeviceownerauthentication.md) — User authentication with either biometry or the device passcode.
- [`kLAPolicyDeviceOwnerAuthenticationWithWristDetection`](klapolicydeviceownerauthenticationwithwristdetection.md) — User authentication with wrist detection on watchOS.

### Enumeration Cases

- [`LAPolicy.deviceOwnerAuthenticationWithBiometricsOrCompanion`](lapolicy/deviceownerauthenticationwithbiometricsorcompanion.md) — Device owner will be authenticated by biometry or a companion device e.g. Watch, Mac, etc.
- [`LAPolicy.deviceOwnerAuthenticationWithCompanion`](lapolicy/deviceownerauthenticationwithcompanion.md) — Device owner will be authenticated by a companion device e.g. Watch, Mac, etc.

### Initializers

- [`init(rawValue:)`](lapolicy/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Checking availability

- [`canEvaluatePolicy(_:error:)`](lacontext/canevaluatepolicy(__error_)~17006b.md) — Assesses whether authentication can proceed for a given policy.
- [`biometryType`](lacontext/biometrytype.md) — The type of biometric authentication supported by the device.
- [`LABiometryType`](labiometrytype.md) — The set of available biometric authentication types.
