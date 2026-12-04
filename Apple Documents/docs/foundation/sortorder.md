---
title: "SortOrder"
path: /documentation/foundation/sortorder
url: https://developer.apple.com/documentation/foundation/sortorder
kind: enum
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# SortOrder

*Enumeration*

The orderings that you can perform sorts with.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@frozen enum SortOrder
```

## Topics

### Using Sort Orders

- [`SortOrder.forward`](sortorder/forward.md) — The ordering that places the first item before the second when comparing two items using an ascending order.
- [`SortOrder.reverse`](sortorder/reverse.md) — The ordering that places the first item after the second when comparing two items using an ascending order.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sorting

- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`ComparisonResult`](comparisonresult.md) — Constants that indicate sort order.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.
- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
