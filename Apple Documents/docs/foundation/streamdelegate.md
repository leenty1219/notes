---
title: "StreamDelegate"
path: /documentation/foundation/streamdelegate
url: https://developer.apple.com/documentation/foundation/streamdelegate
kind: protocol
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# StreamDelegate

*Protocol*

An interface that delegates of a stream instance use to handle events on the stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
protocol StreamDelegate : NSObjectProtocol
```

## Mentioned in

- [Uploading streams of data](uploading-streams-of-data.md)

## Topics

### Using Streams

- [`stream(_:handle:)`](streamdelegate/stream(__handle_)~0673b4.md) — The delegate receives this message when a given event has occurred on a given stream.

## Relationships

### Inherits From

- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.

## See Also

### Streams

- [`Stream`](stream.md) — An abstract class representing a stream.
- [`InputStream`](inputstream.md) — A stream that provides read-only stream functionality.
- [`OutputStream`](outputstream.md) — A stream that provides write-only stream functionality.
