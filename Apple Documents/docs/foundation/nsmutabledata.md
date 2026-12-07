---
title: "NSMutableData"
path: /documentation/foundation/nsmutabledata
url: https://developer.apple.com/documentation/foundation/nsmutabledata
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSMutableData

*Class*

An object representing a dynamic byte buffer in memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSMutableData
```

## Overview

In Swift, this object bridges to [`Data`](data.md); use [`NSMutableData`](nsmutabledata.md) when you need reference semantics or other Foundation-specific behavior.

`NSMutableData` and its superclass `NSData` provide data objects, or object-oriented wrappers for byte buffers. Data objects let simple allocated buffers (that is, data with no embedded pointers) take on the behavior of Foundation objects. They are typically used for data storage and are also useful in Distributed Objects applications, where data contained in data objects can be copied or moved between applications. `NSData` creates static data objects, and `NSMutableData` creates dynamic data objects. You can easily convert one type of data object to the other with the initializer that takes an `NSData` object or an  `NSMutableData` object as an argument.

The following [`NSData`](nsdata.md) methods change when used on a mutable data object:

- [`init(bytesNoCopy:length:freeWhenDone:)`](nsdata/init(bytesnocopy_length_freewhendone_)~4a65e5.md)
- [`init(bytesNoCopy:length:deallocator:)`](nsdata/init(bytesnocopy_length_deallocator_)~c2e8cd.md)
- [`init(bytesNoCopy:length:)`](nsdata/init(bytesnocopy_length_)~bcd3a9.md)
- [`dataWithBytesNoCopy:length:freeWhenDone:`](nsdata/datawithbytesnocopy_length_freewhendone_~083b48.md)
- [`dataWithBytesNoCopy:length:`](nsdata/datawithbytesnocopy_length_~480538.md)

When called, the bytes are immediately copied and then the buffer is freed.

`NSMutableData` is “toll-free bridged” with its Core Foundation counterpart, [`CFData`](../corefoundation/cfdata.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Data`](data.md) structure, which bridges to the [`NSMutableData`](nsmutabledata.md) class and its immutable superclass [`NSData`](nsdata.md). For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

## Topics

### Creating Mutable Data

- [`init(capacity:)`](nsmutabledata/init(capacity_)~5a10cc.md) — Returns an initialized mutable data object capable of holding the specified number of bytes.
- [`init(length:)`](nsmutabledata/init(length_)~14d30f.md) — Initializes and returns a mutable data object containing a given number of zeroed bytes.

### Accessing Raw Bytes

- [`mutableBytes`](nsmutabledata/mutablebytes.md) — A pointer to the data contained by the mutable data object.

### Counting Bytes

- [`length`](nsmutabledata/length.md) — The number of bytes contained in the mutable data object.

### Adding Bytes

- [`append(_:length:)`](nsmutabledata/append(__length_)~ac207d.md) — Appends to the receiver a given number of bytes from a given buffer.
- [`append(_:)`](nsmutabledata/append(__)~1fd0af.md) — Appends the content of another data object to the receiver.
- [`increaseLength(by:)`](nsmutabledata/increaselength(by_)~50feac.md) — Increases the length of the receiver by a given number of bytes.

### Modifying Bytes

- [`replaceBytes(in:withBytes:)`](nsmutabledata/replacebytes(in_withbytes_)~3f1331.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`replaceBytes(in:withBytes:length:)`](nsmutabledata/replacebytes(in_withbytes_length_)~919536.md) — Replaces with a given set of bytes a given range within the contents of the receiver.
- [`resetBytes(in:)`](nsmutabledata/resetbytes(in_)~aa5c3a.md) — Replaces with zeroes the contents of the receiver in a given range.
- [`setData(_:)`](nsmutabledata/setdata(__)~5eedc7.md) — Replaces the entire contents of the receiver with the contents of another data object.

### Compressing and Decompressing Data

- [`compress(using:)`](nsmutabledata/compress(using_)~33f602.md) — Compresses the data object’s bytes using an algorithm that you specify.
- [`decompress(using:)`](nsmutabledata/decompress(using_)~827a21.md) — Decompresses the data object’s bytes.
- [`NSData.CompressionAlgorithm`](nsdata/compressionalgorithm.md) — An algorithm that indicates how to compress or decompress data.
- [`NSCompressionErrorMaximum`](nscompressionerrormaximum-swift.var.md) — The end of the range of error codes reserved for compression errors.
- [`NSCompressionErrorMinimum`](nscompressionerrorminimum-swift.var.md) — The start of the range of error codes reserved for compression errors.
- [`NSCompressionFailedError`](nscompressionfailederror-swift.var.md) — An error code value that indicates a failure to compress data using the provided algorithm.
- [`NSDecompressionFailedError`](nsdecompressionfailederror-swift.var.md) — An error code value that indicates a failure to decompress data using the provided algorithm.

## Relationships

### Inherits From

- [`NSData`](nsdata.md) — A static byte buffer in memory.

### Inherited By

- [`NSPurgeableData`](nspurgeabledata.md) — A mutable data object containing bytes that can be discarded when they’re no longer needed.

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
