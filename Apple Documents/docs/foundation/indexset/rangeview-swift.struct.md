---
title: "IndexSet.RangeView"
path: /documentation/foundation/indexset/rangeview-swift.struct
url: https://developer.apple.com/documentation/foundation/indexset/rangeview-swift.struct
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# IndexSet.RangeView

*Structure*

A view of the contents of an IndexSet, organized by range.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
struct RangeView
```

## Overview

For example, if an IndexSet is composed of: `[1..<5]` and `[7..<10]` and `[13]` then calling `next()` on this view’s iterator will produce 3 ranges before returning nil.

## Topics

### Counting Indexes

- [`count`](count.md) — Returns the number of integers in `self`.
- [`endIndex`](rangeview-swift.struct/endindex.md) — The ending index in the range.
- [`first`](first.md) — The first integer in `self`, or nil if `self` is empty.
- [`isEmpty`](isempty.md) — Returns `true` if self contains no values.
- [`last`](last.md) — The last integer in `self`, or nil if `self` is empty.
- [`startIndex`](rangeview-swift.struct/startindex.md) — The beginning index in the range.

### Accessing Indexes

- [`subscript(_:)`](rangeview-swift.struct/subscript(__)-5r66q~9a7063.md) — Accesses the items at the given range of indexes.
- [`subscript(_:)`](rangeview-swift.struct/subscript(__)-8gh0x~67834b.md) — Accesses the item at the given index.

### Finding Indexes

- [`startIndex`](rangeview-swift.struct/startindex.md) — The beginning index in the range.
- [`endIndex`](rangeview-swift.struct/endindex.md) — The ending index in the range.
- [`index(after:)`](rangeview-swift.struct/index(after_)~976478.md) — Returns the index in the range after the specified one.
- [`index(before:)`](rangeview-swift.struct/index(before_)~ee7e99.md) — Returns the index in the range before the specified one.

### Iterating over Indexes

- [`makeIterator()`](rangeview-swift.struct/makeiterator().md) — Returns an iterator over the indexes of this range view.

### Testing for Inclusion in the Range

- [`contains(_:)`](contains(__)~6f3567.md) — Returns `true` if `self` contains `integer`.
- [`index(after:)`](rangeview-swift.struct/index(after_)~976478.md) — Returns the index in the range after the specified one.
- [`index(before:)`](rangeview-swift.struct/index(before_)~ee7e99.md) — Returns the index in the range before the specified one.
- [`makeIterator()`](rangeview-swift.struct/makeiterator().md) — Returns an iterator over the indexes of this range view.

### Type Aliases

- [`IndexSet.RangeView.Index`](rangeview-swift.struct/index.md) — An alias for the type of an index.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Getting a Range-Based View

- [`rangeView(of:)`](rangeview(of_)-5xqe8~7648c1.md) — Returns a `Range`-based view of `self`.
- [`rangeView`](rangeview-swift.property.md) — Returns a `Range`-based view of the entire contents of `self`.
