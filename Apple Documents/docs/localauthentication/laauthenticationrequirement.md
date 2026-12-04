---
title: "LAAuthenticationRequirement"
path: /documentation/localauthentication/laauthenticationrequirement
url: https://developer.apple.com/documentation/localauthentication/laauthenticationrequirement
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LAAuthenticationRequirement

*Class*

A set of requirements that protect a right.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LAAuthenticationRequirement
```

## Topics

### Specifying authentication requirements

- [`default`](laauthenticationrequirement/default.md) — The requirement that requires user authentication.
- [`biometry`](laauthenticationrequirement/biometry.md) — The requirement that requires biometric authentication.
- [`biometryCurrentSet`](laauthenticationrequirement/biometrycurrentset.md) — The requirement that requires user authentication with the current set of biometrics.
- [`biometry(fallback:)`](laauthenticationrequirement/biometry(fallback_)~f6b82d.md) — Creates a requirement that requires biometric authentication or a fallback requirement that you specify.

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Requirements

- [`LABiometryFallbackRequirement`](labiometryfallbackrequirement.md) — A set of requirements to fall back on if biometrics aren’t present.
