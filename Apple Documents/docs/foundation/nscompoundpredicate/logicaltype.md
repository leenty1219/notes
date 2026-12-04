---
title: "NSCompoundPredicate.LogicalType"
path: /documentation/foundation/nscompoundpredicate/logicaltype
url: https://developer.apple.com/documentation/foundation/nscompoundpredicate/logicaltype
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSCompoundPredicate.LogicalType

*Enumeration*

Constants that describe the possible types of a compound predicate.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
enum LogicalType
```

## Topics

### Constants

- [`NSCompoundPredicate.LogicalType.not`](logicaltype/not.md) — A logical NOT predicate.
- [`NSCompoundPredicate.LogicalType.and`](logicaltype/and.md) — A logical AND predicate.
- [`NSCompoundPredicate.LogicalType.or`](logicaltype/or.md) — A logical OR predicate.

### Initializers

- [`init(rawValue:)`](logicaltype/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Getting Information About a Compound Predicate

- [`compoundPredicateType`](compoundpredicatetype.md) — The predicate type for the receiver.
- [`subpredicates`](subpredicates.md) — The receiver’s subpredicates.
