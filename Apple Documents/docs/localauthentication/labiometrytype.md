---
title: "LABiometryType"
path: /documentation/localauthentication/labiometrytype
url: https://developer.apple.com/documentation/localauthentication/labiometrytype
kind: enum
module: Local Authentication
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.2+, visionOS 1.0+, watchOS 11.0+"
---

# LABiometryType

*Enumeration*

The set of available biometric authentication types.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13.2+, visionOS 1.0+, watchOS 11.0+

```swift
enum LABiometryType
```

## Topics

### Types

- [`LABiometryType.none`](labiometrytype/none.md) — No biometry type is supported.
- [`LABiometryType.faceID`](labiometrytype/faceid.md) — The device supports Face ID.
- [`LABiometryType.touchID`](labiometrytype/touchid.md) — The device supports Touch ID.
- [`LABiometryType.opticID`](labiometrytype/opticid.md) — The device supports Optic ID.

### Legacy Types

- [`LABiometryNone`](labiometrytype/labiometrynone.md) — No biometry type is supported. *(deprecated)*

### Initializers

- [`init(rawValue:)`](labiometrytype/init(rawvalue_)~856649.md)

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
- [`LAPolicy`](lapolicy.md) — The set of available local authentication policies.
- [`biometryType`](lacontext/biometrytype.md) — The type of biometric authentication supported by the device.
