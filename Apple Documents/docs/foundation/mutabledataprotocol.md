---
title: "MutableDataProtocol"
path: /documentation/foundation/mutabledataprotocol
url: https://developer.apple.com/documentation/foundation/mutabledataprotocol
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# MutableDataProtocol

*Protocol*

A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol MutableDataProtocol : DataProtocol, MutableCollection, RangeReplaceableCollection
```

## Topics

### Resetting Backing Storage

- [`resetBytes(in:)`](mutabledataprotocol/resetbytes(in_)~aa5c3a.md) — Replaces the contents of the data buffer with zeros for the provided range.

## Relationships

### Inherits From

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`RangeReplaceableCollection`](../swift/rangereplaceablecollection.md) — A collection that supports replacement of an arbitrary subrange of elements with the elements of another collection.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

### Conforming Types

- [`Data`](data.md) — A byte buffer in memory.

## See Also

### Binary Data

- [`Data`](data.md) — A byte buffer in memory.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`ContiguousBytes`](contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
