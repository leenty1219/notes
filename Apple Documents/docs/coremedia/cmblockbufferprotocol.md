---
title: "CMBlockBufferProtocol"
path: /documentation/coremedia/cmblockbufferprotocol
url: https://developer.apple.com/documentation/coremedia/cmblockbufferprotocol
kind: protocol
module: Core Media
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# CMBlockBufferProtocol

*Protocol*

A protocol for objects that operate on a range of a block buffer.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
protocol CMBlockBufferProtocol
```

## Topics

### Modifying a Block Buffer

- [`copyDataBytes(to:)`](cmblockbufferprotocol/copydatabytes(to_)~2de5c5.md)
- [`dataBytes()`](cmblockbufferprotocol/databytes().md)
- [`fillDataBytes(with:)`](cmblockbufferprotocol/filldatabytes(with_)~7cba18.md)
- [`replaceDataBytes(with:)`](cmblockbufferprotocol/replacedatabytes(with_)~45a916.md)
- [`isContiguous`](cmblockbufferprotocol/iscontiguous.md)
- [`makeContiguous(allocator:deallocator:flags:)`](cmblockbufferprotocol/makecontiguous(allocator_deallocator_flags_)~4df98f.md)
- [`makeContiguous(allocator:flags:)`](cmblockbufferprotocol/makecontiguous(allocator_flags_)~484885.md)
- [`withContiguousStorage(_:)`](cmblockbufferprotocol/withcontiguousstorage(__)~6a5eb4.md)

### Inspecting a Block Buffer

- [`dataLength`](cmblockbufferprotocol/datalength.md)
- [`startIndex`](cmblockbufferprotocol/startindex.md)
- [`endIndex`](cmblockbufferprotocol/endindex.md)
- [`owner`](cmblockbufferprotocol/owner.md)

### Subscripts

- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-7a30d~c2f94a.md) — Creates a slice from a `ClosedRange`.
- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-1go3~065144.md)
- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-9ntfs~a44c7c.md)
- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-6ghj4~e1f2bc.md)
- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-532k5~0da48a.md)
- [`subscript(_:)`](cmblockbufferprotocol/subscript(__)-8jilq~45817d.md)

## Relationships

### Conforming Types

- [`CMBlockBuffer`](cmblockbuffer.md) — A reference to a block buffer instance.
- [`CMBlockBuffer.Slice`](cmblockbuffer/slice.md) — A slice of a `CMBlockBuffer` instance.

## See Also

### Data Types

- [`CMBlockBuffer`](cmblockbuffer.md) — A reference to a block buffer instance.
