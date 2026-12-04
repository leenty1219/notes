---
title: "MLModelCollection.Entry"
path: /documentation/coreml/mlmodelcollection/entry
url: https://developer.apple.com/documentation/coreml/mlmodelcollection/entry
kind: class
module: Core ML
platforms: "iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)"
---

# MLModelCollection.Entry

*Class*

A model and its identifier within a model collection.

**Availability:** iOS 14.0+ (deprecated 17.4), iPadOS 14.0+ (deprecated 17.4), Mac Catalyst 14.0+ (deprecated 17.4), visionOS 1.0+ (deprecated 1.1)

```swift
class Entry
```

## Topics

### Identifying a model

- [`modelIdentifier`](entry/modelidentifier.md) — The name of the model, which is unique to the collection. *(deprecated)*

### Locating a compiled model file

- [`modelURL`](entry/modelurl.md) — The compiled model’s location on the device’s file system. *(deprecated)*

### Comparing model collection entries

- [`isEqual(to:)`](entry/isequal(to_)~36f94a.md) — Returns a Boolean value that indicates whether the two entries are equal. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Retreiving models from a collection

- [`entries`](entries.md) — A dictionary of model entries keyed to the models’ identifiers. *(deprecated)*
