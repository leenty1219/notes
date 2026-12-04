---
title: "Data"
path: /documentation/foundation/data
url: https://developer.apple.com/documentation/foundation/data
kind: struct
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# Data

*Structure*

A byte buffer in memory.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
@frozen struct Data
```

## Mentioned in

- [Processing URL session data task results with Combine](processing-url-session-data-task-results-with-combine.md)
- [Encoding and Decoding Custom Types](encoding-and-decoding-custom-types.md)

## Overview

The [`Data`](data.md) value type allows simple byte buffers to take on the behavior of Foundation objects. You can create empty or pre-populated buffers from a variety of sources and later add or remove bytes. You can filter and sort the content, or compare against other buffers. You can manipulate subranges of bytes and iterate over some or all of them.

[`Data`](data.md) bridges to the [`NSData`](nsdata.md) class and its mutable subclass, [`NSMutableData`](nsmutabledata.md). You can use these interchangeably in code that interacts with Objective-C APIs.

## Topics

### Creating Empty Data

- [`init()`](data/init().md) — Creates an empty data buffer.
- [`init(capacity:)`](data/init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`init(count:)`](data/init(count_)~18323c.md) — Creates a new data buffer with the specified count of zeroed bytes.
- [`resetBytes(in:)`](data/resetbytes(in_)~aa5c3a.md) — Sets a region of the data buffer to `0`.

### Creating Populated Data

- [`init()`](data/init().md) — Creates an empty data buffer.
- [`init(buffer:)`](data/init(buffer_)-75sng~9f9dbe.md) — Creates a data buffer with copied memory content using a buffer pointer.
- [`init(buffer:)`](data/init(buffer_)-6xgv4~c02a8d.md) — Creates a data buffer with copied memory content using a mutable buffer pointer.
- [`init(bytes:count:)`](data/init(bytes_count_)~64465d.md) — Creates data with copied memory content.
- [`init(bytesNoCopy:count:deallocator:)`](data/init(bytesnocopy_count_deallocator_)~9ef26e.md) — Creates a data buffer with memory content without copying the bytes.
- [`init(capacity:)`](data/init(capacity_)~5a10cc.md) — Creates an empty data buffer of a specified size.
- [`init(count:)`](data/init(count_)~18323c.md) — Creates a new data buffer with the specified count of zeroed bytes.

### Creating Data from Raw Memory

- [`init(bytes:count:)`](data/init(bytes_count_)~64465d.md) — Creates data with copied memory content.
- [`init(buffer:)`](data/init(buffer_)-75sng~9f9dbe.md) — Creates a data buffer with copied memory content using a buffer pointer.
- [`init(buffer:)`](data/init(buffer_)-6xgv4~c02a8d.md) — Creates a data buffer with copied memory content using a mutable buffer pointer.
- [`init(bytesNoCopy:count:deallocator:)`](data/init(bytesnocopy_count_deallocator_)~9ef26e.md) — Creates a data buffer with memory content without copying the bytes.
- [`Data.Deallocator`](data/deallocator.md) — A deallocator you use to customize how the backing store is deallocated for data created with the no-copy initializer.

### Reading and Writing Data

- [`write(to:options:)`](data/write(to_options_)~bb3d2b.md) — Writes the contents of the data buffer to a location.
- [`Data.ReadingOptions`](data/readingoptions.md) — Options to control the reading of data from a URL.
- [`Data.WritingOptions`](data/writingoptions.md) — Options to control the writing of data to a URL.

### Base-64 Encoding

- [`base64EncodedData(options:)`](data/base64encodeddata(options_)~d43cfa.md) — Returns Base-64 encoded data.
- [`base64EncodedString(options:)`](data/base64encodedstring(options_)~ddbd32.md) — Returns a Base-64 encoded string.
- [`Data.Base64DecodingOptions`](data/base64decodingoptions.md) — Options to use when decoding data.
- [`Data.Base64EncodingOptions`](data/base64encodingoptions.md) — Options to use when encoding data.

### Accessing Bytes

- [`subscript(_:)`](data/subscript(__)-6lc96~117c47.md) — Accesses the bytes at the specified range of indexes.
- [`subscript(_:)`](data/subscript(__)-8kg64~4ba604.md) — Accesses the byte at the specified index.

### Accessing Underlying Memory

- [`withUnsafeBytes(_:)`](data/withunsafebytes(__)~c8e1c9.md) — Accesses the raw bytes in the data’s buffer.
- [`withUnsafeMutableBytes(_:)`](data/withunsafemutablebytes(__)-7ac1g~8af862.md) — Mutates the raw bytes in the data’s buffer.
- [`copyBytes(to:count:)`](data/copybytes(to_count_)~a580f3.md) — Copies the contents of the data to memory.
- [`copyBytes(to:from:)`](data/copybytes(to_from_)-8qk4r~b910c8.md) — Copies a subset of the contents of the data to memory.
- [`copyBytes(to:from:)`](data/copybytes(to_from_)-4o6zj~974363.md) — Copies the bytes in a range from the data into a buffer.

### Adding Bytes

- [`append(_:)`](data/append(__)-vjwy~fd696d.md) — Appends the specified data to the end of this data.
- [`append(_:)`](data/append(__)-xtlw~9a68f0.md) — Append a buffer of bytes to the data.
- [`append(_:count:)`](data/append(__count_)~62f06c.md) — Appends the specified bytes from memory to the end of the data.
- [`reserveCapacity(_:)`](data/reservecapacity(__)~7f4a4e.md) — Prepares the collection to store the specified number of elements, when doing so is appropriate for the underlying type.

### Replacing a Range of Bytes

- [`replaceSubrange(_:with:)`](data/replacesubrange(__with_)-9u7ry~f5701d.md) — Replaces a region of bytes in the data with new bytes from a collection.
- [`replaceSubrange(_:with:)`](data/replacesubrange(__with_)-9nzh~c1fc86.md) — Replaces a region of bytes in the data with new bytes from a buffer.
- [`replaceSubrange(_:with:count:)`](data/replacesubrange(__with_count_)~eec257.md) — Replaces a region of bytes in the data with bytes from memory.

### Finding Bytes

- [`range(of:options:in:)`](data/range(of_options_in_)~c2a8b9.md) — Finds the range of the specified data as a subsequence of this data, if it exists.
- [`Data.SearchOptions`](data/searchoptions.md) — Options that control a data search operation.

### Excluding Bytes

- [`advanced(by:)`](data/advanced(by_)~eca6cf.md) — Returns a new data buffer created by removing the given number of bytes from the front of the original buffer.

### Iterating Over Bytes

- [`makeIterator()`](data/makeiterator().md) — Returns an iterator over the contents of the data.
- [`Data.Iterator`](data/iterator.md) — An iterator that operates over the contents of data.
- [`enumerateBytes(_:)`](data/enumeratebytes(__)~6bc357.md) — Enumerates the contents of the data’s buffer.

### Splitting the Buffer

- [`subdata(in:)`](data/subdata(in_)~4a10ca.md) — Returns a new copy of the data in a specified range.

### Comparing Data

- [`==(_:_:)`](data/==(____)~01cdb1.md) — Returns `true` if the two `Data` arguments are equal.

### Manipulating Indexes

- [`Data.Index`](data/index.md) — A type used to indicate a position in a data’s buffer.
- [`startIndex`](data/startindex.md) — The beginning index into the data.
- [`endIndex`](data/endindex.md) — The end index into the data.
- [`index(after:)`](data/index(after_)~976478.md) — Returns the index that immediately follows the specified index.
- [`index(before:)`](data/index(before_)~ee7e99.md) — Returns the index that immediately precedes the specified index.

### Manipulating Index Ranges

- [`Data.Indices`](data/indices.md) — A type used to indicate a range of positions in a data’s buffer.

### Describing Data

- [`description`](data/description.md) — A human-readable description for the data.
- [`debugDescription`](data/debugdescription.md) — A human-readable debug description for the data.

### Using Reference Types

- [`NSData`](nsdata.md) — A static byte buffer in memory.
- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.

### Initializers

- [`init(_:)`](data/init(__)-2r3sw~ad1819.md)
- [`init(_:)`](data/init(__)-53ewf~25d180.md)
- [`init(base64Encoded:options:)`](data/init(base64encoded_options_)-1g88z~717157.md) — Initialize a `Data` from a Base-64, UTF-8 encoded `Data`.
- [`init(base64Encoded:options:)`](data/init(base64encoded_options_)-654f~704f9a.md) — Initialize a `Data` from a Base-64 encoded String using the given options.
- [`init(bytes:)`](data/init(bytes_)-5krj4~a7ec6a.md)
- [`init(bytes:)`](data/init(bytes_)-5s0rs~22cfe5.md)
- [`init(bytes:)`](data/init(bytes_)-9othw~fe0c78.md)
- [`init(contentsOf:options:)`](data/init(contentsof_options_)~d45eaa.md) — Creates data by reading from the specified URL.
- [`init(referencing:)`](data/init(referencing_)~e960e6.md) — Initialize a `Data` by adopting a reference type.
- [`init(repeating:count:)`](data/init(repeating_count_)~386429.md) — Initialize a `Data` with a repeating byte pattern

### Instance Properties

- [`bytes`](data/bytes.md)
- [`count`](data/count.md) — The number of bytes in the data.
- [`mutableBytes`](data/mutablebytes.md)
- [`mutableSpan`](data/mutablespan.md)
- [`span`](data/span.md)

### Instance Methods

- [`append(contentsOf:)`](data/append(contentsof_)-2ebzw~3651b5.md)
- [`append(contentsOf:)`](data/append(contentsof_)-xeqk~b905c7.md) — Appends the bytes in the specified sequence to the end of the data.
- [`replaceSubrange(_:with:)`](data/replacesubrange(__with_)-21ouz~c2affc.md) — Replaces a region of bytes in the data with new bytes from a collection.
- [`withUnsafeMutableBytes(_:)`](data/withunsafemutablebytes(__)-79c12~7bc6a8.md)

### Subscripts

- [`subscript(_:)`](data/subscript(__)-59z5z~7f4a31.md) — Accesses the bytes at the specified range of indexes.

### Default Implementations

- [Attachable Implementations](data/attachable-implementations.md)
- [Collection Implementations](data/collection-implementations.md)
- [CustomDebugStringConvertible Implementations](data/customdebugstringconvertible-implementations.md)
- [CustomStringConvertible Implementations](data/customstringconvertible-implementations.md)
- [Equatable Implementations](data/equatable-implementations.md)
- [Hashable Implementations](data/hashable-implementations.md)

## Relationships

### Conforms To

- [`Attachable`](../testing/attachable.md) — A protocol describing a type whose instances can be recorded and saved as part of a test run.
- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVAttachmentValueRepresentable`](../corevideo/cvattachmentvaluerepresentable.md) — Allows Swift types to be used as buffer attachment value.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`ContiguousBytes`](contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomReflectable`](../swift/customreflectable.md) — A type that explicitly supplies its own mirror.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Decodable`](../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`MutableCollection`](../swift/mutablecollection.md) — A collection that supports subscript assignment.
- [`MutableDataProtocol`](mutabledataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`RangeReplaceableCollection`](../swift/rangereplaceablecollection.md) — A collection that supports replacement of an arbitrary subrange of elements with the elements of another collection.
- [`ReferenceConvertible`](referenceconvertible.md) — A decoration applied to types that are backed by a Foundation reference type.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
- [`Transferable`](../coretransferable/transferable.md) — A protocol that describes how a type interacts with transport APIs such as drag and drop or copy and paste.

## See Also

### Binary Data

- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`MutableDataProtocol`](mutabledataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous mutable data buffers.
- [`ContiguousBytes`](contiguousbytes.md) — A protocol that declares the type offers direct access to the underlying raw bytes in a contiguous manner.
