---
title: "getBuffer(_:length:)"
path: /documentation/foundation/inputstream/getbuffer(_:length:)
url: https://developer.apple.com/documentation/foundation/inputstream/getbuffer(_:length:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getBuffer(_:length:)

*Instance Method*

Returns by reference a pointer to a read buffer and, by reference, the number of bytes available, and returns a Boolean value that indicates whether the buffer is available.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getBuffer(_ buffer: UnsafeMutablePointer<UnsafeMutablePointer<UInt8>?>, length len: UnsafeMutablePointer<Int>) -> Bool
```

## Parameters

- `buffer`: Upon return, contains a pointer to a read buffer. The buffer is only valid until the next stream operation is performed.
- `len`: Upon return, contains the number of bytes available.

## Return Value

[`true`](../../swift/true.md) if the buffer is available, otherwise [`false`](../../swift/false.md).

## Discussion

Subclasses of `NSInputStream` may return [`false`](../../swift/false.md) if this operation is not appropriate for the stream type.

## See Also

### Using Streams

- [`read(_:maxLength:)`](read(__maxlength_)~f7c3f6.md) — Reads up to a given number of bytes into a given buffer.
- [`hasBytesAvailable`](hasbytesavailable.md) — A Boolean value that indicates whether the receiver has bytes available to read.
