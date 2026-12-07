---
title: "SortComparator"
path: /documentation/foundation/sortcomparator
url: https://developer.apple.com/documentation/foundation/sortcomparator
kind: protocol
module: Foundation
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+"
---

# SortComparator

*Protocol*

A comparison algorithm for a specified type.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 12.0+, tvOS 15.0+, visionOS 1.0+, watchOS 8.0+

```swift
@preconcurrency protocol SortComparator<Compared> : Hashable, Sendable
```

## Overview

Objects that conform to [`SortComparator`](sortcomparator.md) provide a comparison algorithm and storage for the sort order to use when comparing.

## Topics

### Inspecting a Comparator

- [`order`](sortcomparator/order.md) — The sort order that the comparator uses to compare.
- [`localized`](sortcomparator/localized.md) — A comparator that compares a string using a localized comparison in the current locale.
- [`localizedStandard`](sortcomparator/localizedstandard.md) — A comparator that compares a string using a localized, numeric comparison in the current locale.

### Using a Comparator

- [`compare(_:_:)`](sortcomparator/compare(____)~303eb4.md) — Provides the relative ordering of two elements based on the sort order of the comparator.
- [`Compared`](sortcomparator/compared.md) — A type that the sort comparator can compare.

## Relationships

### Inherits From

- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

### Conforming Types

- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.

## See Also

### Sorting

- [`NSSortDescriptor`](nssortdescriptor.md) — An immutable description of how to order a collection of objects according to a property common to all the objects.
- [`ComparisonResult`](comparisonresult.md) — Constants that indicate sort order.
- [`SortDescriptor`](sortdescriptor.md) — A serializable description of how to sort numerics and strings.
- [`ComparableComparator`](comparablecomparator.md) — A comparator that compares types according to their conformance to the comparable protocol.
- [`KeyPathComparator`](keypathcomparator.md) — A comparator that uses another sort comparator to provide the comparison of values at a key path.
- [`SortOrder`](sortorder.md) — The orderings that you can perform sorts with.
