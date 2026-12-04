---
title: "LAEnvironment.Mechanism"
path: /documentation/localauthentication/laenvironment/mechanism
url: https://developer.apple.com/documentation/localauthentication/laenvironment/mechanism
kind: class
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+"
---

# LAEnvironment.Mechanism

*Class*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, visionOS 2.0+, watchOS 11.0+

```swift
class Mechanism
```

## Topics

### Instance Properties

- [`iconSystemName`](mechanism/iconsystemname.md) — Name of the SF Symbol representing this authentication mechanism.
- [`isUsable`](mechanism/isusable.md)
- [`localizedName`](mechanism/localizedname.md) — The localized name of the authentication mechanism, e.g. “Touch ID”, “Face ID” etc.

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`LAEnvironment.MechanismBiometry`](mechanismbiometry.md)
- [`LAEnvironment.MechanismCompanion`](mechanismcompanion.md)
- [`LAEnvironment.MechanismUserPassword`](mechanismuserpassword.md)

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
