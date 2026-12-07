---
title: "CMReadOnlyDataBlockBuffer"
path: /documentation/coremedia/cmreadonlydatablockbuffer
url: https://developer.apple.com/documentation/coremedia/cmreadonlydatablockbuffer
kind: struct
module: Core Media
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# CMReadOnlyDataBlockBuffer

*Structure*

A block buffer that provides read-only access to the a range of bytes.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct CMReadOnlyDataBlockBuffer
```

## Overview

Block buffer provides a contiguous range of data offsets (from 0 to [`count`](cmreadonlydatablockbuffer/count.md)) across a possibly non-contiguous range of bytes. The byte range may contain memory blocks and buffer references. The bytes held by this buffer can not be modified. However, the composition of the byte range can be changed by appending other memory blocks or buffer references.

## Topics

### Structures

- [`CMReadOnlyDataBlockBuffer.BlockRegion`](cmreadonlydatablockbuffer/blockregion.md) — A contiguous region of memory within a block buffer.

### Operators

- [`+(_:_:)`](cmreadonlydatablockbuffer/+(____)-58lg4~f6a633.md) — Creates a new block buffer by concatenating two block buffers.
- [`+(_:_:)`](cmreadonlydatablockbuffer/+(____)-92jke~37a93f.md) — Creates a new block buffer by concatenating two block buffers.
- [`+=(_:_:)`](cmreadonlydatablockbuffer/+=(____)-67kx8~d210f6.md) — Appends the bytes of another block buffer without copying.
- [`+=(_:_:)`](cmreadonlydatablockbuffer/+=(____)-7fm8e~1411cd.md) — Appends the bytes of another block buffer without copying.

### Initializers

- [`init(_:)`](cmreadonlydatablockbuffer/init(__)-5fdm2~1756e4.md) — Create a readonly block buffer from existing block buffer.
- [`init(_:)`](cmreadonlydatablockbuffer/init(__)-80jym~66efe7.md)
- [`init(_:)`](cmreadonlydatablockbuffer/init(__)-w7h3~54a675.md) — Create a new block buffer referencing bytes from Data.
- [`init(subBlockCapacity:)`](cmreadonlydatablockbuffer/init(subblockcapacity_)~17ab40.md) — Create empty block buffer.
- [`init(unsafeBlockBuffer:)`](cmreadonlydatablockbuffer/init(unsafeblockbuffer_)~1296b2.md) — Create a readonly block buffer from an existing block buffer.

### Instance Properties

- [`attachments`](cmreadonlydatablockbuffer/attachments-swift.property.md)
- [`isContiguous`](cmreadonlydatablockbuffer/iscontiguous.md) — Determine whether the block buffer is contiguous.

### Instance Methods

- [`append(referenceOf:optimizeDepth:)`](cmreadonlydatablockbuffer/append(referenceof_optimizedepth_)-2x1ta~3dc1fb.md) — Append a reference to a range of another block buffer.
- [`append(referenceOf:optimizeDepth:)`](cmreadonlydatablockbuffer/append(referenceof_optimizedepth_)-5g65c~59fba1.md) — Append a reference to a range of another block buffer.
- [`withContiguousStorageIfAvailable(_:)`](cmreadonlydatablockbuffer/withcontiguousstorageifavailable(__)-7tacg~517440.md) — Access contents of the buffer if available as contiguous memory block.
- [`withUnsafeBlockBuffer(_:)`](cmreadonlydatablockbuffer/withunsafeblockbuffer(__)~dbb2da.md) — Access the underlying CMBlockBuffer instance.

### Type Aliases

- [`CMReadOnlyDataBlockBuffer.Attachments`](cmreadonlydatablockbuffer/attachments-swift.typealias.md)

### Default Implementations

- [Collection Implementations](cmreadonlydatablockbuffer/collection-implementations.md)
- [DataProtocol Implementations](cmreadonlydatablockbuffer/dataprotocol-implementations.md)
- [RandomAccessCollection Implementations](cmreadonlydatablockbuffer/randomaccesscollection-implementations.md)
- [Sequence Implementations](cmreadonlydatablockbuffer/sequence-implementations.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`CMSampleBuffer.Content`](cmsamplebuffer/content.md) — All buffer types that can be carried by sample buffer are marked by this protocol.
- [`CMSampleBuffer.ContentWithFormatDescription`](cmsamplebuffer/contentwithformatdescription.md) — This is a marker protocol to indicate content that always has a format description.
- [`CMSampleBuffer.MultiSampleContent`](cmsamplebuffer/multisamplecontent.md) — This is a marker protocol to indicate content that supports multiple samples.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DataProtocol`](../foundation/dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### Sample Processing

- [CMSampleBuffer](cmsamplebuffer-api.md) — An object that contains zero or more media samples of a uniform media type.
- [CMBlockBuffer](cmblockbuffer-api.md) — An object the system uses to move blocks of memory through a processing system.
- [CMTaggedBufferGroup](cmtaggedbuffergroup.md) — Objective-C types and interfaces for working with Core Media tagged buffer groups.
- [CMFormatDescription](cmformatdescription-api.md) — A media format descriptor that describes the samples in a sample buffer.
- [CMAttachment](cmattachment-api.md) — Add supporting metadata to sample buffers.
- [`CMTaggedBuffer`](cmtaggedbuffer.md) — An instance of a media buffer containing metadata tags.
- [`CMMutableDataBlockBuffer`](cmmutabledatablockbuffer.md) — A block buffer that provides read-write access to a range of bytes.
- [`CMReadySampleBuffer`](cmreadysamplebuffer.md) — Buffer carrying readily available samples of media data.
- [`CMSampleDataReference`](cmsampledatareference.md) — References sample data in at a URL.
- [`CMTaggedDynamicBuffer`](cmtaggeddynamicbuffer.md) — Contains a collection of tags associated with a read-only media buffer.
