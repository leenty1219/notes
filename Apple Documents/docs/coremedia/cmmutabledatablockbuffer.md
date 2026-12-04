---
title: "CMMutableDataBlockBuffer"
path: /documentation/coremedia/cmmutabledatablockbuffer
url: https://developer.apple.com/documentation/coremedia/cmmutabledatablockbuffer
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMMutableDataBlockBuffer

*Structure*

A block buffer that provides read-write access to a range of bytes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CMMutableDataBlockBuffer
```

## Overview

Mutable block buffer provides a contiguous range of data offsets (from 0 to [`count`](cmmutabledatablockbuffer/count.md)) a possibly non-contiguous range of bytes. The bytes referenced by this buffer are mutable.

## Topics

### Classes

- [`CMMutableDataBlockBuffer.MemoryPool`](cmmutabledatablockbuffer/memorypool.md) — Optimize memory allocations when working with large block buffers.

### Structures

- [`CMMutableDataBlockBuffer.BlockRegion`](cmmutabledatablockbuffer/blockregion.md) — A contiguous region of mutable memory within a block buffer.
- [`CMMutableDataBlockBuffer.BlockSource`](cmmutabledatablockbuffer/blocksource.md) — Provides ability to allocate memory for blocks using custom allocator

### Operators

- [`+=(_:_:)`](cmmutabledatablockbuffer/+=(____)~89f1d4.md) — Appends the bytes of another block buffer without copying.

### Initializers

- [`init(copying:blockSource:)`](cmmutabledatablockbuffer/init(copying_blocksource_)~af208f.md) — Creates a block buffer by copying the given audio buffer list.
- [`init(count:blockSource:)`](cmmutabledatablockbuffer/init(count_blocksource_)~d6f9d0.md) — Creates a block buffer with `count` number of bytes.
- [`init(subBlockCapacity:blockSource:)`](cmmutabledatablockbuffer/init(subblockcapacity_blocksource_)~61fbde.md) — Creates a block buffer with at least `subBlockCapacity` number of sub blocks.
- [`init(unsafeBlockBuffer:)`](cmmutabledatablockbuffer/init(unsafeblockbuffer_)~1296b2.md) — Creates a mutable block buffer from an existing block buffer.

### Instance Properties

- [`attachments`](cmmutabledatablockbuffer/attachments-swift.property.md)
- [`count`](cmmutabledatablockbuffer/count.md) — The number of bytes in the block buffer.
- [`endIndex`](cmmutabledatablockbuffer/endindex.md) — The position one greater than the last valid subscript argument.
- [`indices`](cmmutabledatablockbuffer/indices-swift.property.md) — The indices that are valid for subscripting the collection, in ascending order.
- [`isContiguous`](cmmutabledatablockbuffer/iscontiguous.md) — Determine whether the block buffer is contiguous.
- [`isEmpty`](cmmutabledatablockbuffer/isempty.md) — Indicates whether the block buffer is empty.
- [`startIndex`](cmmutabledatablockbuffer/startindex.md) — The position of the first element.

### Instance Methods

- [`append(referenceOf:range:optimizeDepth:)`](cmmutabledatablockbuffer/append(referenceof_range_optimizedepth_)~e4347c.md) — Append a reference to a range of another block buffer.
- [`copyBytes(to:)`](cmmutabledatablockbuffer/copybytes(to_)~63cfe5.md) — Copy all bytes to the destination buffer.
- [`copyBytes(to:from:)`](cmmutabledatablockbuffer/copybytes(to_from_)~b769a1.md) — Copy the bytes from the given range to the destination buffer.
- [`extend(by:)`](cmmutabledatablockbuffer/extend(by_)~f511bc.md) — Extend block buffer by appending a memory block of count bytes.
- [`isRangeContiguous(_:)`](cmmutabledatablockbuffer/israngecontiguous(__)~f665b6.md) — Returns true if the given range refers to a contiguous block of memory.
- [`replaceAll(repeating:)`](cmmutabledatablockbuffer/replaceall(repeating_)~c0ef70.md) — Replace all bytes in the buffer with the given byte.
- [`replaceAll(with:)`](cmmutabledatablockbuffer/replaceall(with_)-4sg07~7ab34d.md) — Replace all data in the buffer with new bytes.
- [`replaceAll(with:)`](cmmutabledatablockbuffer/replaceall(with_)-6jidg~bae489.md) — Replace all data in the buffer with new bytes.
- [`replaceSubrange(_:repeating:)`](cmmutabledatablockbuffer/replacesubrange(__repeating_)~ed8226.md) — Fill a range in the buffer with given byte.
- [`replaceSubrange(_:with:)`](cmmutabledatablockbuffer/replacesubrange(__with_)-5w62q~d035a1.md) — Replace a range of bytes in the block buffer.
- [`replaceSubrange(_:with:)`](cmmutabledatablockbuffer/replacesubrange(__with_)-7rqdy~7cae6c.md) — Replace a range of bytes in the block buffer.
- [`withContiguousMutableStorageIfAvailable(in:_:)`](cmmutabledatablockbuffer/withcontiguousmutablestorageifavailable(in___)~3b23d7.md) — Access contents of the buffer if available as contiguous memory block.
- [`withContiguousStorageIfAvailable(in:_:)`](cmmutabledatablockbuffer/withcontiguousstorageifavailable(in___)~785f7b.md) — Access contents of the buffer if available as contiguous memory block.
- [`withUnsafeBlockBuffer(_:)`](cmmutabledatablockbuffer/withunsafeblockbuffer(__)~dbb2da.md) — Access the underlying CMBlockBuffer instance.
- [`withUnsafeBlockRegions(_:)`](cmmutabledatablockbuffer/withunsafeblockregions(__)~160e60.md) — Access the potentially non-contiguous memory region referenced by this block buffer.
- [`withUnsafeMutableBlockRegions(_:)`](cmmutabledatablockbuffer/withunsafemutableblockregions(__)~69eb25.md) — Access the potentially non-contiguous memory region referenced by this block buffer.

### Subscripts

- [`subscript(_:)`](cmmutabledatablockbuffer/subscript(__)~a99b68.md) — Accesses the data byte at the specified position.

### Type Aliases

- [`CMMutableDataBlockBuffer.Attachments`](cmmutabledatablockbuffer/attachments-swift.typealias.md)
- [`CMMutableDataBlockBuffer.Index`](cmmutabledatablockbuffer/index.md)
- [`CMMutableDataBlockBuffer.Indices`](cmmutabledatablockbuffer/indices-swift.typealias.md)

## Relationships

### Conforms To

- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMReadOnlyDataBlockBuffer`](cmreadonlydatablockbuffer.md) — A block buffer that provides read-only access to the a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
