---
title: "ComparableComparator"
path: /documentation/foundation/comparablecomparator
url: https://developer.apple.com/documentation/foundation/comparablecomparator
kind: struct
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# ComparableComparator

*Structure*

A comparator that compares types according to their conformance to the comparable protocol.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
struct ComparableComparator<Compared> where Compared : Comparable
```

## Overview

The comparator uses the relevant type’s [`Comparable`](../swift/comparable.md) implementation to compare instances.

## Topics

### Using a Comparator

- [`compare(_:_:)`](comparablecomparator/compare(____)~303eb4.md) — Provides the relative ordering of two elements.

### Inspecting a Comparator

- [`order`](comparablecomparator/order.md) — The sort order that the comparator uses to compare.

### Initializers

- [`init(order:)`](comparablecomparator/init(order_)~54f826.md)

## Relationships

### Conforms To

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.

## See Also

### Sorting

- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`ComparisonResult`](comparisonresult.md) — Constants that indicate sort order.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.
- [`SortComparator`](sortcomparator.md) — A comparison algorithm for a specified type.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortOrder`](sortorder.md) — The orderings that you can perform sorts with.
