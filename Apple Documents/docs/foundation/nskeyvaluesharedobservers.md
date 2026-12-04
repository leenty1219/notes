---
title: "NSKeyValueSharedObservers"
path: /documentation/foundation/nskeyvaluesharedobservers
url: https://developer.apple.com/documentation/foundation/nskeyvaluesharedobservers
kind: class
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# NSKeyValueSharedObservers

*Class*

A collection of key-value observations which may be registered with multiple observable objects

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
class NSKeyValueSharedObservers
```

## Topics

### Initializers

- [`init(observableClass:)`](nskeyvaluesharedobservers/init(observableclass_)~d99eef.md) — A new collection of observables for an observable object of the given class

### Instance Methods

- [`addSharedObserver(_:forKey:options:context:)`](nskeyvaluesharedobservers/addsharedobserver(__forkey_options_context_)~0f5a45.md) — Add a new observer to the collection.
- [`snapshot()`](nskeyvaluesharedobservers/snapshot().md) — A momentary snapshot of all observers added to the collection thus far, that can be assigned to an observable using `-[NSObject setSharedObservers:]`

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

### Classes

- [`NSKeyValueObservation`](nskeyvalueobservation.md)
- [`NSKeyValueSharedObserversSnapshot`](nskeyvaluesharedobserverssnapshot.md) — A collection of key-value observations which may be registered with multiple observable objects. Create using `-[NSKeyValueSharedObservers snapshot]`
