---
title: "DispatchData"
path: /documentation/dispatch/dispatchdata
url: https://developer.apple.com/documentation/dispatch/dispatchdata
kind: struct
module: Dispatch
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# DispatchData

*Structure*

An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
struct DispatchData
```

## Overview

The memory buffer managed by this object may be a single contiguous block of memory, or it may consist of multiple discontiguous blocks. For the discontiguous case, the dispatch data object makes it appear as if the memory is contiguous.

## Topics

### Creating a Dispatch Data Structure

- [`init(bytes:)`](dispatchdata/init(bytes_)-9lrd~c72a0a.md) — Creates a new dispatch data object from the specified memory buffer.
- [`init(bytesNoCopy:deallocator:)`](dispatchdata/init(bytesnocopy_deallocator_)-vfoe~ba9246.md) — Creates a new dispatch data object using the specified memory buffer and deallocator.
- [`withUnsafeBytes(body:)`](dispatchdata/withunsafebytes(body_)~c00838.md)
- [`DispatchData.Deallocator`](dispatchdata/deallocator.md) — Memory deallocators for dispatch data objects.
- [`empty`](dispatchdata/empty.md) — A dispatch data object representing a zero-length memory region.

### Appending Data to the Buffer

- [`append(_:)`](dispatchdata/append(__)-3bvdr~8b47cb.md)
- [`append(_:)`](dispatchdata/append(__)-9sgkq~ce975a.md)
- [`append(_:)`](dispatchdata/append(__)-1m94x~078db1.md)

### Copying Bytes

- [`copyBytes(to:count:)`](dispatchdata/copybytes(to_count_)-3j0qx~46a131.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-7zz4y~f725c2.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-60yai~b74793.md)

### Accessing Buffer Data

- [`subscript(_:)`](dispatchdata/subscript(__)~a99b68.md)
- [`region(location:)`](dispatchdata/region(location_)~7d9c0c.md)
- [`DispatchData.Region`](dispatchdata/region.md)

### Iterating Over the Buffer Contents

- [`makeIterator()`](dispatchdata/makeiterator().md)
- [`enumerateBytes(_:)`](dispatchdata/enumeratebytes(__)~6bc357.md)

### Retrieving Buffer Subsequences

- [`subdata(in:)`](dispatchdata/subdata(in_)~4a10ca.md)

### Combining Sequence Elements

- [`append(_:)`](dispatchdata/append(__)-3bvdr~8b47cb.md)
- [`append(_:)`](dispatchdata/append(__)-9sgkq~ce975a.md)
- [`append(_:)`](dispatchdata/append(__)-1m94x~078db1.md)
- [`append(_:count:)`](dispatchdata/append(__count_)~62f06c.md)
- [`copyBytes(to:count:)`](dispatchdata/copybytes(to_count_)-4ffyj~e64e6c.md)
- [`copyBytes(to:count:)`](dispatchdata/copybytes(to_count_)-3j0qx~46a131.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-7zz4y~f725c2.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-6ztcb~86acdd.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-60yai~b74793.md)
- [`enumerateBytes(_:)`](dispatchdata/enumeratebytes(__)~6bc357.md)
- [`makeIterator()`](dispatchdata/makeiterator().md)
- [`region(location:)`](dispatchdata/region(location_)~7d9c0c.md)
- [`subdata(in:)`](dispatchdata/subdata(in_)~4a10ca.md)
- [`withUnsafeBytes(body:)`](dispatchdata/withunsafebytes(body_)~c00838.md)

### Deprecated

- [`init(bytes:)`](dispatchdata/init(bytes_)-mkbp~eec622.md) — Initialize a data object with copied memory content.
- [`init(bytesNoCopy:deallocator:)`](dispatchdata/init(bytesnocopy_deallocator_)-7h08w~7a6813.md) — Initialize a data object without copying the bytes.
- [`append(_:count:)`](dispatchdata/append(__count_)~62f06c.md)
- [`copyBytes(to:count:)`](dispatchdata/copybytes(to_count_)-4ffyj~e64e6c.md)
- [`copyBytes(to:from:)`](dispatchdata/copybytes(to_from_)-6ztcb~86acdd.md)

### Instance Methods

- [`enumerateBytes(block:)`](dispatchdata/enumeratebytes(block_)~ad700c.md)

## Relationships

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`DataProtocol`](../foundation/dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.

## See Also

### System Event Monitoring

- [`DispatchSource`](dispatchsource.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [Dispatch Source](dispatch-source.md) — An object that coordinates the processing of specific low-level system events, such as file-system events, timers, and UNIX signals.
- [`DispatchIO`](dispatchio.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [`DispatchDataIterator`](dispatchdataiterator.md) — A byte-by-byte iterator over the contents of a dispatch data object.
- [Dispatch I/O](dispatch-i-o.md) — An object that manages operations on a file descriptor using either stream-based or random-access semantics.
- [Dispatch Data](dispatch-data.md) — An object that manages a memory-based data buffer and exposes it as a contiguous block of memory.
- [`DispatchSourceProtocol`](dispatchsourceprotocol.md) — Defines a common set of properties and methods that are shared with all dispatch source types.
