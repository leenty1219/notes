---
title: "NSFetchIndexDescription"
path: /documentation/coredata/nsfetchindexdescription
url: https://developer.apple.com/documentation/coredata/nsfetchindexdescription
kind: class
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSFetchIndexDescription

*Class*

The description of the index.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
class NSFetchIndexDescription
```

## Topics

### Creating an Index Description

- [`init(name:elements:)`](nsfetchindexdescription/init(name_elements_)~da34a7.md) — Creates a fetch index description using the specified name and element descriptions.

### Inspecting an Index Description

- [`elements`](nsfetchindexdescription/elements.md) — An array of fetch index element descriptions.
- [`entity`](nsfetchindexdescription/entity.md) — The entity description for the fetch index description.
- [`name`](nsfetchindexdescription/name.md) — The name of the fetch index description.
- [`partialIndexPredicate`](nsfetchindexdescription/partialindexpredicate.md) — A predicate that selects rows for indexing, if the index is a partial index.

### Initializers

- [`init(coder:)`](nsfetchindexdescription/init(coder_)~4dd5ba.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](../foundation/nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](../foundation/nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Working with indexes

- [`NSFetchIndexElementType`](nsfetchindexelementtype.md) — Defines the possible types of index elements.
- [`NSFetchIndexElementDescription`](nsfetchindexelementdescription.md) — Description of an Index Element
