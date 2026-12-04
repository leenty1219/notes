---
title: "stream(_:handle:)"
path: /documentation/foundation/streamdelegate/stream(_:handle:)
url: https://developer.apple.com/documentation/foundation/streamdelegate/stream(_:handle:)
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# stream(_:handle:)

*Instance Method*

The delegate receives this message when a given event has occurred on a given stream.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
optional func stream(_ aStream: Stream, handle eventCode: Stream.Event)
```

## Parameters

- `aStream`: The stream on which `streamEvent` occurred.
- `eventCode`: The stream event that occurred.

## Mentioned in

- [Uploading streams of data](../uploading-streams-of-data.md)

## Discussion

The delegate receives this message only if `theStream` is scheduled on a run loop. The message is sent on the stream object’s thread. The delegate should examine `streamEvent` to determine the appropriate action it should take.

## See Also

### Related Documentation

- [Stream Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/Streams/Streams.html#//apple_ref/doc/uid/10000188i)
