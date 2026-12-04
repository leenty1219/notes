---
title: "ComparisonResult"
path: /documentation/foundation/comparisonresult
url: https://developer.apple.com/documentation/foundation/comparisonresult
kind: enum
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# ComparisonResult

*Enumeration*

Constants that indicate sort order.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@frozen enum ComparisonResult
```

## Overview

These constants are used to indicate how items in a request are ordered, from the first one given in a method invocation or function call to the last (that is, left to right in code).

## Topics

### Creating a comparison result

- [`init(rawValue:)`](comparisonresult/init(rawvalue_)~856649.md)

### Constants

- [`ComparisonResult.orderedAscending`](comparisonresult/orderedascending.md) — The left operand is smaller than the right operand.
- [`ComparisonResult.orderedSame`](comparisonresult/orderedsame.md) — The two operands are equal.
- [`ComparisonResult.orderedDescending`](comparisonresult/ordereddescending.md) — The left operand is greater than the right operand.

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sorting

- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.
- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortOrder`](sortorder.md) — The orderings that you can perform sorts with.
