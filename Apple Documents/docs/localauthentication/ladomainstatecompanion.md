---
title: "LADomainStateCompanion"
path: /documentation/localauthentication/ladomainstatecompanion
url: https://developer.apple.com/documentation/localauthentication/ladomainstatecompanion
kind: class
module: Local Authentication
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+"
---

# LADomainStateCompanion

*Class*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+

```swift
class LADomainStateCompanion
```

## Topics

### Instance Properties

- [`availableCompanionTypes`](ladomainstatecompanion/availablecompaniontypes-1t7ur.md)
- [`stateHash`](ladomainstatecompanion/statehash.md) — Contains combined state hash data for all available companion types. . Returns `nil` if no companion devices are paired.

### Instance Methods

- [`stateHash(for:)`](ladomainstatecompanion/statehash(for_)~b3cc37.md) — Returns state hash data for the given companion type.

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
