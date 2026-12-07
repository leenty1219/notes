---
title: "CMMutableDataBlockBuffer.BlockRegion"
path: /documentation/coremedia/cmmutabledatablockbuffer/blockregion
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer/blockregion
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMMutableDataBlockBuffer.BlockRegion

*Structure*

A contiguous region of mutable memory within a block buffer.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct BlockRegion
```

## Topics

### Instance Properties

- [`count`](blockregion/count.md) — Number of bytes in the block region
- [`endIndex`](blockregion/endindex.md) — The position one greater than the last valid subscript argument.
- [`regions`](blockregion/regions.md) — The single buffer that makes up this region.
- [`startIndex`](blockregion/startindex.md) — The position of the first element in a nonempty collection.

### Instance Methods

- [`withUnsafeBytes(_:)`](blockregion/withunsafebytes(__)~c8e1c9.md) — Calls the given closure with a pointer to the underlying bytes of the region’s contiguous storage.
- [`withUnsafeMutableBytes(_:)`](blockregion/withunsafemutablebytes(__)~aa7e43.md) — Calls the given closure with a mutable pointer to the underlying bytes of the region’s contiguous storage.

### Subscripts

- [`subscript(_:)`](blockregion/subscript(__)~a99b68.md) — Accesses the data byte at the specified position.

## Relationships

### Conforms To

- [`BidirectionalCollection`](../../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`ContiguousBytes`](../../foundation/contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`DataProtocol`](../../foundation/dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`RandomAccessCollection`](../../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
