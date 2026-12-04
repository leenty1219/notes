---
title: "hasBytesAvailable"
path: /documentation/foundation/inputstream/hasbytesavailable
url: https://developer.apple.com/documentation/foundation/inputstream/hasbytesavailable
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# hasBytesAvailable

*Instance Property*

A Boolean value that indicates whether the receiver has bytes available to read.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var hasBytesAvailable: Bool { get }
```

## Discussion

[`true`](../../swift/true.md) if the receiver has bytes available to read, otherwise [`false`](../../swift/false.md). May also return [`true`](../../swift/true.md) if a read must be attempted in order to determine the availability of bytes.

## See Also

### Using Streams

- [`read(_:maxLength:)`](read(__maxlength_)~f7c3f6.md) — Reads up to a given number of bytes into a given buffer.
- [`getBuffer(_:length:)`](getbuffer(__length_)~6da57b.md) — Returns by reference a pointer to a read buffer and, by reference, the number of bytes available, and returns a Boolean value that indicates whether the buffer is available.
