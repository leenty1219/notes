---
title: "NSCollectionChangeType"
path: /documentation/foundation/nscollectionchangetype
url: https://developer.apple.com/documentation/foundation/nscollectionchangetype
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# NSCollectionChangeType

*Enumeration*

The type of change represented in computing the difference of an ordered collection.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum NSCollectionChangeType
```

## Topics

### Types of Ordered Collection Changes

- [`NSCollectionChangeType.insert`](nscollectionchangetype/insert.md) — A change type that represents the insertion of an object into an ordered collection.
- [`NSCollectionChangeType.remove`](nscollectionchangetype/remove.md) — A change type that represents the removal of an object from an ordered collection.

### Initializers

- [`init(rawValue:)`](nscollectionchangetype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Accessing Changes

- [`hasChanges`](nsorderedcollectiondifference/haschanges.md) — A Boolean value that indicates if the difference has changes.
- [`insertions`](nsorderedcollectiondifference/insertions.md) — A collection of insertion change objects.
- [`removals`](nsorderedcollectiondifference/removals.md) — A collection of removal change objects.
- [`NSOrderedCollectionChange`](nsorderedcollectionchange.md) — An object that represents an indexed change within an ordered collection.
