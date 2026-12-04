---
title: "DataProtocol"
path: /documentation/foundation/dataprotocol
url: https://developer.apple.com/documentation/foundation/dataprotocol
kind: protocol
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# DataProtocol

*Protocol*

A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol DataProtocol : RandomAccessCollection where Self.Element == UInt8, Self.SubSequence : DataProtocol
```

## Topics

### Accessing Backing Storage

- [`regions`](dataprotocol/regions-swift.property.md) — A collection of buffers that make up the whole of the type conforming to a data protocol.
- [`Regions`](dataprotocol/regions-swift.associatedtype.md) — A type that represents a collection of contiguous parts that make up the type conforming to a data protocol.

### Copying Underlying Bytes

- [`copyBytes(to:)`](dataprotocol/copybytes(to_)-52wps~cdcfb7.md) — Copies the bytes of data from the type into a typed memory buffer.
- [`copyBytes(to:)`](dataprotocol/copybytes(to_)-3mk27~6fe9d1.md) — Copies the bytes of data from the type into a raw memory buffer.
- [`copyBytes(to:count:)`](dataprotocol/copybytes(to_count_)-6krsm~0f0947.md) — Copies the provided number of bytes from the start of the type into  a typed memory buffer.
- [`copyBytes(to:count:)`](dataprotocol/copybytes(to_count_)-29t5~fe8e36.md) — Copies the provided number of bytes from the start of the type into a raw memory buffer.
- [`copyBytes(to:from:)`](dataprotocol/copybytes(to_from_)-1ol47~709b80.md) — Copies a range of the bytes from the type into a typed memory buffer.
- [`copyBytes(to:from:)`](dataprotocol/copybytes(to_from_)-1y839~92606f.md) — Copies a range of the bytes from the type into a raw memory buffer.

### Searching Within Data

- [`firstRange(of:)`](dataprotocol/firstrange(of_)~9595e9.md) — Returns the first found range of the type’s data buffer.
- [`firstRange(of:in:)`](dataprotocol/firstrange(of_in_)~fad28e.md) — Returns the first found range of the type’s data buffer.
- [`lastRange(of:)`](dataprotocol/lastrange(of_)~1c5b76.md) — Returns the last found range of the type’s data buffer.
- [`lastRange(of:in:)`](dataprotocol/lastrange(of_in_)~8d45c5.md) — Returns the last found range of the type’s data buffer.

## Relationships

### Inherits From

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

### Inherited By

- [`MutableDataProtocol`](mutabledataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.

### Conforming Types

- [`Data`](data.md) — A byte buffer in memory.
- [`NSData`](nsdata.md) — A static byte buffer in memory.
- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.
- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.

## See Also

### Binary Data

- [`Data`](data.md) — A byte buffer in memory.
- [`MutableDataProtocol`](mutabledataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.
- [`ContiguousBytes`](contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
