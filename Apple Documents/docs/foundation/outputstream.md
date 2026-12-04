---
title: "OutputStream"
path: /documentation/foundation/outputstream
url: https://developer.apple.com/documentation/foundation/outputstream
kind: class
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# OutputStream

*Class*

A stream that provides write-only stream functionality.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class OutputStream
```

## Mentioned in

- [Uploading streams of data](uploading-streams-of-data.md)

## Overview

[`OutputStream`](outputstream.md) is “toll-free bridged” with its Core Foundation counterpart, [`CFWriteStream`](../corefoundation/cfwritestream.md). For more information on toll-free bridging, see [Toll-Free Bridging](https://developer.apple.com/library/archive/documentation/General/Conceptual/CocoaEncyclopedia/Toll-FreeBridgin/Toll-FreeBridgin.html#//apple_ref/doc/uid/TP40010810-CH2).

### Subclassing Notes

`NSOutputStream` is a concrete subclass of `NSStream` that lets you write data to a stream. Although `NSOutputStream` is probably sufficient for most situations requiring this capability, you can create a subclass of `NSOutputStream` if you want more specialized behavior (for example, you want to record statistics on the data in a stream).

#### Methods to Override

To create a subclass of `NSOutputStream` you may have to implement initializers for the type of stream data supported and suitably reimplement existing initializers. You must also provide complete implementations of the following methods:

- [`write(_:maxLength:)`](outputstream/write(__maxlength_)~67d4c4.md)

From the current write pointer, take up to the number of bytes specified in the `maxLength:` parameter from the client-supplied buffer (first parameter) and put them onto the stream. The buffer must be of the size specified by the second parameter. To prepare for the next operation, offset the write pointer by the number of bytes written. Return a signed integer based on the outcome of the current operation:

- If the write operation is successful, return the actual number of bytes put onto the stream.
- If the stream is of a fixed length and has reached its capacity, return `0`.
- If there was an error writing to the stream, return `-1`.
- [`hasSpaceAvailable`](outputstream/hasspaceavailable.md)

Return [`true`](../swift/true.md) if the stream can currently accept more data, [`false`](../swift/false.md) if it cannot. If you want to be semantically compatible with `NSOutputStream`, return [`true`](../swift/true.md) if a write must be attempted to determine if space is available.

## Topics

### Creating Streams

- [`toMemory()`](outputstream/tomemory().md) — Creates and returns an initialized output stream that will write stream data to memory.
- [`init(toMemory:)`](outputstream/init(tomemory_)~69e2c4.md) — Returns an initialized output stream that will write to memory.
- [`init(toBuffer:capacity:)`](outputstream/init(tobuffer_capacity_)~3c04f2.md) — Returns an initialized output stream that can write to a provided buffer.
- [`init(toFileAtPath:append:)`](outputstream/init(tofileatpath_append_)~ab178b.md) — Returns an initialized output stream for writing to a specified file.
- [`init(url:append:)`](outputstream/init(url_append_)-5soau~f2174d.md) — Returns an initialized output stream for writing to a specified URL.

### Using Streams

- [`hasSpaceAvailable`](outputstream/hasspaceavailable.md) — A boolean value that indicates whether the receiver can be written to.
- [`write(_:maxLength:)`](outputstream/write(__maxlength_)~67d4c4.md) — Writes the contents of a provided data buffer to the receiver.

### Initializers

- [`init(URL:append:)`](outputstream/init(url_append_)-4dpt1~d40478.md)

### Default Implementations

- [NSOutputStream Implementations](outputstream/nsoutputstream-implementations.md)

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
- [`InputStream`](inputstream.md) — A stream that provides read-only stream functionality.
- [`StreamDelegate`](streamdelegate.md) — An interface that delegates of a stream instance use to handle events on the stream.
