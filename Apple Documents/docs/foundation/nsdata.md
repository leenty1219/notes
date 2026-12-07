---
title: "NSData"
path: /documentation/foundation/nsdata
url: https://developer.apple.com/documentation/foundation/nsdata
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# NSData

*Class*

A static byte buffer in memory.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class NSData
```

## Mentioned in

- [Implementing Handoff in Your App](implementing-handoff-in-your-app.md)

## Overview

In Swift, the buffer bridges to [`Data`](data.md); use [`NSData`](nsdata.md) when you need reference semantics or other Foundation-specific behavior.

[NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) and its mutable subclass [`NSMutableData`](nsmutabledata.md) provide data objects, or object-oriented wrappers for byte buffers. Data objects let simple allocated buffers (that is, data with no embedded pointers) take on the behavior of Foundation objects.

The size of the data is subject to a theoretical limit of about 8 exabytes (1 EB = 10¹⁸ bytes; in practice, the limit should not be a factor).

[NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) is *toll-free bridged* with its Core Foundation counterpart, [`CFData`](../corefoundation/cfdata.md). See [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2) for more information on toll-free bridging.

> **Important**
>
>  The Swift overlay to the Foundation framework provides the [`Data`](data.md) structure, which bridges to the [`NSData`](nsdata.md) class and its mutable subclass [`NSMutableData`](nsmutabledata.md). For more information about value types, see [Working with Foundation Types](../swift/working-with-foundation-types.md).

### Writing Data Atomically

[NSData](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PropertyLists/OldStylePlists/OldStylePLists.html#//apple_ref/doc/uid/20001012-47169) provides methods for atomically saving their contents to a file, which guarantee that the data is either saved in its entirety, or it fails completely. An atomic write first writes the data to a temporary file and then, only if this write succeeds, moves the temporary file to its final location.

Although atomic write operations minimize the risk of data loss due to corrupt or partially written files, they may not be appropriate when writing to a temporary directory, the user’s home directory or other publicly accessible directories. When you work with a publicly accessible file, treat that file as an untrusted and potentially dangerous resource. An attacker may compromise or corrupt these files. The attacker can also replace the files with hard or symbolic links, causing your write operations to overwrite or corrupt other system resources.

Avoid using the [`write(to:atomically:)`](nsdata/write(to_atomically_)~8021e2.md) method (and the related methods) when working inside a publicly accessible directory. Instead, use [`FileHandle`](filehandle.md) with an existing file descriptor to securely write the file.

For more information, see [Securing File Operations](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Articles/RaceConditions.html#//apple_ref/doc/uid/TP40002585-SW9) in [Secure Coding Guide](https://developer.apple.com/library/archive/documentation/Security/Conceptual/SecureCodingGuide/Introduction.html#//apple_ref/doc/uid/TP40002415).

## Topics

### Creating Data

- [`init(bytes:length:)`](nsdata/init(bytes_length_)~dc9026.md) — Initializes a data object filled with a given number of bytes copied from a given buffer.
- [`init(bytesNoCopy:length:)`](nsdata/init(bytesnocopy_length_)~bcd3a9.md) — Initializes a data object filled with a given number of bytes of data from a given buffer.
- [`init(bytesNoCopy:length:deallocator:)`](nsdata/init(bytesnocopy_length_deallocator_)~c2e8cd.md) — Initializes a data object filled with a given number of bytes of data from a given buffer, with a custom deallocator block.
- [`init(bytesNoCopy:length:freeWhenDone:)`](nsdata/init(bytesnocopy_length_freewhendone_)~4a65e5.md) — Initializes a newly allocated data object by adding the given number of bytes from the given buffer.
- [`init(data:)`](nsdata/init(data_)~bd64cf.md) — Initializes a data object with the contents of another data object.

### Reading Data from a File

- [`init(contentsOfFile:)`](nsdata/init(contentsoffile_)~e5815b.md) — Initializes a data object with the content of the file at a given path.
- [`init(contentsOfFile:options:)`](nsdata/init(contentsoffile_options_)~061d9e.md) — Initializes a data object with the content of the file at a given path.
- [`NSData.ReadingOptions`](nsdata/readingoptions.md) — Options for methods used to read data objects.
- [`init(contentsOfMappedFile:)`](nsdata/init(contentsofmappedfile_)~5875a7.md) — Initializes a data object with the contents of the mapped file specified by a given path. *(deprecated)*
- [`dataWithContentsOfMappedFile(_:)`](nsdata/datawithcontentsofmappedfile(__)~461aed.md) — Creates a data object from the mapped file at a given path. *(deprecated)*

### Writing Data to a File

- [`write(toFile:atomically:)`](nsdata/write(tofile_atomically_)~b6f42a.md) — Writes the data object’s bytes to the file specified by a given path.
- [`write(toFile:options:)`](nsdata/write(tofile_options_)~c29976.md) — Writes the data object’s bytes to the file specified by a given path.
- [`write(to:atomically:)`](nsdata/write(to_atomically_)~8021e2.md) — Writes the data object’s bytes to the location specified by a given URL.
- [`write(to:options:)`](nsdata/write(to_options_)~bb3d2b.md) — Writes the data object’s bytes to the location specified by a given URL.
- [`NSData.WritingOptions`](nsdata/writingoptions.md) — Options for methods used to write data objects.

### Encoding and Decoding Base64 Representations

- [`init(base64EncodedData:options:)`](nsdata/init(base64encodeddata_options_)~4cda94.md) — Initializes a data object with the given Base64 encoded data.
- [`init(base64Encoding:)`](nsdata/init(base64encoding_)~a0899a.md) — Initializes a data object initialized with the given Base64 encoded string. *(deprecated)*
- [`init(base64EncodedString:options:)`](nsdata/init(base64encodedstring_options_)~3b9779.md) — Initializes a data object with the given Base64 encoded string.
- [`base64EncodedData(options:)`](nsdata/base64encodeddata(options_)~d43cfa.md) — Creates a Base64, UTF-8 encoded data object from the string using the given options.
- [`base64EncodedString(options:)`](nsdata/base64encodedstring(options_)~ddbd32.md) — Creates a Base64 encoded string from the string using the given options.
- [`base64Encoding()`](nsdata/base64encoding().md) — Initializes a Base64 encoded string from the string. *(deprecated)*
- [`NSData.Base64EncodingOptions`](nsdata/base64encodingoptions.md) — Options for methods used to Base64 encode data.
- [`NSData.Base64DecodingOptions`](nsdata/base64decodingoptions.md) — Options to modify the decoding algorithm used to decode Base64 encoded data.

### Accessing Underlying Bytes

- [`bytes`](nsdata/bytes.md) — A pointer to the data object’s contents.
- [`enumerateBytes(_:)`](nsdata/enumeratebytes(__)~6bc357.md) — Enumerates each range of bytes in the data object using a block.
- [`getBytes(_:)`](nsdata/getbytes(__)~e59983.md) — Copies a data object’s contents into a given buffer. *(deprecated)*
- [`getBytes(_:length:)`](nsdata/getbytes(__length_)~9eccec.md) — Copies a number of bytes from the start of the data object into a given buffer.
- [`getBytes(_:range:)`](nsdata/getbytes(__range_)~6b5e62.md) — Copies a range of bytes from the data object into a given buffer.

### Finding Data

- [`subdata(with:)`](nsdata/subdata(with_)~5b186a.md) — Returns a new data object containing the data object’s bytes that fall within the limits specified by a given range.
- [`range(of:options:in:)`](nsdata/range(of_options_in_)~c2a8b9.md) — Finds and returns the range of the first occurrence of the given data, within the given range, subject to given options.
- [`NSData.SearchOptions`](nsdata/searchoptions.md) — Options for method used to search data objects.

### Testing Data

- [`isEqual(to:)`](nsdata/isequal(to_)~36f94a.md) — Returns a Boolean value indicating whether this data object is the same as another.
- [`length`](nsdata/length.md) — The number of bytes contained by the data object.

### Describing Data

- [`description`](nsdata/description.md) — A string that contains a hexadecimal representation of the data object’s contents in a property list format.

### Compressing and Decompressing Data

- [`compressed(using:)`](nsdata/compressed(using_)~c087c9.md) — Returns a new data object by compressing the data object’s bytes.
- [`decompressed(using:)`](nsdata/decompressed(using_)~77267a.md) — Returns a new data object by decompressing data object’s bytes.
- [`NSData.CompressionAlgorithm`](nsdata/compressionalgorithm.md) — An algorithm that indicates how to compress or decompress data.
- [`NSCompressionErrorMaximum`](nscompressionerrormaximum-swift.var.md) — The end of the range of error codes reserved for compression errors.
- [`NSCompressionErrorMinimum`](nscompressionerrorminimum-swift.var.md) — The start of the range of error codes reserved for compression errors.
- [`NSCompressionFailedError`](nscompressionfailederror-swift.var.md) — An error code value that indicates a failure to compress data using the provided algorithm.
- [`NSDecompressionFailedError`](nsdecompressionfailederror-swift.var.md) — An error code value that indicates a failure to decompress data using the provided algorithm.

### Initializers

- [`init(base64Encoded:options:)`](nsdata/init(base64encoded_options_)-3ksry~a2f4b3.md) — Initializes a data object with the given Base64 encoded string.
- [`init(base64Encoded:options:)`](nsdata/init(base64encoded_options_)-4t5yq~313db1.md) — Initializes a data object with the given Base64 encoded data.
- [`init(coder:)`](nsdata/init(coder_)~4dd5ba.md)
- [`init(contentsOf:)`](nsdata/init(contentsof_)~d53f41.md) — Creates a data object from the data at the specified file URL, or returns `nil` if the system can’t create one.
- [`init(contentsOf:options:)`](nsdata/init(contentsof_options_)~d45eaa.md) — Creates a data object from the data at the provided file URL using specific reading options.

### Default Implementations

- [NSData Implementations](nsdata/nsdata-implementations.md)

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Inherited By

- [`NSMutableData`](nsmutabledata.md) — An object representing a dynamic byte buffer in memory.

### Conforms To

- [`BidirectionalCollection`](../swift/bidirectionalcollection.md) — A collection that supports backward as well as forward traversal.
- [`CKRecordValue`](../cloudkit/ckrecordvalue-c.protocol.md) — The protocol that provides strong type-checking for objects that the CloudKit framework stores on the server.
- [`CKRecordValueProtocol`](../cloudkit/ckrecordvalueprotocol.md) — A description of a CloudKit record value.
- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`Collection`](../swift/collection.md) — A sequence whose elements can be traversed multiple times, nondestructively, and accessed by an indexed subscript.
- [`Copyable`](../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`DataProtocol`](dataprotocol.md) — A protocol that provides consistent data access to the bytes underlying contiguous and noncontiguous data buffers.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSCoding`](nscoding.md) — A protocol that enables an object to be encoded and decoded for archiving and distribution.
- [`NSCopying`](nscopying.md) — A protocol that objects adopt to provide functional copies of themselves.
- [`NSMutableCopying`](nsmutablecopying.md) — A protocol that mutable objects adopt to provide functional copies of themselves.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`NSSecureCoding`](nssecurecoding.md) — A protocol that enables encoding and decoding in a manner that is robust against object substitution attacks.
- [`RandomAccessCollection`](../swift/randomaccesscollection.md) — A collection that supports efficient random-access index traversal.
- [`Sequence`](../swift/sequence.md) — A type that provides sequential, iterated access to its elements.
