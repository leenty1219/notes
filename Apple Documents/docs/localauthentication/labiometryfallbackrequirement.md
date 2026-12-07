---
title: "LABiometryFallbackRequirement"
path: /documentation/localauthentication/labiometryfallbackrequirement
url: https://developer.apple.com/documentation/localauthentication/labiometryfallbackrequirement
kind: class
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LABiometryFallbackRequirement

*Class*

A set of requirements to fall back on if biometrics aren’t present.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
class LABiometryFallbackRequirement
```

## Topics

### Specifying biometric fallback requirements

- [`default`](labiometryfallbackrequirement/default.md) — The default biometric fallback requirement.
- [`devicePasscode`](labiometryfallbackrequirement/devicepasscode.md) — The fallback requirement that requires entering the device passcode.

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

- [`LAAuthenticationRequirement`](laauthenticationrequirement.md) — A set of requirements that protect a right.
