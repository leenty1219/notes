---
title: "NSFetchIndexElementType"
path: /documentation/coredata/nsfetchindexelementtype
url: https://developer.apple.com/documentation/coredata/nsfetchindexelementtype
kind: enum
module: Core Data
platforms: "iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+"
---

# NSFetchIndexElementType

*Enumeration*

Defines the possible types of index elements.

**Availability:** iOS 11.0+, iPadOS 11.0+, Mac Catalyst 13.1+, macOS 10.13+, tvOS 11.0+, visionOS 1.0+, watchOS 4.0+

```swift
enum NSFetchIndexElementType
```

## Topics

### Index Types

- [`NSFetchIndexElementType.binary`](nsfetchindexelementtype/binary.md) — A binary index type.
- [`NSFetchIndexElementType.rTree`](nsfetchindexelementtype/rtree.md) — An R-tree index type.

### Initializers

- [`init(rawValue:)`](nsfetchindexelementtype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Working with indexes

- [`NSFetchIndexDescription`](nsfetchindexdescription.md) — The description of the index.
- [`NSFetchIndexElementDescription`](nsfetchindexelementdescription.md) — Description of an Index Element
