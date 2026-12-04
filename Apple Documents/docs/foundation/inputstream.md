---
title: "InputStream"
path: /documentation/foundation/inputstream
url: https://developer.apple.com/documentation/foundation/inputstream
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# InputStream

*Class*

A stream that provides read-only stream functionality.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class InputStream
```

## Mentioned in

- [Uploading streams of data](uploading-streams-of-data.md)

## Overview

[`InputStream`](inputstream.md) is “toll-free bridged” with its Core Foundation counterpart, [`CFReadStream`](../corefoundation/cfreadstream.md). For more information on toll-free bridging, see [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2).

### Subclassing Notes

`NSInputStream` is an abstract superclass of a *class cluster* consisting of concrete subclasses of `NSStream` that provide standard read-only access to stream data. Although `NSInputStream` is probably sufficient for most situations requiring access to stream data, you can create a subclass of `NSInputStream` if you want more specialized behavior (for example, you want to record statistics on the data in a stream).

#### Methods to Override

To create a subclass of `NSInputStream` you may have to implement initializers for the type of stream data supported and suitably re-implement existing initializers. You must also provide complete implementations of the following methods:

- [`read(_:maxLength:)`](inputstream/read(__maxlength_)~f7c3f6.md)

From the current read index, take up to the number of bytes specified in the second parameter from the stream and place them in the client-supplied buffer (first parameter). The buffer must be of the size specified by the second parameter. Return the actual number of bytes placed in the buffer; if there is nothing left in the stream, return `0`. Reset the index into the stream for the next read operation.

- [`getBuffer(_:length:)`](inputstream/getbuffer(__length_)~6da57b.md)

Return in 0(1) a pointer to the subclass-allocated buffer (first parameter). Return by reference in the second parameter the number of bytes actually put into the buffer. The buffer’s contents are valid only until the next stream operation. Return [`false`](../swift/false.md) if you cannot access data in the buffer; otherwise, return [`true`](../swift/true.md). If this method is not appropriate for your type of stream, you may return [`false`](../swift/false.md).

- [`hasBytesAvailable`](inputstream/hasbytesavailable.md)

Return [`true`](../swift/true.md) if there is more data to read in the stream, [`false`](../swift/false.md) if there is not. If you want to be semantically compatible with `NSInputStream`, return [`true`](../swift/true.md) if a read must be attempted to determine if bytes are available.

## Topics

### Creating Streams

- [`init(data:)`](inputstream/init(data_)~bd64cf.md) — Initializes and returns an `NSInputStream` object for reading from a given `NSData` object.
- [`init(fileAtPath:)`](inputstream/init(fileatpath_)~fc3a25.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given path.
- [`init(url:)`](inputstream/init(url_)-1lfmj~14f71a.md) — Initializes and returns an `NSInputStream` object that reads data from the file at a given URL.

### Using Streams

- [`read(_:maxLength:)`](inputstream/read(__maxlength_)~f7c3f6.md) — Reads up to a given number of bytes into a given buffer.
- [`getBuffer(_:length:)`](inputstream/getbuffer(__length_)~6da57b.md) — Returns by reference a pointer to a read buffer and, by reference, the number of bytes available, and returns a Boolean value that indicates whether the buffer is available.
- [`hasBytesAvailable`](inputstream/hasbytesavailable.md) — A Boolean value that indicates whether the receiver has bytes available to read.

### Initializers

- [`init(URL:)`](inputstream/init(url_)-3lbto~4b12b3.md)

### Default Implementations

- [NSInputStream Implementations](inputstream/nsinputstream-implementations.md)

## Relationships

### Inherits From

- [`Stream`](stream.md) — An abstract class representing a stream.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Streams

- [`Stream`](stream.md) — An abstract class representing a stream.
- [`OutputStream`](outputstream.md) — A stream that provides write-only stream functionality.
- [`StreamDelegate`](streamdelegate.md) — An interface that delegates of a stream instance use to handle events on the stream.
